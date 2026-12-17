use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use omni_cqrs::{Defect, Envelope, Event};
use omni_unit_of_work::testing::{InMemoryDeliveryLedger, PassThroughUnitOfWork};
use pretty_assertions::assert_eq;
use serde::{Deserialize, Serialize};

use crate::events::{DomainEventQueue, InProcessDomainEventQueueLive};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "_tag", rename = "Pinged")]
struct Pinged {}

impl Event for Pinged {
    const TAG: &'static str = "Pinged";
}

fn queue_over(
    fails: bool,
) -> (
    InProcessDomainEventQueueLive,
    Vec<Envelope>,
    Arc<AtomicUsize>,
) {
    let uow = PassThroughUnitOfWork::new();
    let bus = uow.event_bus();
    let runs = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&runs);
    bus.subscribe_after_commit("count-pings", move |_: Pinged| {
        let counted = Arc::clone(&counted);
        async move {
            counted.fetch_add(1, Ordering::SeqCst);
            if fails {
                Err(Defect::msg("down"))
            } else {
                Ok(())
            }
        }
    })
    .unwrap();
    let envelopes = bus.envelop(&[Pinged {}.into()]).unwrap();
    let queue = InProcessDomainEventQueueLive::new();
    queue.attach_delivery(
        bus,
        uow.unit_of_work(),
        Arc::new(InMemoryDeliveryLedger::new()),
    );
    (queue, envelopes, runs)
}

#[tokio::test]
async fn delivers_each_envelope_at_once_and_only_once() {
    let (queue, envelopes, runs) = queue_over(false);

    assert_eq!(queue.send(&envelopes).await, Vec::new());
    assert_eq!(queue.send(&envelopes).await, Vec::new());
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn hands_back_an_envelope_whose_reaction_failed() {
    let (queue, envelopes, runs) = queue_over(true);

    assert_eq!(queue.send(&envelopes).await, envelopes);
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn hands_back_every_envelope_once_its_consumer_is_detached() {
    let (queue, envelopes, runs) = queue_over(false);
    queue.detach();

    assert_eq!(queue.send(&envelopes).await, envelopes);
    assert_eq!(runs.load(Ordering::SeqCst), 0);
}
