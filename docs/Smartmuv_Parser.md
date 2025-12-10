# Smartmuv Parser 特性与使用文档

## 1. 简介 (Introduction)

`smartmuv-parser` 是 Smartmuv 编译工具链的前端核心组件。它负责将 Solidity 源代码解析为 Smartmuv 中间表示 (IR)，并执行深度的语义分析以确保代码的正确性、类型安全以及与 Solana 模型的兼容性。

该组件不仅是一个语法解析器，更是一个完整的语义分析引擎，能够理解 Solidity 代码的结构、作用域、类型系统以及控制流。

## 2. 核心特性 (Core Features)

### 2.1 完整的 Solidity 语法支持
解析器支持最新的 Solidity 语法标准，能够处理复杂的合约结构：
*   **控制流语句**: `if`, `else`, `while`, `do-while`, `for`, `break`, `continue`, `return`, `try-catch`。
*   **表达式**: 二元运算、一元运算、函数调用、成员访问、索引访问、元组解构、`new` 表达式等。
*   **定义**: 合约 (Contract)、接口 (Interface)、库 (Library)、函数、修饰器 (Modifier)、事件 (Event)、错误 (Error)。

### 2.2 多阶段语义分析 (Multi-Pass Semantic Analysis)
为了处理复杂的符号依赖和前向引用，解析器采用三阶段分析策略：
1.  **Pass 1: 发现 (Discovery)**
    *   扫描所有源文件。
    *   收集顶层符号定义（合约、结构体、枚举、函数）。
    *   建立初步的符号表 (`SymbolTable`)。
2.  **Pass 2: 解析 (Resolution)**
    *   解析类型引用（将字符串类型的名称关联到具体的 `Type` 定义）。
    *   解析继承关系（基类合约）。
    *   解析结构体成员和函数签名。
    *   验证类型定义的有效性（如检测循环依赖）。
3.  **Pass 3: 分析 (Body Analysis)**
    *   深入函数体内部。
    *   解析变量声明和引用。
    *   验证作用域规则（Shadowing 检查）。
    *   执行类型检查（如赋值类型匹配）。
    *   验证控制流语义（如 `break` 只能在循环中使用）。

### 2.3 强大的类型系统
完整映射 Solidity 类型系统到 Smartmuv IR：
*   **基本类型**: `uint`, `int`, `address`, `bool`, `bytes`, `string`。
*   **复杂类型**: `mapping`, `array` (定长/变长), `function` 类型。
*   **用户定义类型**: `struct`, `enum`, `contract` 类型。
*   **存储位置**: 准确追踪 `storage`, `memory`, `calldata` 引用。

### 2.4 Solana 专用注解支持
为了支持生成 Anchor 框架代码，解析器内置了对特定文档注释（Doc Comments）的提取功能：
*   `@payer(account_name)`: 指定初始化账户的支付者。
*   `@space(size_bytes)`: 指定账户所需的存储空间。
*   `@seed(string_literal)`: 指定 PDA 推导的种子。

### 2.5 Yul 汇编支持
支持解析 Solidity 中的内联汇编 (`assembly { ... }`) 块。
*   将 Yul 代码解析为不透明的 AST 节点 (`YulBlock`)。
*   保留 Yul 语法结构以便后续处理或透传。

### 2.6 容错式错误收集
采用累积式错误报告机制 (`Diagnostic Collection`)：
*   解析过程中发现错误不会立即崩溃。
*   收集所有语法和语义错误，并在分析结束后统一报告。
*   提供精确的错误位置信息（文件名、行号、列号）。

## 3. 架构设计 (Architecture)

数据流向如下：

```mermaid
graph LR
    A[Solidity Source] --> B(Solang Parser);
    B --> C{Converter};
    C --> D[Raw Smartmuv IR];
    D --> E{Analyzer};
    E -- Pass 1 --> F[Symbol Table];
    E -- Pass 2 --> G[Resolved Types];
    E -- Pass 3 --> H[Validated IR];
```

