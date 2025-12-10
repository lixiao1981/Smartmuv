use crate::backtrace::{AccessPattern, Backtracker, KeyInfo};
use crate::cfg::CfgBuilder;
use crate::rda::RdaAnalyzer;
use crate::{AnalysisError, AnalysisResult, AnalyzerConfig, FunctionError, MappingInfo};
use alloy_primitives::U256;
use petgraph::graph::NodeIndex;
use rayon::prelude::*;
use smartmuv_core::ir::{BinOp, ContractIR, Expression, Statement};
use smartmuv_core::types::Type;
use std::time::{Duration, Instant};

pub struct Analyzer {
    config: AnalyzerConfig,
}

impl Analyzer {
    pub fn new(config: AnalyzerConfig) -> Self {
        Self { config }
    }

    pub fn analyze_many(&self, irs: &[ContractIR]) -> Vec<Result<AnalysisResult, AnalysisError>> {
        if self.config.parallel {
            irs.par_iter().map(|ir| self.analyze_contract(ir)).collect()
        } else {
            irs.iter().map(|ir| self.analyze_contract(ir)).collect()
        }
    }

    pub fn analyze_contract(&self, ir: &ContractIR) -> Result<AnalysisResult, AnalysisError> {
        // T011a: Input validation
        if ir.name.is_empty() {
            return Err(AnalysisError::InvalidIR(
                "Contract name is empty".to_string(),
            ));
        }

        let mut mappings = Vec::new();
        let mut slot_counter = U256::ZERO;

        // 1. Identify mappings and assign slots
        for var in &ir.state_variables {
            // Simple slot assignment (assuming all take 1 slot for now)
            // TODO: Implement proper storage layout calculation
            let current_slot = slot_counter;
            slot_counter = slot_counter.checked_add(U256::from(1)).unwrap();

            if let Type::Mapping(m) = &var.ty {
                mappings.push(MappingInfo {
                    name: var.name.clone(),
                    slot: current_slot,
                    key_type: m.key.clone(),
                    value_type: m.value.clone(),
                    keys: Vec::new(),
                });
            }
        }

        let mut function_errors = Vec::new();

        // 2. Analyze functions
        for func in &ir.functions {
            if let Some(body) = &func.body {
                let start_time = Instant::now();
                let timeout = Duration::from_millis(self.config.function_timeout_ms);
                let deadline = Some(start_time + timeout);

                // Build CFG
                let builder = CfgBuilder::new();
                let cfg = builder.build(std::slice::from_ref(body));

                // Run RDA
                let mut rda = RdaAnalyzer::new();
                if let Err(e) = rda.analyze(&cfg, &func.inputs, deadline) {
                    function_errors.push(FunctionError {
                        function_name: func.name.clone(),
                        error: e.to_string(),
                    });
                    continue;
                }

                // Check timeout before backtracking
                if start_time.elapsed() > timeout {
                    function_errors.push(FunctionError {
                        function_name: func.name.clone(),
                        error: "Timeout before backtracking".to_string(),
                    });
                    continue;
                }

                // Instantiate Backtracker
                let backtracker = Backtracker::new(&cfg, &rda, self.config.max_backtrack_depth);

                // T013: Scan for mapping writes
                let mut timed_out = false;
                for node in cfg.graph.node_indices() {
                    if start_time.elapsed() > timeout {
                        function_errors.push(FunctionError {
                            function_name: func.name.clone(),
                            error: "Timeout during backtracking".to_string(),
                        });
                        timed_out = true;
                        break;
                    }

                    let block = &cfg.graph[node];
                    for (stmt_idx, stmt) in block.instructions.iter().enumerate() {
                        if let Statement::Expression { expr, .. } = *stmt
                            && let Expression::Binary {
                                op: BinOp::Assign,
                                lhs,
                                ..
                            } = expr
                        {
                            // Check if lhs is IndexAccess on a mapping
                            self.check_mapping_write(
                                lhs,
                                &mut mappings,
                                &backtracker,
                                node,
                                stmt_idx,
                            );
                        }
                    }
                }
                if timed_out {
                    continue;
                }
            }
        }

        Ok(AnalysisResult {
            contract_address: None,
            contract_name: Some(ir.name.clone()),
            mappings,
            function_errors,
        })
    }

    fn check_mapping_write(
        &self,
        lhs: &Expression,
        mappings: &mut [MappingInfo],
        backtracker: &Backtracker<'_, '_>,
        block_idx: NodeIndex,
        stmt_idx: usize,
    ) {
        // Recursive check for multi-dimensional mappings?
        // For now, simple check: IndexAccess(Identifier(name), index)
        if let Expression::IndexAccess { expr, index, .. } = lhs
            && let Expression::Identifier(name, ..) = &**expr
            && let Some(mapping_idx) = mappings.iter().position(|m| m.name == *name)
        {
            // Found write to mapping `name`
            // Backtrack the key (index)
            let key_approx = backtracker.backtrack(index, block_idx, stmt_idx, mappings);

            mappings[mapping_idx].keys.push(KeyInfo {
                source: key_approx,
                access_pattern: AccessPattern::Write,
            });
        }
    }
}
