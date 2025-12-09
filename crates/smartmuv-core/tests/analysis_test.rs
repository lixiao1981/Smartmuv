use smartmuv_core::analysis::*;

#[test]
fn test_key_source_serialization() {
    let source = KeySource::OneOf(vec![
        KeySource::FunctionArgument(0),
        KeySource::Constant(vec![0x01, 0x02]),
    ]);

    let json = serde_json::to_string(&source).unwrap();
    let source2: KeySource = serde_json::from_str(&json).unwrap();
    assert_eq!(source, source2);
}
