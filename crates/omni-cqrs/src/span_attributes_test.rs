use pretty_assertions::assert_eq;

use crate::AttributeValue;

#[test]
fn plain_values_become_attribute_values() {
    assert_eq!(AttributeValue::from(7_i64), AttributeValue::Int(7));
    assert_eq!(AttributeValue::from(0.5_f64), AttributeValue::Float(0.5));
    assert_eq!(AttributeValue::from(true), AttributeValue::Bool(true));
    assert_eq!(
        AttributeValue::from("x"),
        AttributeValue::String("x".to_owned())
    );
}

#[cfg(feature = "opentelemetry")]
#[test]
fn attribute_values_become_opentelemetry_values() {
    assert_eq!(
        opentelemetry::Value::from(AttributeValue::String("x".to_owned())),
        opentelemetry::Value::from("x")
    );
    assert_eq!(
        opentelemetry::Value::from(AttributeValue::Int(7)),
        opentelemetry::Value::I64(7)
    );
    assert_eq!(
        opentelemetry::Value::from(AttributeValue::Float(0.5)),
        opentelemetry::Value::F64(0.5)
    );
    assert_eq!(
        opentelemetry::Value::from(AttributeValue::Bool(true)),
        opentelemetry::Value::Bool(true)
    );
}
