use pretty_assertions::assert_eq;

use crate::{Criteria, Field, Scalar, Spec};

#[derive(Debug, Clone)]
struct Row {
    id: String,
    accepted_at: Option<String>,
    revoked_at: Option<String>,
}

const ID: Field<Row, String> = Field::new("id", |row| &row.id);
const ACCEPTED_AT: Field<Row, Option<String>> = Field::new("acceptedAt", |row| &row.accepted_at);
const REVOKED_AT: Field<Row, Option<String>> = Field::new("revokedAt", |row| &row.revoked_at);

fn open() -> Row {
    Row {
        id: "1".to_owned(),
        accepted_at: None,
        revoked_at: None,
    }
}

#[test]
fn eq_matches_by_field_and_records_an_eq_criterion() {
    let with_id = Spec::eq(ID, "abc");
    assert!(with_id.is_satisfied_by(&Row {
        id: "abc".to_owned(),
        ..open()
    }));
    assert!(!with_id.is_satisfied_by(&Row {
        id: "xyz".to_owned(),
        ..open()
    }));
    assert_eq!(
        with_id.criteria(),
        &Criteria::Eq {
            field: "id",
            value: Scalar::Text("abc".to_owned())
        }
    );
}

#[test]
fn is_null_and_is_not_null_read_a_none_field_as_null() {
    let accepted = Spec::is_not_null(ACCEPTED_AT);
    assert!(accepted.is_satisfied_by(&Row {
        accepted_at: Some("2026-01-01".to_owned()),
        ..open()
    }));
    assert!(!accepted.is_satisfied_by(&open()));
    assert!(Spec::is_null(ACCEPTED_AT).is_satisfied_by(&open()));
    assert_eq!(
        accepted.criteria(),
        &Criteria::IsNotNull {
            field: "acceptedAt"
        }
    );
}

#[test]
fn and_or_not_compose_both_the_predicate_and_the_criteria() {
    let is_open = Spec::not(Spec::or([
        Spec::is_not_null(ACCEPTED_AT),
        Spec::is_not_null(REVOKED_AT),
    ]));

    assert!(is_open.is_satisfied_by(&open()));
    assert!(!is_open.is_satisfied_by(&Row {
        accepted_at: Some("2026-01-01".to_owned()),
        ..open()
    }));
    assert!(!is_open.is_satisfied_by(&Row {
        revoked_at: Some("2026-01-01".to_owned()),
        ..open()
    }));
    assert_eq!(
        is_open.criteria(),
        &Criteria::Not(Box::new(Criteria::Or(vec![
            Criteria::IsNotNull {
                field: "acceptedAt"
            },
            Criteria::IsNotNull { field: "revokedAt" },
        ])))
    );
}

#[test]
fn an_empty_conjunction_holds_and_an_empty_disjunction_does_not() {
    assert!(Spec::and::<Row>([]).is_satisfied_by(&open()));
    assert!(!Spec::or::<Row>([]).is_satisfied_by(&open()));
}

#[derive(Debug, Clone)]
struct Scalars {
    count: i64,
    small: i32,
    flag: bool,
    key: uuid::Uuid,
    at: time::OffsetDateTime,
}

const COUNT: Field<Scalars, i64> = Field::new("count", |row| &row.count);
const SMALL: Field<Scalars, i32> = Field::new("small", |row| &row.small);
const FLAG: Field<Scalars, bool> = Field::new("flag", |row| &row.flag);
const KEY: Field<Scalars, uuid::Uuid> = Field::new("key", |row| &row.key);
const AT: Field<Scalars, time::OffsetDateTime> = Field::new("at", |row| &row.at);

#[test]
fn every_scalar_type_compares_in_memory_and_records_its_scalar() {
    let row = Scalars {
        count: 3,
        small: 2,
        flag: true,
        key: uuid::Uuid::nil(),
        at: time::OffsetDateTime::UNIX_EPOCH,
    };
    let specs = [
        (Spec::eq(COUNT, 3_i64), Scalar::Integer(3)),
        (Spec::eq(SMALL, 2_i32), Scalar::Integer(2)),
        (Spec::eq(FLAG, true), Scalar::Boolean(true)),
        (
            Spec::eq(KEY, uuid::Uuid::nil()),
            Scalar::Uuid(uuid::Uuid::nil()),
        ),
        (
            Spec::eq(AT, time::OffsetDateTime::UNIX_EPOCH),
            Scalar::Timestamp(time::OffsetDateTime::UNIX_EPOCH),
        ),
    ];

    for (spec, scalar) in specs {
        assert!(spec.is_satisfied_by(&row));
        let Criteria::Eq { value, .. } = spec.criteria() else {
            panic!("not an eq criterion: {:?}", spec.criteria());
        };
        assert_eq!(value, &scalar);
    }
    assert!(!Spec::eq(COUNT, 4_i64).is_satisfied_by(&row));
}

#[test]
#[expect(
    clippy::clone_on_copy,
    reason = "the hand-written Clone is the subject"
)]
fn a_field_reads_its_value_and_keeps_its_name_when_copied() {
    let copied = ID;
    let cloned = Clone::clone(&copied);

    assert_eq!(cloned.name(), "id");
    assert_eq!(cloned.read(&open()), "1");
}

#[test]
fn a_cloned_specification_judges_and_prints_as_the_original() {
    let spec = Spec::is_null(ACCEPTED_AT);
    let cloned = spec.clone();

    assert!(cloned.is_satisfied_by(&open()));
    assert_eq!(
        format!("{cloned:?}"),
        "Specification { criteria: IsNull { field: \"acceptedAt\" } }"
    );
}
