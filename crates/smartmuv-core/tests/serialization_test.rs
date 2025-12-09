use alloy_primitives::U256;
use smartmuv_core::analysis::*;
use smartmuv_core::ir::*;
use smartmuv_core::layout::*;
use smartmuv_core::types::*;
use std::collections::HashMap;

#[test]
fn test_full_integration_serialization() {
    // Construct a complex object involving all modules
    let ty = Type::Mapping(Box::new(MappingType {
        key: Type::Elementary(ElementaryType {
            kind: PrimitiveKind::Address,
            byte_size: 20,
        }),
        value: Type::Elementary(ElementaryType {
            kind: PrimitiveKind::Uint,
            byte_size: 32,
        }),
    }));

    let ir = ContractIR {
        name: "Integration".to_string(),
        inheritance: InheritanceInfo {
            base_contracts: vec![],
            linearization: vec!["Integration".to_string()],
        },
        state_variables: vec![StateVariableIR {
            name: "balances".to_string(),
            ty: ty.clone(),
            defined_in: "Integration".to_string(),
            is_immutable: false,
            is_constant: false,
            source_loc: SourceLocation {
                file_id: 1,
                start: 0,
                end: 100,
            },
        }],
        functions: vec![],
        constructor: None,
    };

    let layout = StorageLayout {
        layout: HashMap::new(),
        dynamic_slots: vec![DynamicSlotReference {
            variable_name: "balances".to_string(),
            base_slot: U256::from(0),
            kind: DynamicKind::Mapping,
        }],
    };

    let analysis = KeySource::FunctionArgument(0);

    // Verify everything serializes
    let _ = serde_json::to_string(&ir).expect("IR serialization failed");
    let _ = serde_json::to_string(&layout).expect("Layout serialization failed");
    let _ = serde_json::to_string(&analysis).expect("Analysis serialization failed");
}
