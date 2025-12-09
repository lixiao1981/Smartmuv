use alloy_primitives::U256;
use smartmuv_core::layout::*;
use std::collections::HashMap;

#[test]
fn test_layout_serialization() {
    let mut layout_map = HashMap::new();
    layout_map.insert(
        "owner".to_string(),
        StorageLocation {
            slot: U256::from(0),
            offset: 0,
            size_bytes: 20,
        },
    );

    let layout = StorageLayout {
        layout: layout_map,
        dynamic_slots: vec![DynamicSlotReference {
            variable_name: "balances".to_string(),
            base_slot: U256::from(1),
            kind: DynamicKind::Mapping,
        }],
    };

    let json = serde_json::to_string(&layout).unwrap();
    let layout2: StorageLayout = serde_json::from_str(&json).unwrap();
    assert_eq!(layout, layout2);
}
