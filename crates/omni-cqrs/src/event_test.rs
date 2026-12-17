use pretty_assertions::assert_eq;

use crate::test_fixtures::{Issued, Logged, issued, logged};
use crate::{AttributeValue, EventSpanAttributes};

#[test]
fn an_any_event_prints_its_tag_only() {
    assert_eq!(format!("{:?}", issued("a")), "AnyEvent { tag: \"Issued\" }");
}

#[test]
fn event_span_attributes_extract_per_tag_and_merge() {
    let issued_only = EventSpanAttributes::new()
        .with::<Issued>(|event| vec![("issued.id", AttributeValue::from(event.id.as_str()))]);
    let logged_only = EventSpanAttributes::new()
        .with::<Logged>(|event| vec![("logged.id", AttributeValue::from(event.id.clone()))]);
    let merged = issued_only.clone().merge(logged_only);

    assert_eq!(
        merged.extract(&issued("a")),
        vec![("issued.id", AttributeValue::String("a".to_owned()))]
    );
    assert_eq!(
        merged.extract(&logged("b")),
        vec![("logged.id", AttributeValue::String("b".to_owned()))]
    );
    assert_eq!(issued_only.extract(&logged("b")), Vec::new());
}
