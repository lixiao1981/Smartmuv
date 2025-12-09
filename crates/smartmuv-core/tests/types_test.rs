use smartmuv_core::types::*;

#[test]
fn test_elementary_serialization() {
    let t = Type::Elementary(ElementaryType {
        kind: PrimitiveKind::Uint,
        byte_size: 32,
    });
    let json = serde_json::to_string(&t).unwrap();
    let t2: Type = serde_json::from_str(&json).unwrap();
    assert_eq!(t, t2);
}

#[test]
fn test_recursive_mapping() {
    // mapping(address => mapping(uint => bool))
    let t = Type::Mapping(Box::new(MappingType {
        key: Type::Elementary(ElementaryType {
            kind: PrimitiveKind::Address,
            byte_size: 20,
        }),
        value: Type::Mapping(Box::new(MappingType {
            key: Type::Elementary(ElementaryType {
                kind: PrimitiveKind::Uint,
                byte_size: 32,
            }),
            value: Type::Elementary(ElementaryType {
                kind: PrimitiveKind::Bool,
                byte_size: 1,
            }),
        })),
    }));

    let json = serde_json::to_string(&t).unwrap();
    let t2: Type = serde_json::from_str(&json).unwrap();
    assert_eq!(t, t2);
}

#[test]
fn test_depth_limit() {
    // Create a deeply nested array
    let mut t = Type::Elementary(ElementaryType {
        kind: PrimitiveKind::Uint,
        byte_size: 32,
    });
    for _ in 0..10 {
        t = Type::Array(Box::new(ArrayType {
            element: t,
            length: ArrayLength::Dynamic,
        }));
    }

    assert!(t.validate_depth(0, 20).is_ok());
    assert!(t.validate_depth(0, 5).is_err());
}
