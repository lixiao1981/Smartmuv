use petgraph::graph::{DiGraph, NodeIndex};
use serde::{Deserialize, Serialize};
use smartmuv_core::ir::{Expression, Statement};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EdgeType {
    Unconditional,
    True,
    False,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum Terminator {
    #[default]
    None, // Fallthrough to the next block (physically next, or via unconditional jump)
    Jump(NodeIndex),
    Branch {
        cond: Expression,
        then_target: NodeIndex,
        else_target: NodeIndex,
    },
    Return(Option<Expression>),
    Revert {
        error: Expression,
        args: Vec<Expression>,
    },
    Stop,
}

#[derive(Debug, Clone, Serialize)]

pub struct BasicBlock<'a> {

    pub index: NodeIndex,

    pub instructions: Vec<&'a Statement>,

    pub terminator: Terminator,

}



impl<'a> BasicBlock<'a> {

    pub fn new(index: NodeIndex) -> Self {

        Self {

            index,

            instructions: Vec::new(),

            terminator: Terminator::None,

        }

    }



    pub fn add_instruction(&mut self, stmt: &'a Statement) {

        self.instructions.push(stmt);

    }

}



#[derive(Debug, Clone, Serialize)]

pub struct ControlFlowGraph<'a> {

    pub graph: DiGraph<BasicBlock<'a>, EdgeType>,

    pub entry_node: NodeIndex,

    pub exit_node: Option<NodeIndex>,

}



impl<'a> ControlFlowGraph<'a> {

    pub fn new() -> Self {

        let mut graph = DiGraph::new();

        let entry_node = graph.add_node(BasicBlock::new(NodeIndex::new(0)));



        Self {

            graph,

            entry_node,

            exit_node: None,

        }

    }



    pub fn add_block(&mut self) -> NodeIndex {

        let idx = self.graph.node_count();

        let node_idx = NodeIndex::new(idx);

        let block = BasicBlock::new(node_idx);

        self.graph.add_node(block)

    }



    pub fn get_block(&self, index: NodeIndex) -> Option<&BasicBlock<'a>> {

        self.graph.node_weight(index)

    }



    pub fn get_block_mut(&mut self, index: NodeIndex) -> Option<&mut BasicBlock<'a>> {

        self.graph.node_weight_mut(index)

    }

}



impl<'a> Default for ControlFlowGraph<'a> {

    fn default() -> Self {

        Self::new()

    }

}



pub struct CfgBuilder<'a> {

    cfg: ControlFlowGraph<'a>,

    current_block: NodeIndex,

    // Stack for loops: (break_target, continue_target)

    loop_stack: Vec<(NodeIndex, NodeIndex)>,

}



impl<'a> CfgBuilder<'a> {

    pub fn new() -> Self {

        let cfg = ControlFlowGraph::new();

        let current_block = cfg.entry_node;

        Self {

            cfg,

            current_block,

            loop_stack: Vec::new(),

        }

    }



