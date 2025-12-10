use crate::error::SmartmuvError;
use crate::types::{OptimizationTarget, PackedSlot, StorageLayout};
use alloy_primitives::U256;
use std::collections::HashMap;

pub struct StaticSlotPacker {
    pub targets: Vec<OptimizationTarget>,
}

impl StaticSlotPacker {
    pub fn new(targets: Vec<OptimizationTarget>) -> Self {
        Self { targets }
    }

    pub fn optimize(&self) -> Result<StorageLayout, SmartmuvError> {
        let targets = self.targets.clone();

        // 1. Separate pinned and unpinned
        let (pinned, mut unpinned): (Vec<_>, Vec<_>) =
            targets.into_iter().partition(|t| t.is_pinned);

        // 2. Sort unpinned
        // Affinity -> Size (Desc) -> Frequency (Desc)
        unpinned.sort_by(|a, b| {
            a.affinity_group
                .cmp(&b.affinity_group)
                .then(b.bit_size.cmp(&a.bit_size)) // Descending size
                .then((b.read_freq + b.write_freq).cmp(&(a.read_freq + a.write_freq)))
            // Descending freq
        });

        // 3. Pack
        let mut packed_slots: Vec<PackedSlot> = Vec::new();
        let mut layout_map: HashMap<String, (U256, usize)> = HashMap::new();

        // Handle pinned first
        for p in pinned {
            if let (Some(slot), Some(offset)) = (p.pinned_slot, p.pinned_offset) {
                layout_map.insert(p.id.clone(), (slot, offset));
            }
        }

        // Helper to find next free slot index
        // We start checking from 0.
        let mut candidate_slot = U256::ZERO;

        let is_slot_used = |s: U256, map: &HashMap<String, (U256, usize)>| -> bool {
            map.values().any(|(slot, _)| *slot == s)
        };

        for target in unpinned {
            let size = target.bit_size;
            // let align = target.alignment * 8; // Unused for now, assuming tight packing

            // Try to fit in existing packed slots
            let mut placed = false;
            for slot in &mut packed_slots {
                let remaining = 256 - slot.used_bits;
                if remaining >= size {
                    // Fits!
                    let offset = slot.used_bits;
                    slot.items.push((target.id.clone(), offset));
                    slot.used_bits += size;
                    layout_map.insert(target.id.clone(), (slot.slot_index, offset));
                    placed = true;
                    break;
                }
            }

            if !placed {
                // Find a fresh slot
                while is_slot_used(candidate_slot, &layout_map) {
                    candidate_slot = candidate_slot.saturating_add(U256::from(1));
                }

                let new_slot = PackedSlot {
                    slot_index: candidate_slot,
                    used_bits: size,
                    items: vec![(target.id.clone(), 0)],
                };
                layout_map.insert(target.id.clone(), (candidate_slot, 0));
                packed_slots.push(new_slot);
            }
        }

        Ok(StorageLayout {
            layout: layout_map,
            estimated_gas: 0, // TODO: Calculate
        })
    }

    pub fn verify_collisions(&self, layout: &StorageLayout) -> Result<(), SmartmuvError> {
        let mut slots: HashMap<U256, Vec<(usize, usize, String)>> = HashMap::new();

        for (id, (slot, offset)) in &layout.layout {
            let target = self.targets.iter().find(|t| t.id == *id).ok_or_else(|| {
                SmartmuvError::InvalidInput(format!("Unknown ID in layout: {}", id))
            })?;
            let size = target.bit_size;

            let entry = slots.entry(*slot).or_default();
            for (e_offset, e_size, e_id) in entry.iter() {
                let start = *offset;
                let end = offset + size;
                let e_start = *e_offset;
                let e_end = e_offset + e_size;

                if start < e_end && end > e_start {
                    return Err(SmartmuvError::Collision(format!(
                        "Collision between {} and {} at slot {}",
                        id, e_id, slot
                    )));
                }
            }
            entry.push((*offset, size, id.clone()));
        }
        Ok(())
    }

    pub fn verify_pinned(&self, layout: &StorageLayout) -> Result<(), SmartmuvError> {
        for target in &self.targets {
            if target.is_pinned {
                if let (Some(expected_slot), Some(expected_offset)) =
                    (target.pinned_slot, target.pinned_offset)
                {
                    if let Some((actual_slot, actual_offset)) = layout.layout.get(&target.id) {
                        if *actual_slot != expected_slot || *actual_offset != expected_offset {
                            return Err(SmartmuvError::Packing(format!(
                                "Pinned variable {} moved! Expected {}:{}, got {}:{}",
                                target.id,
                                expected_slot,
                                expected_offset,
                                actual_slot,
                                actual_offset
                            )));
                        }
                    } else {
                        return Err(SmartmuvError::Packing(format!(
                            "Pinned variable {} missing from layout",
                            target.id
                        )));
                    }
                }
            }
        }
        Ok(())
    }
}
