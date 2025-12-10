use fixedbitset::FixedBitSet;
use petgraph::graph::NodeIndex;
use petgraph::visit::NodeIndexable;
use serde::{Deserialize, Serialize};

pub type DefId = usize;
pub type SymbolId = u32;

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
    pub location: Option<(NodeIndex, usize)>, // 块索引和块内的指令索引
    pub variable: SymbolId,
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

// 用于序列化 FixedBitSet 的辅助模块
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
use smartmuv_core::ir::{BinOp, Expression, Parameter, Statement};
use std::collections::HashMap;
use std::time::Instant;

pub struct RdaAnalyzer {
    pub definitions: Vec<Definition>,
    // 使用 Vec 替代 HashMap 以提高性能，索引为 NodeIndex.index()
    pub block_states: Vec<RdaState>,
    // 将变量名映射到定义 ID 列表。索引为 SymbolId。
    pub var_defs: Vec<Vec<DefId>>,
    // 优化：指令到定义 ID 的快速查找表 (NodeIndex, InstrIndex) -> [DefId]
    pub def_lookup: HashMap<(NodeIndex, usize), Vec<DefId>>,
    
    // 符号表
    pub symbol_map: HashMap<String, SymbolId>,
    pub symbols: Vec<String>,
}

impl RdaAnalyzer {
    pub fn new() -> Self {
        Self {
            definitions: Vec::new(),
            block_states: Vec::new(),
            var_defs: Vec::new(),
            def_lookup: HashMap::new(),
            symbol_map: HashMap::new(),
            symbols: Vec::new(),
        }
    }

    pub fn intern_variable(&mut self, name: String) -> SymbolId {
        if let Some(&id) = self.symbol_map.get(&name) {
            return id;
        }
        let id = self.symbols.len() as SymbolId;
        self.symbol_map.insert(name.clone(), id);
        self.symbols.push(name);
        // 扩展 var_defs
        if self.var_defs.len() <= id as usize {
            self.var_defs.resize(id as usize + 1, Vec::new());
        }
        id
    }

    pub fn get_symbol_id(&self, name: &str) -> Option<SymbolId> {
        self.symbol_map.get(name).copied()
    }

    pub fn get_defs_by_name(&self, name: &str) -> Option<&[DefId]> {
        let id = self.get_symbol_id(name)?;
        self.var_defs.get(id as usize).map(|v| v.as_slice())
    }

