这是一个针对 `smartmuv-parser` Crate 的详细设计方案。

该方案严格遵循 `smartmuv_coder_guide.md` 中的安全与工程规范，并深度集成了 `smartmuv-core` 中定义的 `ContractIR` 等数据结构。设计核心在于将 `solang-parser` 生成的原始解析树（Parse Tree, PT）转换为 Smartmuv 静态分析所需的标准化中间表示（IR）。

-----

# Smartmuv Parser 设计方案

## 1\. 核心职责与设计目标

`smartmuv-parser` 的核心职责是充当 **适配器（Adapter）** 和 **标准化器（Normalizer）**：

1.  **解析（Parsing）**：利用 `solang-parser` 将 Solidity 源码转换为原始 AST。
2.  **符号解析（Symbol Resolution）**：构建符号表，解析用户定义类型（Structs, Enums）和继承关系。
3.  **类型转换（Type Lowering）**：将 Solidity 的复杂类型系统映射到 `smartmuv-core` 定义的 `Type` 枚举。
4.  **IR 生成（IR Generation）**：生成符合 `ContractIR` 标准的结构化数据，供后续 `evm`（槽位计算）和 `analysis`（键近似分析）模块使用。

-----

## 2\. 模块结构与依赖

基于 Workspace 结构，模块组织如下：

```text
smartmuv-parser/
├── Cargo.toml
├── src/
│   ├── lib.rs           # 公共入口，导出 Parser 结构体
│   ├── error.rs         # 统一错误定义 (thiserror)
│   ├── context.rs       # 符号表与解析上下文 (Symbol Table)
│   ├── mapper.rs        # 类型映射逻辑 (Solang Type -> Core Type)
│   ├── converter.rs     # 核心转换器 (AST Visitor / Multi-pass Logic)
│   └── utils.rs         # 辅助函数 (Location mapping 等)
```

### 依赖配置 (`Cargo.toml`)

严格限制依赖，确保轻量级与安全性。

```toml
[dependencies]
smartmuv-core = { path = "../smartmuv-core" }
alloy-primitives = { version = "1.4.1", features = ["serde"] }
solang-parser = "0.3.3"  # 使用最新版以支持 Solidity 最新语法
thiserror = "1.0"
tracing = "0.1"          # 结构化日志
itertools = "0.12"       # 高效迭代
```

-----

## 3\. 核心组件设计

### 3.1 错误处理 (`error.rs`)

遵循指南中的 **"禁止 Panic"** 和 **"统一错误"** 原则。

```rust
use thiserror::Error;
use smartmuv_core::types::SourceLocation;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Solidity 语法错误: {0:?}")]
    SyntaxError(Vec<solang_parser::diagnostics::Diagnostic>),

    #[error("未定义的类型引用 '{name}' at {location:?}")]
    UndefinedType { name: String, location: SourceLocation },

    #[error("类型解析深度超限 (Max: {max})")]
    TypeRecursionLimitExceeded { max: usize },

    #[error("不支持的 Solidity 特性: {feature} at {location:?}")]
    UnsupportedFeature { feature: String, location: SourceLocation },
}
```

### 3.2 解析上下文与符号表 (`context.rs`)

由于 Solidity 允许类型后置定义（如在合约末尾定义 Struct，但在开头使用），我们需要一个**符号表**来处理作用域和类型查找。

**设计策略：**

  * **ScopedSymbolTable**: 支持嵌套作用域（全局 -\> 合约 -\> 函数）。
  * **Two-Pass Parsing**:
      * **Pass 1**: 扫描所有 `Struct`, `Enum`, `Contract` 定义，注册到符号表。
      * **Pass 2**: 解析变量声明和函数体，此时可以查表解析具体类型。

<!-- end list -->

```rust
use std::collections::HashMap;
use smartmuv_core::types::Type;

/// 符号类型：用于追踪用户定义的结构体或合约引用
#[derive(Clone, Debug)]
pub enum Symbol {
    Struct(Type),   // 已解析的 Struct 类型
    Enum(Type),     // 已解析的 Enum 类型 (通常处理为 uint8)
    Contract,       // 合约引用 (作为地址处理)
}

pub struct ParsingContext {
    /// 全局符号表：Name -> Symbol
    global_symbols: HashMap<String, Symbol>,
    /// 当前合约作用域符号
    contract_symbols: HashMap<String, Symbol>,
}

impl ParsingContext {
    pub fn resolve_type(&self, name: &str) -> Option<Type> {
        // 优先查找合约内，再查找全局
        self.contract_symbols.get(name)
            .or_else(|| self.global_symbols.get(name))
            .map(|s| match s {
                Symbol::Struct(t) => t.clone(),
                Symbol::Enum(t) => t.clone(),
                Symbol::Contract => Type::address(), // 引用合约等同于 Address
            })
    }
}
```

