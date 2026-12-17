use pretty_assertions::assert_eq;
use uuid::Uuid;

use crate::{Scalar, ScalarValue};

crate::branded_id!(WidgetId, GadgetId);

#[test]
fn an_id_is_a_plain_hyphenated_string_on_the_wire() {
    let id: WidgetId = "00000000-0000-0000-0000-000000000001".parse().unwrap();
    assert_eq!(
        serde_json::to_string(&id).ok(),
        Some("\"00000000-0000-0000-0000-000000000001\"".to_owned())
    );
    assert_eq!(id.to_string(), "00000000-0000-0000-0000-000000000001");
}

#[test]
fn an_id_round_trips_through_json() {
    let id = WidgetId::new(Uuid::from_u128(7));
    let encoded = serde_json::to_string(&id).unwrap();
    assert_eq!(serde_json::from_str::<WidgetId>(&encoded).unwrap(), id);
}

#[test]
fn a_non_uuid_does_not_parse_from_a_string_or_json() {
    assert!("not-a-uuid".parse::<GadgetId>().is_err());
    assert!(serde_json::from_str::<GadgetId>("\"not-a-uuid\"").is_err());
}

#[test]
fn an_id_converts_to_and_from_its_uuid() {
    let raw = Uuid::from_u128(42);
    let id = GadgetId::from(raw);
    assert_eq!(*id.as_uuid(), raw);
    assert_eq!(Uuid::from(id), raw);
    assert_eq!(id.into_uuid(), raw);
}

#[test]
fn an_id_is_a_uuid_scalar_to_a_specification() {
    let raw = Uuid::from_u128(9);
    assert_eq!(WidgetId::new(raw).to_scalar(), Scalar::Uuid(raw));
}