    pub fn analyze<'a>(
        &mut self,
        cfg: &ControlFlowGraph<'a>,
        params: &[Parameter],
        deadline: Option<Instant>,
    ) -> Result<(), AnalysisError> {
        // 1. 收集定义
        self.collect_definitions(cfg, params);
        let domain_size = self.definitions.len();

        // 2. 初始化状态
        // 使用 node_bound 确保 Vec 足够大以容纳所有可能的 NodeIndex
        let max_node_index = cfg.graph.node_bound();
        self.block_states = (0..max_node_index)
            .map(|_| RdaState::new(domain_size))
            .collect();

        // 3. 计算 Gen 和 Kill 集合
        self.compute_gen_kill(cfg);

        // 4. 迭代 (工作列表算法)
        // 优化：使用逆后序 (Reverse Post-Order) 初始化工作列表以加速收敛
        // 这里简单使用 tarjan_scc 的结果展平并反转作为近似 RPO
        let mut worklist = petgraph::algo::tarjan_scc(&cfg.graph)
            .into_iter()
            .flatten()
            .rev()
            .collect::<Vec<_>>();

        // 优化：复用缓冲区以减少内存分配
        let mut temp_in = FixedBitSet::with_capacity(domain_size);

        while let Some(node) = worklist.pop() {
            if let Some(d) = deadline
                && Instant::now() > d
            {
                return Err(AnalysisError::Timeout);
            }

            // 计算新的 IN 集合
            temp_in.clear(); // 重置而不是重新分配
            let preds = cfg
                .graph
                .neighbors_directed(node, petgraph::Direction::Incoming);

            for pred in preds {
                // 直接通过索引访问 Vec
                if let Some(pred_state) = self.block_states.get(pred.index()) {
                    temp_in.union_with(&pred_state.out_defs);
                }
            }

            let state = &mut self.block_states[node.index()];

            // 只有当 IN 改变时才继续
            if state.in_defs != temp_in {
                state.in_defs.clone_from(&temp_in); // 复用内存

                // OUT[node] = GEN[node] U (IN[node] - KILL[node])
                let mut new_out = state.in_defs.clone();
                new_out.difference_with(&state.kill_defs);
                new_out.union_with(&state.gen_defs);

                if state.out_defs != new_out {
                    state.out_defs = new_out;
                    // 将后继节点加入工作列表
                    for succ in cfg.graph.neighbors(node) {
                        if !worklist.contains(&succ) {
                            worklist.push(succ);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn collect_definitions<'a>(&mut self, cfg: &ControlFlowGraph<'a>, params: &[Parameter]) {
        // Handle parameters
        for param in params {
            if let Some(name) = &param.name {
                self.add_parameter_def(name.clone(), cfg.entry_node);
            }
        }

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
            // 处理其他可能定义变量的语句（例如内联汇编？）
            _ => {}
        }
    }

    fn find_defs_in_expr(&mut self, expr: &Expression, block_idx: NodeIndex, instr_idx: usize) {
        if let Expression::Binary { lhs, op, .. } = expr
            && matches!(op, BinOp::Assign)
        {
            // LHS 是目标
            if let Expression::Identifier(name, _) = &**lhs {
                self.add_def(
                    name.clone(),
                    DefinitionKind::Assignment,
                    block_idx,
                    instr_idx,
                );
            }
            // 递归？赋值可以嵌套吗？"a = b = c"
            // 是的。
            // 还要检查 RHS。
        }
        // 对其他表达式进行递归
    }

    fn add_parameter_def(&mut self, variable: String, entry_node: NodeIndex) {
        let sym_id = self.intern_variable(variable);
        let id = self.definitions.len();
        let def = Definition {
            id,
            kind: DefinitionKind::Parameter,
            location: Some((entry_node, 0)),
            variable: sym_id,
        };
        self.definitions.push(def);
        self.var_defs[sym_id as usize].push(id);
    }

    fn add_def(&mut self, variable: String, kind: DefinitionKind, block: NodeIndex, instr: usize) {
        let sym_id = self.intern_variable(variable);
        let id = self.definitions.len();
        let def = Definition {
            id,
            kind,
            location: Some((block, instr)),
            variable: sym_id,
        };
        self.definitions.push(def);
        self.var_defs[sym_id as usize].push(id);
        
        // 填充查找表
        self.def_lookup
            .entry((block, instr))
            .or_default()
            .push(id);
    }

    fn compute_gen_kill<'a>(&mut self, cfg: &ControlFlowGraph<'a>) {
        for node in cfg.graph.node_indices() {
            let mut gen_set = FixedBitSet::with_capacity(self.definitions.len());
            let mut kill = FixedBitSet::with_capacity(self.definitions.len());

            // Add parameters to GEN set for entry node
            if node == cfg.entry_node {
                for def in &self.definitions {
                    if def.kind == DefinitionKind::Parameter {
                        gen_set.insert(def.id);
                    }
                }
            }

            if let Some(block) = cfg.graph.node_weight(node) {
                for (idx, _stmt) in block.instructions.iter().enumerate() {
                    // 优化：使用查找表直接获取当前指令生成的定义
                    if let Some(def_ids) = self.def_lookup.get(&(node, idx)) {
                        for &def_id in def_ids {
                            let def = &self.definitions[def_id];
                            
                            // 此定义已生成
                            gen_set.insert(def_id);
                            
                            // 它会杀死同一变量的所有其他定义
                            // 现在使用 SymbolId 索引访问 var_defs (O(1))
                            let other_defs = &self.var_defs[def.variable as usize];
                            for &other_id in other_defs {
                                if other_id != def_id {
                                    kill.insert(other_id);
                                    gen_set.set(other_id, false); // 如果我们在此块中较早生成了它，现在它已被杀死
                                }
                            }
                        }
                    }
                }
            }

            let state = &mut self.block_states[node.index()];
            state.gen_defs = gen_set.clone();
            state.out_defs = gen_set; // Initialize OUT = GEN (since IN is empty)
            state.kill_defs = kill;
        }
    }
}

impl Default for RdaAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
