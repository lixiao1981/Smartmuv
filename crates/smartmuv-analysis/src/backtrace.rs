use crate::MappingInfo;
use crate::cfg::ControlFlowGraph;
use crate::rda::{DefinitionKind, RdaAnalyzer};
use alloy_primitives::U256;
use petgraph::graph::NodeIndex;
use serde::{Deserialize, Serialize};
use smartmuv_core::ir::{BinOp, Expression, Statement};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeySource {
    TransactionSender,
    FunctionParameter,
    Constant,
    FromStorage,
    Range,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyApproximation {
    pub mapping_slot: U256,
    pub sources: Vec<KeySource>,
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AccessPattern {
    Read,
    Write,
    ReadWrite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyInfo {
    pub source: KeyApproximation,
    pub access_pattern: AccessPattern,
}

pub struct Backtracker<'a> {
    cfg: &'a ControlFlowGraph,
    rda: &'a RdaAnalyzer,
    max_depth: usize,
}

impl<'a> Backtracker<'a> {
    pub fn new(cfg: &'a ControlFlowGraph, rda: &'a RdaAnalyzer, max_depth: usize) -> Self {
        Self {
            cfg,
            rda,
            max_depth,
        }
    }

    pub fn backtrack(
        &self,
        expr: &Expression,
        block_idx: NodeIndex,
        stmt_idx: usize,
        mappings: &[MappingInfo],
    ) -> KeyApproximation {
        self.backtrack_recursive(expr, block_idx, stmt_idx, 0, mappings)
    }

    fn backtrack_recursive(
        &self,
        expr: &Expression,
        block_idx: NodeIndex,
        stmt_idx: usize,
        depth: usize,
        mappings: &[MappingInfo],
    ) -> KeyApproximation {
        if depth > self.max_depth {
            return KeyApproximation {
                mapping_slot: U256::ZERO,
                sources: vec![KeySource::Unknown],
                confidence: 0.0,
            };
        }

        match expr {
            Expression::MemberAccess { expr, member, .. } => {
                if let Expression::Identifier(name, ..) = &**expr
                    && name == "msg"
                    && member == "sender"
                {
                    return KeyApproximation {
                        mapping_slot: U256::ZERO,
                        sources: vec![KeySource::TransactionSender],
                        confidence: 1.0,
                    };
                }
                KeyApproximation {
                    mapping_slot: U256::ZERO,
                    sources: vec![KeySource::Unknown],
                    confidence: 0.0,
                }
            }
            Expression::NumberLiteral(..)
            | Expression::StringLiteral(..)
            | Expression::BoolLiteral(..) => KeyApproximation {
                mapping_slot: U256::ZERO,
                sources: vec![KeySource::Constant],
                confidence: 1.0,
            },
            Expression::IndexAccess { expr, .. } => {
                if let Expression::Identifier(name, ..) = &**expr
                    && let Some(mapping) = mappings.iter().find(|m| m.name == *name)
                {
                    return KeyApproximation {
                        mapping_slot: mapping.slot,
                        sources: vec![KeySource::FromStorage],
                        confidence: 1.0,
                    };
                }
                KeyApproximation {
                    mapping_slot: U256::ZERO,
                    sources: vec![KeySource::Unknown],
                    confidence: 0.0,
                }
            }
            Expression::Identifier(name, ..) => {
                let def_ids = self.find_definitions(name, block_idx, stmt_idx);
                if def_ids.is_empty() {
                    return KeyApproximation {
                        mapping_slot: U256::ZERO,
                        sources: vec![KeySource::Unknown],
                        confidence: 0.0,
                    };
                }

                let mut all_sources = Vec::new();
                let mut min_confidence = 1.0;

                for def_id in def_ids {
                    let def = &self.rda.definitions[def_id];
                    match def.kind {
                        DefinitionKind::Parameter => {
                            all_sources.push(KeySource::FunctionParameter);
                        }
                        DefinitionKind::Assignment | DefinitionKind::VariableDeclaration => {
                            if let Some((def_block, def_stmt)) = def.location {
                                // Find the expression assigned to this variable
                                if let Some(assigned_expr) =
                                    self.find_assigned_expression(def_block, def_stmt)
                                {
                                    let result = self.backtrack_recursive(
                                        assigned_expr,
                                        def_block,
                                        def_stmt,
                                        depth + 1,
                                        mappings,
                                    );
                                    all_sources.extend(result.sources);
                                    if result.confidence < min_confidence {
                                        min_confidence = result.confidence;
                                    }
                                } else {
                                    all_sources.push(KeySource::Unknown);
                                    min_confidence = 0.0;
                                }
                            } else {
                                all_sources.push(KeySource::Unknown);
                                min_confidence = 0.0;
                            }
                        }
                    }
                }

                all_sources.sort();
                all_sources.dedup();

                KeyApproximation {
                    mapping_slot: U256::ZERO,
                    sources: all_sources,
                    confidence: min_confidence,
                }
            }
            _ => KeyApproximation {
                mapping_slot: U256::ZERO,
                sources: vec![KeySource::Unknown],
                confidence: 0.0,
            },
        }
    }

    fn find_definitions(&self, name: &str, block_idx: NodeIndex, stmt_idx: usize) -> Vec<usize> {
        let possible_defs = match self.rda.var_defs.get(name) {
            Some(defs) => defs,
            None => return Vec::new(),
        };

        // 1. Check local definitions (in the same block, before current statement)
        let mut local_def = None;
        for &def_id in possible_defs {
            let def = &self.rda.definitions[def_id];
            if let Some((loc_block, loc_idx)) = def.location
                && loc_block == block_idx
                && loc_idx < stmt_idx
            {
                // Found a local definition. Keep the latest one.
                if let Some((_, max_idx)) = local_def {
                    if loc_idx > max_idx {
                        local_def = Some((def_id, loc_idx));
                    }
                } else {
                    local_def = Some((def_id, loc_idx));
                }
            }
        }

        if let Some((id, _)) = local_def {
            return vec![id];
        }

        // 2. Check IN set of the block
        if let Some(state) = self.rda.block_states.get(&block_idx) {
            let mut result = Vec::new();
            for id in state.in_defs.ones() {
                if let Some(def) = self.rda.definitions.get(id)
                    && def.variable == name
                {
                    result.push(id);
                }
            }
            return result;
        }

        Vec::new()
    }

    fn find_assigned_expression(
        &self,
        block_idx: NodeIndex,
        stmt_idx: usize,
    ) -> Option<&'a Expression> {
        if let Some(block) = self.cfg.graph.node_weight(block_idx)
            && let Some(stmt) = block.instructions.get(stmt_idx)
        {
            match stmt {
                Statement::Expression {
                    expr:
                        Expression::Binary {
                            op: BinOp::Assign,
                            rhs,
                            ..
                        },
                    ..
                } => {
                    return Some(rhs);
                }
                Statement::VariableDefinition {
                    value: Some(expr), ..
                } => {
                    return Some(expr);
                }
                _ => {}
            }
        }
        None
    }
}
