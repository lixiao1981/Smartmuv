use smartmuv_core::ir::ContractIR;

/// Represents the call graph of a set of contracts.
pub struct CallGraph {
    // TODO: Use petgraph to represent function calls
}

impl Default for CallGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl CallGraph {
    pub fn new() -> Self {
        Self {}
    }

    pub fn build(_contracts: &[ContractIR]) -> Self {
        // TODO: Implement call graph construction
        Self::new()
    }
}