### 3.3 类型映射器 (`mapper.rs`)

负责将 `solang_parser::pt::Expression` 或 `Type` 转换为 `smartmuv_core::types::Type`。这是连接 Parser 和 Core 的桥梁。

**关键逻辑：**

  * **基本类型**：直接映射（`uint256` -\> `PrimitiveKind::Uint`）。
  * **数组/映射**：递归构建 `Box<Type>`。
  * **用户定义类型**：调用 `ParsingContext` 查找。

<!-- end list -->

```rust
use smartmuv_core::types::{Type, ElementaryType, PrimitiveKind, MappingType};
use solang_parser::pt;
use crate::context::ParsingContext;
use crate::error::ParserError;

pub struct TypeMapper<'a> {
    ctx: &'a ParsingContext,
}

impl<'a> TypeMapper<'a> {
    pub fn convert(&self, pt_type: &pt::Expression) -> Result<Type, ParserError> {
        match pt_type {
            // 基本类型: uint256
            pt::Expression::Type(_, pt::Type::Uint(bits)) => {
                Ok(Type::Elementary(ElementaryType {
                    kind: PrimitiveKind::Uint,
                    byte_size: (bits / 8) as u8,
                }))
            },
            // 映射: mapping(k => v)
            pt::Expression::VariableDeclaration(_, _, ty) => {
               // 处理 Solang AST 中的特殊嵌套结构
               todo!("实现复杂的嵌套类型解包")
            },
            // 用户定义类型引用: MyStruct
            pt::Expression::Variable(id) => {
                self.ctx.resolve_type(&id.name)
                    .ok_or_else(|| ParserError::UndefinedType { 
                        name: id.name.clone(), 
                        location: id.loc.into() 
                    })
            },
            _ => Err(ParserError::UnsupportedFeature { 
                feature: format!("{:?}", pt_type), 
                location: pt_type.loc().into() 
            }),
        }
    }
}
```

### 3.4 核心转换器 (`converter.rs`)

这是主要的业务逻辑入口，实现了从源码到 `Vec<ContractIR>` 的转换流程。

**流程设计：**

1.  **solang::parse**: 生成 PT (Parse Tree)。
2.  **Pre-scan**: 遍历 PT，填充 `ParsingContext`（收集结构体定义）。
3.  **Conversion**: 遍历 PT 中的每个 `ContractDefinition`，生成 `ContractIR`。

<!-- end list -->

