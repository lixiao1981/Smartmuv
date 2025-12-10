use crate::types::{AccessPattern, ContractProfile, SlotTrace};
use alloy_primitives::{Address, U256};
use revm::{
    interpreter::{opcode, CallInputs, CallOutcome, CallScheme, Interpreter},
    Database, EvmContext, Inspector,
};
use std::collections::HashMap;

#[derive(Default)]
pub struct StorageSniffer {
    /// Stack of addresses representing the current storage context.
    /// For DELEGATECALL, the context remains the caller's context.
    pub context_stack: Vec<Address>,
    /// Collected profiles for each contract.
    pub profiles: HashMap<Address, ContractProfile>,
}

impl StorageSniffer {
    pub fn new() -> Self {
        Self {
            context_stack: Vec::new(),
            profiles: HashMap::new(),
        }
    }

    fn current_context(&self) -> Option<Address> {
        self.context_stack.last().copied()
    }

    fn trace_read(&mut self, slot: U256, _value: U256, pc: usize) {
        if let Some(address) = self.current_context() {
            let profile = self
                .profiles
                .entry(address)
                .or_insert_with(|| ContractProfile {
                    address,
                    slots: HashMap::new(),
                    code_hash: Default::default(),
                });

            let trace = profile.slots.entry(slot).or_insert_with(|| SlotTrace {
                slot_key: slot,
                initial_value: U256::ZERO, // Placeholder
                final_value: U256::ZERO,   // Placeholder
                access_count: 0,
                read_count: 0,
                write_count: 0,
                first_access_pc: pc,
                pattern: AccessPattern::ReadOnly,
                is_cold_at_start: true,
            });

            trace.access_count += 1;
            trace.read_count += 1;

            if matches!(trace.pattern, AccessPattern::WriteOnly) {
                trace.pattern = AccessPattern::WriteThenRead;
            } else if matches!(trace.pattern, AccessPattern::ReadThenWrite) {
                // Already mixed or R->W, stay as is or upgrade to Mixed if needed
            }
        }
    }

    fn trace_write(&mut self, slot: U256, _old_value: U256, new_value: U256, pc: usize) {
        if let Some(address) = self.current_context() {
            let profile = self
                .profiles
                .entry(address)
                .or_insert_with(|| ContractProfile {
                    address,
                    slots: HashMap::new(),
                    code_hash: Default::default(),
                });

            let trace = profile.slots.entry(slot).or_insert_with(|| SlotTrace {
                slot_key: slot,
                initial_value: U256::ZERO,
                final_value: new_value,
                access_count: 0,
                read_count: 0,
                write_count: 0,
                first_access_pc: pc,
                pattern: AccessPattern::WriteOnly,
                is_cold_at_start: true,
            });

            trace.access_count += 1;
            trace.write_count += 1;
            trace.final_value = new_value;

            if matches!(trace.pattern, AccessPattern::ReadOnly) {
                trace.pattern = AccessPattern::ReadThenWrite;
            } else if matches!(trace.pattern, AccessPattern::WriteThenRead) {
                // W->R->W is Mixed
                trace.pattern = AccessPattern::Mixed;
            }
        }
    }
}

impl<DB: Database> Inspector<DB> for StorageSniffer {
    fn step(&mut self, interpreter: &mut Interpreter, _context: &mut EvmContext<DB>) {
        let opcode = interpreter.current_opcode();
        let pc = interpreter.program_counter();

        match opcode {
            opcode::SLOAD => {
                if let Ok(slot) = interpreter.stack().peek(0) {
                    // For now, we don't read the value to avoid side effects
                    self.trace_read(slot, U256::ZERO, pc);
                }
            }
            opcode::SSTORE => {
                if let (Ok(slot), Ok(value)) =
                    (interpreter.stack().peek(0), interpreter.stack().peek(1))
                {
                    self.trace_write(slot, U256::ZERO, value, pc);
                }
            }
            _ => {}
        }
    }

    fn call(
        &mut self,
        _context: &mut EvmContext<DB>,
        inputs: &mut CallInputs,
    ) -> Option<CallOutcome> {
        let target = inputs.target_address;
        let context_address = match inputs.scheme {
            CallScheme::DelegateCall | CallScheme::CallCode => {
                self.current_context().unwrap_or(target)
            }
            _ => target,
        };
        self.context_stack.push(context_address);
        None
    }

    fn call_end(
        &mut self,
        _context: &mut EvmContext<DB>,
        _inputs: &CallInputs,
        outcome: CallOutcome,
    ) -> CallOutcome {
        self.context_stack.pop();
        outcome
    }
}
