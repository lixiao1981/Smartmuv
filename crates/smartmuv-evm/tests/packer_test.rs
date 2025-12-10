use alloy_primitives::U256;
use smartmuv_evm::packer::StaticSlotPacker;
use smartmuv_evm::types::OptimizationTarget;

#[test]
fn test_packing_simple() {
    let targets = vec![
        OptimizationTarget {
            id: "a".to_string(),
            bit_size: 128,
            alignment: 16,
            read_freq: 10,
            write_freq: 10,
            affinity_group: 0,
            is_pinned: false,
            pinned_slot: None,
            pinned_offset: None,
        },
        OptimizationTarget {
            id: "b".to_string(),
            bit_size: 128,
            alignment: 16,
            read_freq: 10,
            write_freq: 10,
            affinity_group: 0,
            is_pinned: false,
            pinned_slot: None,
            pinned_offset: None,
        },
    ];

    let packer = StaticSlotPacker::new(targets);
    let layout = packer.optimize().expect("Optimization failed");
    packer.verify_collisions(&layout).expect("Collision detected");

    // Should be packed in same slot
    let slot_a = layout.layout.get("a").unwrap().0;
    let slot_b = layout.layout.get("b").unwrap().0;
    assert_eq!(slot_a, slot_b);
}

#[test]
fn test_packing_pinned() {
    let targets = vec![
        OptimizationTarget {
            id: "pinned".to_string(),
            bit_size: 256,
            alignment: 32,
            read_freq: 0,
            write_freq: 0,
            affinity_group: 0,
            is_pinned: true,
            pinned_slot: Some(U256::from(0)),
            pinned_offset: Some(0),
        },
        OptimizationTarget {
            id: "unpinned".to_string(),
            bit_size: 256,
            alignment: 32,
            read_freq: 0,
            write_freq: 0,
            affinity_group: 0,
            is_pinned: false,
            pinned_slot: None,
            pinned_offset: None,
        },
    ];

    let packer = StaticSlotPacker::new(targets);
    let layout = packer.optimize().expect("Optimization failed");
    packer.verify_collisions(&layout).expect("Collision detected");

    let slot_pinned = layout.layout.get("pinned").unwrap().0;
    let slot_unpinned = layout.layout.get("unpinned").unwrap().0;
    
    assert_eq!(slot_pinned, U256::from(0));
    assert_ne!(slot_unpinned, U256::from(0));
}

#[test]
fn test_verify_pinned_fail() {
    let targets = vec![
        OptimizationTarget {
            id: "pinned".to_string(),
            bit_size: 256,
            alignment: 32,
            read_freq: 0,
            write_freq: 0,
            affinity_group: 0,
            is_pinned: true,
            pinned_slot: Some(U256::from(0)),
            pinned_offset: Some(0),
        },
    ];

    let packer = StaticSlotPacker::new(targets);
    // Manually create a bad layout
    let mut layout_map = std::collections::HashMap::new();
    layout_map.insert("pinned".to_string(), (U256::from(1), 0)); // Moved to slot 1
    let layout = smartmuv_evm::types::StorageLayout {
        layout: layout_map,
        estimated_gas: 0,
    };

    let result = packer.verify_pinned(&layout);
    assert!(result.is_err());
}