```rust
use smartmuv_core::ir::{ContractIR, StateVariableIR, FunctionIR};
use solang_parser::{parse, pt};
use crate::error::ParserError;
use tracing::{instrument, info, warn};

pub struct SourceParser;

impl SourceParser {
    /// 核心入口：解析源码并返回 IR 列表
    #[instrument(skip(src), fields(src_len = src.len()))]
    pub fn parse_str(src: &str) -> Result<Vec<ContractIR>, ParserError> {
        // 1. 调用 Solang 解析
        let (pt, comments) = parse(src, 0).map_err(ParserError::SyntaxError)?;
        
        // 2. 初始化上下文 (Pass 1: Symbol Collection)
        let mut ctx = ParsingContext::new();
        Self::collect_symbols(&pt, &mut ctx)?;

        // 3. 生成 IR (Pass 2: IR Generation)
        let mut contracts = Vec::new();
        for part in &pt.0 {
            if let pt::SourceUnitPart::ContractDefinition(def) = part {
                contracts.push(Self::convert_contract(def, &ctx)?);
            }
        }
        
        info!("Successfully parsed {} contracts", contracts.len());
        Ok(contracts)
    }

    fn convert_contract(
        def: &pt::ContractDefinition, 
        ctx: &ParsingContext
    ) -> Result<ContractIR, ParserError> {
        let name = def.name.as_ref().unwrap().name.clone();
        
        // 提取继承信息
        let inheritance = def.base.iter()
            .map(|base| base.name.identifiers.last().unwrap().name.clone())
            .collect();

        // 提取状态变量
        let mut state_variables = Vec::new();
        for part in &def.parts {
            if let pt::ContractPart::VariableDefinition(var_def) = part {
                let mapper = crate::mapper::TypeMapper::new(ctx);
                // 转换类型
                let ty = mapper.convert(&var_def.ty)?;
                
                // 验证深度 (安全规范要求)
                ty.validate_depth(0, 64).map_err(|_| ParserError::TypeRecursionLimitExceeded { max: 64 })?;

                state_variables.push(StateVariableIR {
                    name: var_def.name.as_ref().unwrap().name.clone(),
                    ty,
                    defined_in: name.clone(), // 当前合约
                    is_immutable: var_def.attrs.iter().any(|a| matches!(a, pt::VariableAttribute::Immutable(_))),
                    is_constant: var_def.attrs.iter().any(|a| matches!(a, pt::VariableAttribute::Constant(_))),
                    source_loc: var_def.loc.into(),
                });
            }
        }

        // TODO: 提取函数 (FunctionIR) - 用于后续 Analysis 模块构建 CFG
        // 此处仅需提取 AST 结构，不需要构建 CFG，CFG 构建属于 smartmuv-analysis

        Ok(ContractIR {
            name,
            state_variables,
            functions: vec![], // 暂留空，待实现 Function Converter
            inheritance,
            constructor: None,
        })
    }
    
    /// Pass 1: 收集 Struct 和 Enum 定义
    fn collect_symbols(pt: &pt::SourceUnit, ctx: &mut ParsingContext) -> Result<(), ParserError> {
        // 遍历所有 Contract 和 SourceUnitPart，构建 Type::Struct 和 Type::Elementary(Enum)
        // 并存入 ctx
        Ok(())
    }
}
```

-----

## 4\. 关键技术决策点

### 4.1 为什么采用 Two-Pass（两遍扫描）?

Solidity 允许使用在文件后面定义的类型。如果是单遍扫描（Single-pass），当解析变量 `MyStruct a;` 时，如果 `MyStruct` 定义在后面，解析器会报错。因此必须先扫描一遍收集所有类型定义，第二遍再进行解析。

### 4.2 AST 到 IR 的“瘦身”策略

`solang-parser` 的 AST 非常详尽，包含了大量对于“状态提取”无用的信息（如 Pragma 版本、具体的 import 路径等）。`smartmuv-parser` 在生成 `ContractIR` 时应执行**激进的剪枝**：

  * **丢弃**：Modifier 定义（除非影响状态）、Pragma、Import 指令（解析后即丢弃）。
  * **保留**：状态变量定义、结构体定义、函数体内的赋值语句（用于键分析）。

### 4.3 与 `smartmuv-core` 的解耦

Parser **只负责**生成 `Type` 和 `ContractIR`。

  * **不计算 Slot**：Slot 计算由 `smartmuv-evm` 负责。
  * **不构建 CFG**：控制流图构建由 `smartmuv-analysis` 负责。
    Parser 的产物是纯净的数据描述。

-----

## 5\. 使用示例

在 `smartmuv-cli` 或测试中调用 Parser 的方式：

```rust
use smartmuv_parser::SourceParser;

fn main() -> anyhow::Result<()> {
    // 1. 读取源码
    let src = std::fs::read_to_string("MyContract.sol")?;

    // 2. 解析
    // 这一步是 CPU 密集型，但在 CLI 中通常无需 spawn_blocking，除非处理大量文件
    let contracts = SourceParser::parse_str(&src)?;

    for contract in contracts {
        println!("Analyzed Contract: {}", contract.name);
        println!("State Variables: {}", contract.state_variables.len());
        
        // 3. 序列化 (用于传递给 Analysis 模块或调试)
        let json = serde_json::to_string_pretty(&contract)?;
        println!("{}", json);
    }
    
    Ok(())
}
```

## 6\. 开发与测试计划

1.  **基础类型映射测试**：编写单元测试，输入简单的 `uint256 a;`，断言生成的 `Type` 结构正确。
2.  **复杂嵌套测试**：测试 `mapping(address => mapping(uint => MyStruct))` 这种深层嵌套结构的解析与深度检查。
3.  **继承解析测试**：验证基类变量是否能被正确识别（虽然 Slot 计算在 EVM 模块，但 Parser 需正确记录继承链字符串）。
4.  **模糊测试 (Fuzzing)**：使用随机生成的 Solidity 代码片段测试 Parser 的鲁棒性，确保不会 Panic。