    pub fn build(mut self, statements: &'a [Statement]) -> ControlFlowGraph<'a> {

        for stmt in statements {

            self.process_statement(stmt);

        }

        self.cfg

    }



    fn process_statement(&mut self, stmt: &'a Statement) {

        match stmt {

            Statement::Block { statements, .. } => {

                for s in statements {

                    self.process_statement(s);

                }

            }

            Statement::If {

                cond,

                then_branch,

                else_branch,

                ..

            } => {

                let then_block = self.cfg.add_block();

                // If no else, the else_target is the merge block

                let merge_block = self.cfg.add_block();

                let else_block = if else_branch.is_some() {

                    self.cfg.add_block()

                } else {

                    merge_block

                };



                // Terminate current block with Branch

                let current = self.current_block;

                self.cfg.graph[current].terminator = Terminator::Branch {

                    cond: cond.clone(),

                    then_target: then_block,

                    else_target: else_block,

                };

                self.cfg.graph.add_edge(current, then_block, EdgeType::True);

                self.cfg

                    .graph

                    .add_edge(current, else_block, EdgeType::False);



                // Process Then

                self.current_block = then_block;

                self.process_statement(then_branch);

                // If then block didn't terminate, jump to merge

                if matches!(

                    self.cfg.graph[self.current_block].terminator,

                    Terminator::None

                ) {

                    self.cfg.graph[self.current_block].terminator = Terminator::Jump(merge_block);

                    self.cfg.graph.add_edge(

                        self.current_block,

                        merge_block,

                        EdgeType::Unconditional,

                    );

                }



                // Process Else

                if let Some(else_stmt) = else_branch {

                    self.current_block = else_block;

                    self.process_statement(else_stmt);

                    if matches!(

                        self.cfg.graph[self.current_block].terminator,

                        Terminator::None

                    ) {

                        self.cfg.graph[self.current_block].terminator = 

                            Terminator::Jump(merge_block);

                        self.cfg.graph.add_edge(

                            self.current_block,

                            merge_block,

                            EdgeType::Unconditional,

                        );

                    }

                }



                // Continue from merge block

                self.current_block = merge_block;

            }

            Statement::While { cond, body, .. } => {

                let cond_block = self.cfg.add_block();

                let body_block = self.cfg.add_block();

                let exit_block = self.cfg.add_block();



                // Jump from current to cond

                let current = self.current_block;

                self.cfg.graph[current].terminator = Terminator::Jump(cond_block);

                self.cfg

                    .graph

                    .add_edge(current, cond_block, EdgeType::Unconditional);



                // Cond block branches to body or exit

                self.cfg.graph[cond_block].terminator = Terminator::Branch {

                    cond: cond.clone(),

                    then_target: body_block,

                    else_target: exit_block,

                };

                self.cfg

                    .graph

                    .add_edge(cond_block, body_block, EdgeType::True);

                self.cfg

                    .graph

                    .add_edge(cond_block, exit_block, EdgeType::False);



                // Push loop context

                self.loop_stack.push((exit_block, cond_block));



                // Process body

                self.current_block = body_block;

                self.process_statement(body);



                // Jump back to cond

                if matches!(

                    self.cfg.graph[self.current_block].terminator,

                    Terminator::None

                ) {

                    self.cfg.graph[self.current_block].terminator = Terminator::Jump(cond_block);

                    self.cfg.graph.add_edge(

                        self.current_block,

                        cond_block,

                        EdgeType::Unconditional,

                    );

                }



                self.loop_stack.pop();

                self.current_block = exit_block;

            }

            Statement::DoWhile { body, cond, .. } => {

                let body_block = self.cfg.add_block();

                let cond_block = self.cfg.add_block();

                let exit_block = self.cfg.add_block();



                // Jump from current to body

                let current = self.current_block;

                self.cfg.graph[current].terminator = Terminator::Jump(body_block);

                self.cfg

                    .graph

                    .add_edge(current, body_block, EdgeType::Unconditional);



                // Push loop context (break -> exit, continue -> cond)

                self.loop_stack.push((exit_block, cond_block));



                // Process body

                self.current_block = body_block;

                self.process_statement(body);



                // If body falls through, go to cond

                if matches!(

                    self.cfg.graph[self.current_block].terminator,

                    Terminator::None

                ) {

                    self.cfg.graph[self.current_block].terminator = Terminator::Jump(cond_block);

                    self.cfg.graph.add_edge(

                        self.current_block,

                        cond_block,

                        EdgeType::Unconditional,

                    );

                }



                // Cond block branches to body (True) or exit (False)

                self.cfg.graph[cond_block].terminator = Terminator::Branch {

                    cond: cond.clone(),

                    then_target: body_block,

                    else_target: exit_block,

                };

                self.cfg

                    .graph

                    .add_edge(cond_block, body_block, EdgeType::True);

                self.cfg

                    .graph

                    .add_edge(cond_block, exit_block, EdgeType::False);



                self.loop_stack.pop();

                self.current_block = exit_block;

            }

            Statement::Return { expr, .. } => {

                self.cfg.graph[self.current_block].terminator = Terminator::Return(expr.clone());

                let dead_block = self.cfg.add_block();

                self.current_block = dead_block;

            }

            Statement::Revert { error, args, .. } => {

                self.cfg.graph[self.current_block].terminator = Terminator::Revert {

                    error: error.clone(),

                    args: args.clone(),

                };

                let dead_block = self.cfg.add_block();

                self.current_block = dead_block;

            }

            Statement::Break { .. } => {

                if let Some((break_target, _)) = self.loop_stack.last() {

                    self.cfg.graph[self.current_block].terminator = Terminator::Jump(*break_target);

                    self.cfg.graph.add_edge(

                        self.current_block,

                        *break_target,

                        EdgeType::Unconditional,

                    );

                }

                let dead_block = self.cfg.add_block();

                self.current_block = dead_block;

            }

            Statement::Continue { .. } => {

                if let Some((_, continue_target)) = self.loop_stack.last() {

                    self.cfg.graph[self.current_block].terminator =

                        Terminator::Jump(*continue_target);

                    self.cfg.graph.add_edge(

                        self.current_block,

                        *continue_target,

                        EdgeType::Unconditional,

                    );

                }

                let dead_block = self.cfg.add_block();

                self.current_block = dead_block;

            }

            // Linear statements

            _ => {

                self.cfg.graph[self.current_block].add_instruction(stmt);

            }

        }

    }

}



impl<'a> Default for CfgBuilder<'a> {

    fn default() -> Self {

        Self::new()

    }

}


