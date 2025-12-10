# smartmuv-analysis 模块设计文档

> 版本：v0.1（草案）  
> 最后更新：2025-12  
> 关联文档：`SmartMuv_系统设计方案_完整版.md`、`智能合约分析引擎设计.md`

---

## 1. 定位与目标

`smartmuv-analysis` 是 SmartMuv 核心引擎在代码层面的实现载体，聚焦**控制流图构建（CFG）+ 到达定值分析（RDA）+ 键回溯（Key Approximation）**三大能力，为 CLI、服务端 API 以及上层分析/检测器提供统一的分析服务。

本 crate 不负责“解析”和“存储布局推断”，而是基于：

- `smartmuv-parser`：提供统一 IR/AST 视图（源代码或字节码）
- `smartmuv-core`：提供 IR、`StorageLayout`、错误类型、核心类型系统
- `smartmuv-evm`：提供 EVM 字节码相关工具（SSTORE/SLOAD/KECCAK 模式识别等）

本 crate 的核心目标：

- **工程解耦**：将“静态分析引擎”从解析和底层运行时抽离成独立 crate；
- **性能可预期**：以 `petgraph` + `fixedbitset` 为基础，支持全网级别批量分析；
- **API 稳定**：围绕 `Analyzer` / `AnalysisResult` 设计面向业务的高层接口；
- **演进友好**：为过程间分析、符号执行、跨合约分析预留扩展点。

---

## 2. 模块总览

`smartmuv-analysis` 按功能划分为多个内部模块（Rust module），与《系统设计方案》中“核心引擎层”一一对应：

```text
smartmuv-analysis
├── engine        // 统一入口 & 流水线编排
├── cfg           // 控制流图构建与查询
├── rda           // 到达定值分析 & 位集域
├── backtrace     // 键回溯 & KeyApproximation
├── interproc     // 过程间分析（调用图 & 摘要）
├── symbolic      // 可选：符号执行 / 约束求解
└── errors        // 本 crate 内部错误类型
```

各模块高层职责：

| 模块 | 主要职责 | 上游依赖 | 下游使用者 |
|------|----------|----------|------------|
| `engine` | 将 IR → CFG → RDA → 回溯 串成流水线，对外暴露 `Analyzer` | `cfg` / `rda` / `backtrace` | CLI、服务端、测试用例 |
| `cfg` | 按函数构建 CFG、管理基本块与控制流边 | `smartmuv_core::ir`、`petgraph` | `rda`、`backtrace`、`interproc` |
| `rda` | 在 CFG 上执行到达定值分析（不动点迭代） | `cfg`、`fixedbitset` | `backtrace`、检测器 |
| `backtrace` | 从映射写入点回溯键来源，生成 `KeyApproximation` | `cfg`、`rda`、`smartmuv_core::layout`、`smartmuv_core::analysis` | `engine`、插件检测器 |
| `interproc` | 调用图 & 函数摘要（可渐进实现） | `cfg`、`smartmuv_core::ir` | `backtrace`、`rda` |
| `symbolic` | 辅助路径可达性 & 键范围收紧（可选启用） | Z3 等 SMT | `backtrace`、检测器 |
| `errors` | crate 内部错误枚举与封装 | `smartmuv_core::error` | `engine` 对外透传 |

---

## 3. 引擎与对外 API（engine 模块）

### 3.1 `AnalyzerConfig`

分析配置与开关项，贯穿全流程：

```rust
pub struct AnalyzerConfig {
    /// 是否启用多线程并行（合约级）
    pub parallel: bool,

    /// 是否开启过程间分析（调用图 + 摘要）
    pub enable_interproc: bool,

    /// 是否启用符号执行精炼
    pub enable_symbolic: bool,

    /// 是否对 VOI（Variables of Interest）做稀疏 RDA
    pub rda_sparse: bool,

    /// 每个函数最大分析耗时（毫秒）
    pub function_timeout_ms: u64,

    /// 全局最大回溯深度
    pub max_backtrack_depth: usize,
}
```

### 3.2 `Analyzer` 与核心入口

