use std::error::Error;

use crate::{Defect, DefectMessage, Failure, HandlerPanicked};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("not found")]
struct NotFound;

#[test]
fn a_panic_payload_becomes_a_handler_panicked_defect() {
    let from_str = Defect::from_panic(Box::new("boom"));
    let from_string = Defect::from_panic(Box::new(String::from("bang")));
    let from_other = Defect::from_panic(Box::new(7_u8));

    assert_eq!(from_str.to_string(), "handler panicked: boom");
    assert_eq!(from_string.to_string(), "handler panicked: bang");
    assert_eq!(
        from_other.downcast_ref::<HandlerPanicked>(),
        Some(&HandlerPanicked {
            message: "a handler panicked with a non-string payload".to_owned()
        })
    );
}

#[test]
fn a_defect_exposes_the_error_it_wraps() {
    let defect = Defect::msg("lost");

    assert!(defect.is::<DefectMessage>());
    assert!(!defect.is::<NotFound>());
    assert_eq!(defect.error().to_string(), "lost");
    assert_eq!(
        defect.source().map(ToString::to_string),
        Some("lost".to_owned())
    );
    assert_eq!(format!("{defect:?}"), "Defect(DefectMessage(\"lost\"))");
}

#[test]
fn an_expected_failure_reads_as_its_error() {
    let failure: Failure<NotFound> = NotFound.into();

    assert_eq!(failure.expected(), Some(&NotFound));
    assert!(failure.as_defect().is_none());
    assert_eq!(failure.to_string(), "not found");
    assert_eq!(
        failure.source().map(ToString::to_string),
        Some("not found".to_owned())
    );
    assert_eq!(failure.clone().into_expected().ok(), Some(NotFound));
    assert_eq!(failure.clone().map_expected(|_| 404).expected(), Some(&404));
    assert_eq!(failure.or_die().to_string(), "unhandled failure: NotFound");
}

#[test]
fn a_defect_failure_stays_a_defect_through_every_conversion() {
    let failure: Failure<NotFound> = Failure::defect(DefectMessage("down".to_owned()));

    assert!(failure.expected().is_none());
    assert_eq!(
        failure.as_defect().map(ToString::to_string),
        Some("down".to_owned())
    );
    assert_eq!(failure.to_string(), "defect: down");
    assert_eq!(
        failure.source().map(ToString::to_string),
        Some("down".to_owned())
    );
    assert_eq!(
        failure.clone().into_expected().err().map(|d| d.to_string()),
        Some("down".to_owned())
    );
    assert!(failure.clone().map_expected(|_| 404).as_defect().is_some());
    assert_eq!(failure.or_die().to_string(), "down");
}
