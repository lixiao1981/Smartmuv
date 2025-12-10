use crate::MappingInfo;
use crate::cfg::ControlFlowGraph;
use crate::rda::{DefinitionKind, RdaAnalyzer};
use alloy_primitives::U256;
use petgraph::graph::NodeIndex;
use serde::{Deserialize, Serialize};
use smartmuv_core::ir::{BinOp, Expression, Statement};
use std::cell::RefCell;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeySource {
    /// 交易发送者
    TransactionSender,
    /// 函数参数
    FunctionParameter,
    /// 常量
    Constant,
    /// 来自存储
    FromStorage,
    /// 范围
    Range,
    /// 未知
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyApproximation {
    /// 映射槽位
    pub mapping_slot: U256,
    /// 键的来源列表
    pub sources: Vec<KeySource>,
    /// 置信度
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AccessPattern {
    /// 读取
    Read,
    /// 写入
    Write,
    /// 读写
    ReadWrite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyInfo {
    /// 键的来源信息
    pub source: KeyApproximation,
    /// 访问模式
    pub access_pattern: AccessPattern,
}

/// 回溯分析器，用于确定变量定义的来源
pub struct Backtracker<'a, 'b> {
    cfg: &'a ControlFlowGraph<'b>,
    rda: &'a RdaAnalyzer,
    max_depth: usize,
    // 缓存: DefId -> Option<KeyApproximation>
    // 使用 Vec 进行 O(1) 访问，避免 HashMap 的哈希开销
    cache: RefCell<Vec<Option<KeyApproximation>>>,
}

impl<'a, 'b> Backtracker<'a, 'b> {
    pub fn new(cfg: &'a ControlFlowGraph<'b>, rda: &'a RdaAnalyzer, max_depth: usize) -> Self {
        // 根据定义的数量预分配缓存
        let num_defs = rda.definitions.len();
        Self {
            cfg,
            rda,
            max_depth,
            cache: RefCell::new(vec![None; num_defs]),
        }
    }

    pub fn backtrack(
        &self,
        expr: &Expression,
        block_idx: NodeIndex,
        stmt_idx: usize,
        mappings: &[MappingInfo],
    ) -> KeyApproximation {
        let mut sources = Vec::new();
        let mut min_confidence = 1.0;
        
        self.backtrack_recursive(expr, block_idx, stmt_idx, 0, mappings, &mut sources, &mut min_confidence);
        
        sources.sort();
        sources.dedup();
        
        KeyApproximation {
            mapping_slot: U256::ZERO, // 槽位通常在顶层或通过特定逻辑确定
            sources,
            confidence: min_confidence,
        }
    }

    fn backtrack_recursive(
        &self,
        expr: &Expression,
        block_idx: NodeIndex,
        stmt_idx: usize,
        depth: usize,
        mappings: &[MappingInfo],
        results: &mut Vec<KeySource>,
        min_confidence: &mut f32,
    ) {
        if depth > self.max_depth {
            results.push(KeySource::Unknown);
            *min_confidence = 0.0;
            return;
        }

        if expr.is_msg_sender() {
            results.push(KeySource::TransactionSender);
            return;
        }
        
        if let Some(_mapping) = expr.as_mapping_access(mappings) {
             results.push(KeySource::FromStorage);
             return;
        }

        match expr {
            Expression::NumberLiteral(..)
            | Expression::StringLiteral(..)
            | Expression::BoolLiteral(..) => {
                results.push(KeySource::Constant);
            },
            Expression::Identifier(name, ..) => {
                let def_ids = self.find_definitions(name, block_idx, stmt_idx);
                if def_ids.is_empty() {
                    results.push(KeySource::Unknown);
                    *min_confidence = 0.0;
                    return;
                }

                for def_id in def_ids {
                    // 1. 检查缓存 (O(1))
                    // 如果此定义已被分析过，直接使用结果
                    if let Some(cached) = &self.cache.borrow()[def_id] {
                        results.extend(cached.sources.clone());
                        if cached.confidence < *min_confidence {
                            *min_confidence = cached.confidence;
                        }
                        continue;
                    }

                    // 2. 分析定义
                    let def = &self.rda.definitions[def_id];
                    
                    let mut sub_results = Vec::new();
                    let mut sub_confidence = 1.0;
                    let mut computed = false;

                    match def.kind {
                        DefinitionKind::Parameter => {
                            sub_results.push(KeySource::FunctionParameter);
                            computed = true;
                        }
                        DefinitionKind::Assignment | DefinitionKind::VariableDeclaration => {
                            if let Some((def_block, def_stmt)) = def.location {
                                // 找到分配给此变量的表达式
                                if let Some(assigned_expr) =
                                    self.find_assigned_expression(def_block, def_stmt)
                                {
                                    self.backtrack_recursive(
                                        assigned_expr,
                                        def_block,
                                        def_stmt,
                                        depth + 1,
                                        mappings,
                                        &mut sub_results,
                                        &mut sub_confidence
                                    );
                                    computed = true;
                                }
                            }
                        }
                    }

                    // 如果未能通过上述逻辑计算出结果（例如未找到赋值表达式），则视为未知
                    if !computed && sub_results.is_empty() {
                        sub_results.push(KeySource::Unknown);
                        sub_confidence = 0.0;
                    }

                    // 3. 更新缓存
                    let approx = KeyApproximation {
                        mapping_slot: U256::ZERO,
                        sources: sub_results.clone(),
                        confidence: sub_confidence,
                    };
                    self.cache.borrow_mut()[def_id] = Some(approx);

                    // 4. 合并到当前结果
                    results.extend(sub_results);
                    if sub_confidence < *min_confidence {
                        *min_confidence = sub_confidence;
                    }
                }
            }
            _ => {
                results.push(KeySource::Unknown);
                *min_confidence = 0.0;
            },
        }
    }

    fn find_definitions(&self, name: &str, block_idx: NodeIndex, stmt_idx: usize) -> Vec<usize> {
        let possible_defs = match self.rda.get_defs_by_name(name) {
            Some(defs) => defs,
            None => return Vec::new(),
        };

        // 1. 检查本地定义（在同一块中，当前语句之前）
        let mut local_def = None;
        for &def_id in possible_defs {
            let def = &self.rda.definitions[def_id];
            if let Some((loc_block, loc_idx)) = def.location
                && loc_block == block_idx
                && loc_idx < stmt_idx
            {
                // 找到本地定义。保留最新的一个。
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

        // 2. 检查块的 IN 集合（已优化）
        if let Some(state) = self.rda.block_states.get(block_idx.index()) {
            let mut result = Vec::new();
            // 优化：遍历变量的可能定义，并检查它们是否在 IN 集合中。
            for &def_id in possible_defs {
                if state.in_defs.contains(def_id) {
                    result.push(def_id);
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
    ) -> Option<&'b Expression> {
        if let Some(block) = self.cfg.graph.node_weight(block_idx)
            && let Some(stmt) = block.instructions.get(stmt_idx)
        {
            // stmt is &&'b Statement (double ref because get returns ref to vec element)
            // No, Vec stores &'b Statement. get returns &(&'b Statement).
            // So we deref once.
            match *stmt {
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

trait ExpressionExt {
    fn is_msg_sender(&self) -> bool;
    fn as_mapping_access<'a>(&self, mappings: &'a [MappingInfo]) -> Option<&'a MappingInfo>;
}

impl ExpressionExt for Expression {
    fn is_msg_sender(&self) -> bool {
        if let Expression::MemberAccess { expr, member, .. } = self {
            if let Expression::Identifier(name, ..) = &**expr
                && name == "msg"
                && member == "sender"
            {
                return true;
            }
        }
        false
    }

    fn as_mapping_access<'a>(&self, mappings: &'a [MappingInfo]) -> Option<&'a MappingInfo> {
        if let Expression::IndexAccess { expr, .. } = self {
            if let Expression::Identifier(name, ..) = &**expr {
                return mappings.iter().find(|m| m.name == *name);
            }
        }
        None
    }
}