*   **Converter**: 负责将 `solang-parser` 生成的 Parse Tree (PT) 转换为 Smartmuv 定义的强类型 IR。
*   **Mapper**: 负责类型系统的映射逻辑，处理 Solidity AST 类型到 Smartmuv Core Types 的转换。
*   **Analyzer**: 核心分析引擎，维护符号表和作用域栈，执行语义检查。

## 4. 使用指南 (Usage Guide)

### 4.1 引入依赖

在项目的 `Cargo.toml` 中添加：

```toml
[dependencies]
smartmuv-parser = { path = "../crates/smartmuv-parser" }
smartmuv-core = { path = "../crates/smartmuv-core" }
```

### 4.2 基本代码示例

```rust
use smartmuv_parser::{ParserConfig, SourceParser};
use smartmuv_parser::utils::NoOpImportResolver;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 准备源码
    let source_code = r#"
        // @program_id("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS")
        contract Counter {
            uint256 public count;
            
            /// @payer(user)
            /// @space(8 + 8)
            constructor() {
                count = 0;
            }

            function increment() public {
                count += 1;
            }
        }
    "#;

    // 2. 配置解析器
    let config = ParserConfig {
        recursion_limit: 64, // 防止深度递归导致的栈溢出
        import_resolver: Box::new(NoOpImportResolver), // 自定义 import 处理逻辑
    };

    // 3. 创建解析器实例
    let mut parser = SourceParser::new(config);

    // 4. 执行解析
    let source_unit = parser.parse_str(source_code)?;

    println!("解析成功！");
    
    // 5. 访问解析结果 (IR)
    if let Some(contract) = source_unit.contracts.first() {
        println!("合约名称: {}", contract.name);
        println!("状态变量数量: {}", contract.state_variables.len());
        println!("函数数量: {}", contract.functions.len());
        
        // 检查注解
        if let Some(ctor) = &contract.constructor {
            println!("构造函数注解: {:?}", ctor.annotations);
        }
    }

    Ok(())
}
```

### 4.3 错误处理

解析器会返回 `ParserError`，其中可能包含语法错误或语义错误列表。

```rust
match parser.parse_str(bad_source) {
    Ok(_) => println!("解析成功"),
    Err(e) => match e {
        smartmuv_parser::ParserError::SyntaxError(diagnostics) => {
            for diag in diagnostics {
                println!("语法错误: {}", diag.message);
            }
        },
        smartmuv_parser::ParserError::SemanticError(errors) => {
            for err in errors {
                println!("语义错误: {} at {:?}", err.message, err.loc);
            }
        },
        _ => println!("其他错误: {:?}", e),
    }
}
```

## 5. API 参考 (API Reference)

### `SourceParser`
*   `new(config: ParserConfig) -> Self`: 创建一个新的解析器实例。
*   `parse_str(src: &str) -> Result<SourceUnit, ParserError>`: 解析单个字符串源码。
*   `parse_file(path: &Path) -> Result<SourceUnit, ParserError>`: 解析文件，支持通过 `ImportResolver` 处理 `import` 语句。

### `ParserConfig`
*   `recursion_limit`: `usize` - 解析器的最大递归深度，用于防止栈溢出攻击。
*   `import_resolver`: `Box<dyn ImportResolver>` - 处理文件导入的 trait 对象。

### `ImportResolver` (Trait)
*   `resolve(&self, path: &str) -> Result<String, String>`: 给定导入路径，返回文件内容。

## 6. 测试策略

项目包含全面的测试套件，覆盖了各个功能模块：

*   **`parser_test.rs`**: 测试基础语法解析、合约结构、继承关系。
*   **`analyzer_test.rs`**: 测试符号解析、作用域规则、变量遮蔽 (Shadowing)。
*   **`type_resolution_test.rs`**: 专门测试类型系统的解析，包括结构体、枚举和无效类型检测。
*   **`annotations_test.rs`**: 测试 Solana 文档注释的提取和解析。
*   **`yul_test.rs`**: 测试内联汇编块的解析。
*   **`integration_test.rs`**: 使用真实的 ERC20 合约代码进行集成测试。

运行所有测试：
```bash
cargo test -p smartmuv-parser
```
