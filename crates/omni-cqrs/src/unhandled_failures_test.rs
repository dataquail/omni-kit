use crate::UnhandledFailureKind;

#[test]
fn each_kind_names_its_position() {
    assert_eq!(
        UnhandledFailureKind::AfterCommitHandler.as_str(),
        "after-commit-handler"
    );
    assert_eq!(
        UnhandledFailureKind::AfterCommitFlush.as_str(),
        "after-commit-flush"
    );
    assert_eq!(UnhandledFailureKind::Saga.as_str(), "saga");
}
