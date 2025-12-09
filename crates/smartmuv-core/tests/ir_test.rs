use smartmuv_core::ir::*;
use smartmuv_core::types::*;

#[test]
fn test_contract_ir_serialization() {
    let ir = ContractIR {
        name: "TestContract".to_string(),
        inheritance: InheritanceInfo {
            base_contracts: vec!["Base".to_string()],
            linearization: vec!["TestContract".to_string(), "Base".to_string()],
        },
        state_variables: vec![StateVariableIR {
            name: "owner".to_string(),
            ty: Type::Elementary(ElementaryType {
                kind: PrimitiveKind::Address,
                byte_size: 20,
            }),
            defined_in: "Base".to_string(),
            is_immutable: false,
            is_constant: false,
            source_loc: SourceLocation {
                file_id: 0,
                start: 10,
                end: 20,
            },
        }],
        functions: vec![],
        constructor: None,
    };

    let json = serde_json::to_string(&ir).unwrap();
    let ir2: ContractIR = serde_json::from_str(&json).unwrap();
    assert_eq!(ir, ir2);
}