Engine 模块对外暴露统一入口。为了与 `core_datastrct_usege.md` 风格一致，示例中显式引用 `smartmuv-core` 中的类型：

```rust
use smartmuv_core::ir::ContractIR;
use smartmuv_core::layout::StorageLayout;
use smartmuv_core::error::SmartmuvError;

pub struct Analyzer {
    config: AnalyzerConfig,
    // 内部：缓存、线程池等
}

impl Analyzer {
    pub fn new(config: AnalyzerConfig) -> Self;

    pub fn analyze_contract(
        &self,
        contract: &ContractIR,
        layout: &StorageLayout,
    ) -> Result<AnalysisResult, SmartmuvError>;

    pub fn analyze_many<I>(
        &self,
        inputs: I,
    ) -> Vec<Result<AnalysisResult, SmartmuvError>>
    where
        I: IntoIterator<Item = (ContractIR, StorageLayout)>;
}
```

其中 `ContractIR`、`StorageLayout`、`SmartmuvError` 等核心数据结构统一定义在 `smartmuv-core` 中，`smartmuv-parser` 负责基于 Solidity AST/字节码构造 `ContractIR` 实例。`Analyzer` 内部负责：

1. 按函数切分 IR；
2. 调用 `cfg` 模块构建 CFG；
3. 调用 `rda` 执行到达定值分析；
4. 调用 `backtrace` 对映射写入点执行键回溯；
5. 可选：调用 `symbolic` 做结果精炼；
6. 聚合结果为 `AnalysisResult`。

### 3.3 `AnalysisResult` 与查询 API

`AnalysisResult` 设计与《智能合约分析引擎设计》中结果结构保持一致，并复用 `smartmuv-core` 中的基础类型：

```rust
use alloy_primitives::{Address, U256};
use smartmuv_core::types::Type;
use smartmuv_core::analysis::{KeyApproximation, KeySource};

pub struct AnalysisResult {
    pub contract_address: Option<Address>,
    pub contract_name: Option<String>,
    pub mappings: Vec<MappingInfo>,
}

pub struct MappingInfo {
    pub name: String,
    pub slot: U256,
    pub key_type: Type,
    pub value_type: Type,
    pub keys: Vec<KeyInfo>,
}

pub struct KeyInfo {
    pub source: KeyApproximation,
    pub access_pattern: AccessPattern,
}

pub enum AccessPattern {
    Read,
    Write,
    ReadWrite,
}
```

其中 `Type`、`KeyApproximation`、`KeySource` 等抽象类型建议统一放在 `smartmuv-core` 中，`smartmuv-analysis` 只负责基于 CFG/RDA 回填这些结构的具体内容，避免出现两套相似但不兼容的数据结构。

常用查询接口示例：

```rust
impl AnalysisResult {
    /// 查询指定映射名的所有键
    pub fn keys_for_mapping(&self, name: &str) -> Option<&[KeyInfo]> { /* ... */ }
}
```

---

## 4. 控制流图构建（cfg 模块）

### 4.1 核心类型

```rust
pub struct BasicBlock {
    pub id: NodeIndex,
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
    pub source_location: Option<SourceLocation>,
}

pub enum Terminator {
    Jump { target: NodeIndex },
    Branch { condition: VariableRef, t: NodeIndex, f: NodeIndex },
    Return { values: Vec<VariableRef> },
    Revert { message: Option<VariableRef> },
    Unreachable,
}

pub struct ControlFlowGraph {
    pub graph: DiGraph<BasicBlock, EdgeKind>,
    pub entry: NodeIndex,
    pub exit: Option<NodeIndex>,
}

pub enum EdgeKind {
    Fallthrough,
    True,
    False,
    LoopBack,
    Exception,
    Call,
    Return,
}
```

### 4.2 `CfgBuilder` 职责

- 从 `smartmuv_core::ir::FunctionIR` 构建 `ControlFlowGraph`：
  - 识别基本块领导者（leaders），完成 basic block 划分；
  - 为 if/else, loop, break/continue, return, revert 建立对应控制流边；
  - 展开 `modifier` 到函数 CFG；
  - 将 `try/catch` 建模为正常边 + 异常边；
  - 对 `assembly {}` 块保守建模（按标签和跳转构图，并打上 `UnsafeRegion` 标记）。
