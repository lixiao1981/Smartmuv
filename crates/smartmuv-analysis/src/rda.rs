use fixedbitset::FixedBitSet;
use petgraph::graph::NodeIndex;
use serde::{Deserialize, Serialize};

pub type DefId = usize;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DefinitionKind {
    Assignment,
    Parameter,
    VariableDeclaration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Definition {
    pub id: DefId,
    pub kind: DefinitionKind,
    pub location: Option<(NodeIndex, usize)>, // Block index and instruction index within block
    pub variable: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RdaState {
    #[serde(with = "serde_bitset")]
    pub in_defs: FixedBitSet,
    #[serde(with = "serde_bitset")]
    pub out_defs: FixedBitSet,
    #[serde(with = "serde_bitset")]
    pub gen_defs: FixedBitSet,
    #[serde(with = "serde_bitset")]
    pub kill_defs: FixedBitSet,
}

impl RdaState {
    pub fn new(domain_size: usize) -> Self {
        Self {
            in_defs: FixedBitSet::with_capacity(domain_size),
            out_defs: FixedBitSet::with_capacity(domain_size),
            gen_defs: FixedBitSet::with_capacity(domain_size),
            kill_defs: FixedBitSet::with_capacity(domain_size),
        }
    }
}

// Helper module for serializing FixedBitSet
mod serde_bitset {
    use fixedbitset::FixedBitSet;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(bitset: &FixedBitSet, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let indices: Vec<usize> = bitset.ones().collect();
        indices.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<FixedBitSet, D::Error>
    where
        D: Deserializer<'de>,
    {
        let indices: Vec<usize> = Vec::deserialize(deserializer)?;
        let max_idx = indices.iter().max().copied().unwrap_or(0);
        let mut bs = FixedBitSet::with_capacity(max_idx + 1);
        for idx in indices {
            bs.insert(idx);
        }
        Ok(bs)
    }
}

use crate::cfg::ControlFlowGraph;
use crate::errors::AnalysisError;
use smartmuv_core::ir::{BinOp, Expression, Statement};
use std::collections::HashMap;
use std::time::Instant;

pub struct RdaAnalyzer {
    pub definitions: Vec<Definition>,
    pub block_states: HashMap<NodeIndex, RdaState>,
    // Map variable name to list of definition IDs
    pub var_defs: HashMap<String, Vec<DefId>>,
}

impl RdaAnalyzer {
    pub fn new() -> Self {
        Self {
            definitions: Vec::new(),
            block_states: HashMap::new(),
            var_defs: HashMap::new(),
        }
    }

    pub fn analyze(
        &mut self,
        cfg: &ControlFlowGraph,
        deadline: Option<Instant>,
    ) -> Result<(), AnalysisError> {
        // 1. Collect definitions
        self.collect_definitions(cfg);
        let domain_size = self.definitions.len();

        // 2. Initialize states
        for node in cfg.graph.node_indices() {
            self.block_states.insert(node, RdaState::new(domain_size));
        }

        // 3. Compute Gen and Kill sets
        self.compute_gen_kill(cfg);

        // 4. Iterate (Worklist)
        let mut worklist: Vec<NodeIndex> = cfg.graph.node_indices().collect();

        while let Some(node) = worklist.pop() {
            if let Some(d) = deadline
                && Instant::now() > d
            {
                return Err(AnalysisError::Timeout);
            }

            // Calculate new IN
            let mut new_in = FixedBitSet::with_capacity(domain_size);
            let preds = cfg
                .graph
                .neighbors_directed(node, petgraph::Direction::Incoming);

            for pred in preds {
                if let Some(pred_state) = self.block_states.get(&pred) {
                    new_in.union_with(&pred_state.out_defs);
                }
            }

            let state = self.block_states.get_mut(&node).unwrap();

            state.in_defs = new_in.clone();

            // OUT[node] = GEN[node] U (IN[node] - KILL[node])
            let mut new_out = state.in_defs.clone();
            new_out.difference_with(&state.kill_defs);
            new_out.union_with(&state.gen_defs);

            if state.out_defs != new_out {
                state.out_defs = new_out;
                // Add successors to worklist
                for succ in cfg.graph.neighbors(node) {
                    if !worklist.contains(&succ) {
                        worklist.push(succ);
                    }
                }
            }
        }
        Ok(())
    }

    fn collect_definitions(&mut self, cfg: &ControlFlowGraph) {
        for node in cfg.graph.node_indices() {
            if let Some(block) = cfg.graph.node_weight(node) {
                for (idx, stmt) in block.instructions.iter().enumerate() {
                    self.find_defs_in_stmt(stmt, node, idx);
                }
            }
        }
    }

    fn find_defs_in_stmt(&mut self, stmt: &Statement, block_idx: NodeIndex, instr_idx: usize) {
        match stmt {
            Statement::VariableDefinition { decl, .. } => {
                if let Some(name) = &decl.name {
                    self.add_def(
                        name.clone(),
                        DefinitionKind::VariableDeclaration,
                        block_idx,
                        instr_idx,
                    );
                }
            }
            Statement::Expression { expr, .. } => {
                self.find_defs_in_expr(expr, block_idx, instr_idx);
            }
            // Handle other statements if they can define variables (e.g. inline assembly?)
            _ => {}
        }
    }

    fn find_defs_in_expr(&mut self, expr: &Expression, block_idx: NodeIndex, instr_idx: usize) {
        if let Expression::Binary { lhs, op, .. } = expr
            && matches!(op, BinOp::Assign)
        {
            // LHS is the target
            if let Expression::Identifier(name, _) = &**lhs {
                self.add_def(
                    name.clone(),
                    DefinitionKind::Assignment,
                    block_idx,
                    instr_idx,
                );
            }
            // Recurse? Assignments can be nested? "a = b = c"
            // Yes.
            // Also check RHS.
        }
        // Recurse for other expressions
    }

    fn add_def(&mut self, variable: String, kind: DefinitionKind, block: NodeIndex, instr: usize) {
        let id = self.definitions.len();
        let def = Definition {
            id,
            kind,
            location: Some((block, instr)),
            variable: variable.clone(),
        };
        self.definitions.push(def);
        self.var_defs.entry(variable).or_default().push(id);
    }

    fn compute_gen_kill(&mut self, cfg: &ControlFlowGraph) {
        for node in cfg.graph.node_indices() {
            let mut gen_set = FixedBitSet::with_capacity(self.definitions.len());
            let mut kill = FixedBitSet::with_capacity(self.definitions.len());

            if let Some(block) = cfg.graph.node_weight(node) {
                for (idx, _stmt) in block.instructions.iter().enumerate() {
                    // Find defs generated by this instruction
                    let mut block_defs = Vec::new();
                    // Find all defs in this block
                    for def in &self.definitions {
                        if let Some((b, i)) = def.location
                            && b == node
                            && i == idx
                        {
                            block_defs.push(def.clone());
                        }
                    }

                    for def in block_defs {
                        // This def is generated
                        gen_set.insert(def.id);
                        // It kills all other defs of the same variable
                        if let Some(other_defs) = self.var_defs.get(&def.variable) {
                            for &other_id in other_defs {
                                if other_id != def.id {
                                    kill.insert(other_id);
                                    gen_set.set(other_id, false); // If we generated it earlier in this block, it's now killed
                                }
                            }
                        }
                    }
                }
            }

            let state = self.block_states.get_mut(&node).unwrap();
            state.gen_defs = gen_set;
            state.kill_defs = kill;
        }
    }
}

impl Default for RdaAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