- 生成：
  - 支配树（dom tree）与回边集合（自然循环识别）；
  - 入度/出度辅助索引（提升 RDA 遍历效率）。

### 4.3 验证与健壮性

cfg 模块内部保持一套轻量级 CFG 校验：

- 所有块从入口可达；
- 所有块终结语义完整（至少有一个终结指令）；
- 前驱/后继信息一致；
- 异常边（revert/throw/require 失败）指向统一“退出/回滚”节点或终止块。

---

## 5. 到达定值分析（rda 模块）

### 5.1 分析域与 Definition

rda 模块围绕“Definition” 建立位集域：

```rust
pub struct Definition {
    pub id: DefinitionId,
    pub variable: VariableRef,
    pub block: NodeIndex,
    pub instr_index: usize,
    pub kind: DefinitionKind,
}

pub enum DefinitionKind {
    LocalAssign,
    Parameter { index: usize },
    ReturnValue,
    StorageLoad { slot: U256 },
    Phi,
}

pub struct RdaDomain {
    pub definitions: Vec<Definition>,
    // internal: DefinitionId -> bit index
}
```

### 5.2 状态结构与算法

```rust
pub struct RdaState {
    pub in_sets: HashMap<NodeIndex, FixedBitSet>,
    pub out_sets: HashMap<NodeIndex, FixedBitSet>,
}

pub struct RdaConfig {
    pub sparse: bool,
    pub timeout_ms: u64,
}

pub struct RdaEngine<'a> {
    cfg: &'a ControlFlowGraph,
    domain: &'a RdaDomain,
    config: RdaConfig,
}

impl<'a> RdaEngine<'a> {
    pub fn compute(&self) -> Result<RdaState, RdaError> { /* Worklist + bitset */ }
}
```

- Gen/Kill 集在构建 `RdaDomain` 时预计算；
- 迭代顺序采用逆后序（Reverse Postorder）以加速收敛；
- 支持**稀疏分析**：仅对与键相关的变量（VOI）构造域，显著降低 bitset 长度；
- 支持**需求驱动**：从 sink 的前驱节点开始，按需向上游扩散。

---

## 6. 键回溯与近似（backtrace 模块）

### 6.1 sink 识别

backtrace 模块负责在 CFG 中找到所有“映射写入汇点（sink）”：

- AST/IR 层面：形如 `balances[user] = amount;` 的 `MappingAccess + Store`；
- 字节码层面：`KECCAK256(key, slot)` 之后紧跟 `SSTORE`。

对应抽象类型：

```rust
pub struct SinkPoint {
    pub block: NodeIndex,
    pub instr_index: usize,
    pub mapping_slot: U256,
    pub key_operand: Operand,
}
```

### 6.2 `KeyBacktracer` 算法

```rust
pub struct KeyBacktracer<'a> {
    pub cfg: &'a ControlFlowGraph,
    pub rda: &'a RdaState,
    pub layout: &'a StorageLayout,
    pub config: &'a AnalyzerConfig,
}

impl<'a> KeyBacktracer<'a> {
    pub fn backtrace_key(&self, sink: &SinkPoint) -> KeyApproximation { /* ... */ }
}
```

核心步骤：

1. 在 sink 所在 basic block 入口的 `IN` 集合中查找 key 对应 `VariableRef` 的定义集合；
2. 对每个 Definition 递归回溯：
   - 若为原子源（`msg.sender`、函数参数、常量、SLOAD 等）则生成相应 `KeySource`；
   - 若为普通赋值则沿 Use-Def 链继续回溯；
   - 若为 Phi/分支合流点，回溯所有来源；
3. 结合 `StorageLayout` 校验哈希盐值（slot index）与目标 mapping 一致；
4. 应用深度限制 + 环检测，避免无限递归；
5. 综合各条路径的 `KeySource`，计算置信度与访问模式（只写 / 只读 / 读写）。

### 6.3 `KeyApproximation` 与置信度

置信度计算与整体设计保持一致：

```rust
pub struct KeyApproximation {
    pub mapping_slot: U256,
    pub mapping_name: Option<String>,
    pub key_type: Type,
    pub sources: Vec<KeySource>,
    pub confidence: f32,
}

pub enum KeySource {
    TransactionSender { confidence: f32 },
    FunctionParameter { index: usize, confidence: f32 },
    Constant { value: ConstantValue, confidence: f32 },
    FromStorage { slot: U256, confidence: f32 },
    Range { lower: U256, upper: U256, confidence: f32 },
    Unknown { confidence: f32 },
}
```

---

## 7. 过程间分析（interproc 模块，增量实现）

### 7.1 调用图与函数摘要

```rust
pub struct CallGraph {
    pub graph: DiGraph<FunctionId, CallSite>,
}

pub struct FunctionSummary {
    pub parameters: Vec<Parameter>,
    pub returns: Vec<ReturnInfo>,
    pub key_relations: Vec<KeyRelation>,
    pub side_effects: Vec<SideEffect>,
}
```

- 调用图用于识别可并行分析的函数子图；
- 函数摘要用于在回溯时跨函数传播键来源信息（例如纯函数 `getKey(address user) returns (bytes32)`）。

### 7.2 策略

- `Inline`：对小函数直接内联到调用方 CFG；
- `Summary`：为复杂函数构建摘要，在调用点应用；
- `ContextSensitive`：为不同调用点维护独立上下文（后续版本考虑）。

---

## 8. 符号执行辅助（symbolic 模块，可选）

### 8.1 使用场景

- 静态分析结果置信度较低时（如 `< 0.6`）；
- 存在路径冲突（不同分支给出不同键模式）；
- 用户显式要求“高精度模式”。

### 8.2 能力边界

- 将路径条件编码为 SMT 约束，验证路径可达性；
- 对数值键（例如 `userId`、数组下标）给出更精确的取值范围；
- 默认关闭，通过 `AnalyzerConfig.enable_symbolic` 控制。

---

## 9. 错误处理与部分结果（errors 模块）

### 10.1 内部错误类型

```rust
pub enum AnalysisError {
    ParseError(String),
    CfgBuildError(String),
    RdaTimeout,
    BacktraceDepthExceeded,
    InterprocUnsupported,
    SymbolicExecError(String),
}
```

`engine` 将这些错误包装为 `SmartmuvError` 或在 `AnalysisResult` 中以“部分结果 + error” 形式返回，保证长任务下系统的健壮性。

---

## 10. 与其他 crates 的集成

- 与 `smartmuv-parser`：
  - 输入 `ContractIr` / `FunctionIr`；
  - 保持对 AST/IR 版本的兼容性（通过 feature flag 适配不同 Solidity 版本）。
- 与 `smartmuv-core`：
  - 复用 `Type`、`StorageLayout`、`KeyApproximation`、`SmartmuvError` 等核心类型；
  - 避免在本 crate 内重复定义同义结构。
- 与 `smartmuv-evm`：
  - 在字节码模式下识别存储访问、映射键哈希等操作；
  - 为无源码合约提供退化但可用的分析能力。

---

## 11. 演进路线（crate 级）

1. **v0.1（当前草案阶段）**
   - 支持函数内 CFG + RDA + 基本键回溯；
   - 仅针对带源码合约（AST/IR 路径）。
2. **v0.2**
   - 引入字节码路径（`smartmuv-evm` 集成），支持无源码合约；
   - 增加稀疏 RDA 与需求驱动回溯。 
3. **v0.3**
   - 实现基础过程间分析：调用图 + 纯函数摘要；
   - 支持简单代理模式的跨合约键追踪。
4. **v1.0**
   - 与《SmartMuv 系统设计方案 v2.0》全面对齐；
   - 稳定公开 API，进入长期兼容维护阶段。

---

> 本文档重点描述 `smartmuv-analysis` crate 内部模块划分与对外接口，不重复系统层面的背景和场景说明，详见 `SmartMuv_系统设计方案_完整版.md` 与 `智能合约分析引擎设计.md`。