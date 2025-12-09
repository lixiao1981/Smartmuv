好的，根据您提供的 Smartmuv Rust 编码规范，我将重新组织并创建一个更精炼、结构化的新版本，**移除所有代码示例和附录内容**，但保留关键原则和要求。

## 🚀 Smartmuv Rust 编码规范 V2.0

### 1. 核心原则与要求

| 优先级 | 原则 | 描述 |
| :--- | :--- | :--- |
| **1 (最高)** | **安全第一** | 处理区块链数据，必须避免溢出、越界等安全漏洞，防止资产损失。 |
| **2** | **正确优先** | 静态分析结果必须准确，宁可保守也不可遗漏。 |
| **3** | **清晰易读** | 代码必须易于阅读和维护，复杂逻辑需有充分注释。 |
| **4** | **性能兼顾** | 在不牺牲前三者的前提下追求性能优化。 |

---

### 2. 工具链与检查

所有 Pull Request (PR) 必须基于最低版本 **1.91.1** 的 Rust 工具链，并强制通过以下检查：

* **格式化**：`cargo fmt --all -- --check`。
* **代码质量**：`cargo clippy --all-targets --all-features -- -D warnings`。
* **测试**：`cargo test --all-features`。
* **文档**：`cargo doc --no-deps --document-private-items`。

---

### 3. 项目结构与模块组织

* **Workspace 结构**：项目采用 Cargo Workspace 组织，核心代码位于 `crates/` 目录下，并有单独的 `tests/` 和 `benches/` 目录。
* **模块文件**：推荐使用**目录 + `mod.rs`** 的模式组织复杂的模块，小型模块可以使用单文件。
* **核心依赖限制**：`smartmuv-core` 只能依赖 `alloy-primitives`, `serde`, 和 `thiserror` 等基础库。
* **统一依赖**：异步运行时统一使用 **`tokio`**，序列化统一使用 **`serde`**。
* **依赖约束**：**禁止**项目间存在**循环依赖**。

---

### 4. 命名规范

| 实体类型 | 风格 | 示例 |
| :--- | :--- | :--- |
| Crate / Module / Variable / Function | `snake_case` | `smartmuv_core`, `compute_slot` |
| Type (Struct/Enum/Trait) | `PascalCase` | `StorageLocation`, `ContractIR` |
| Constant | `SCREAMING_SNAKE_CASE` | `MAX_SLOT_SIZE` |
| Smartmuv IR 类型 | 以 `IR` 后缀 | `ContractIR`, `FunctionIR` |
| Smartmuv 上下文类型 | 以 `Context` 后缀 | `AnalysisContext` |

* **函数约定**：计算/转换使用 `compute_`/`to_`/`into_`；查询使用 `get_`/`find_`/`lookup_`；布尔判断使用 `is_`/`has_`/`can_`。
* **异步函数**：命名应保持一致，**禁止**添加 `_async` 后缀。
* **集合变量**：使用复数命名（如 `variables`, `visited_nodes`）。

---

### 5. 类型设计规范

* **结构体**：字段顺序应按**访问频率和大小**排列，并遵循特定的 `derive` 顺序（`Clone`, `Copy`, `Debug`, `Default`, `Serialize` 等）。
* **枚举**：应用于表示状态机或类型变体，复杂或递归变体应使用 **`Box`** 打破递归。
* **Newtype 模式**：使用 Newtype 模式（如 `DefId(pub usize)`）来增强类型安全，并实现必要的 Trait。
* **Builder 模式**：复杂对象的构造应使用 Builder 模式，方法应以 `with_` 开头，并以 `build()` 结束。
* **智能指针**：单线程共享所有权使用 **`Rc`**，多线程使用 **`Arc`**。鼓励使用 **`Cow`** 避免不必要的克隆。应优先通过设计避免内部可变性，**避免过度使用** `RefCell`/`Mutex`。

---

### 6. 错误处理规范

* **统一错误**：使用 **`thiserror`** 定义统一的 **`SmartmuvError`** 枚举，包含解析、分析、外部包装和内部错误分类。
* **传播与上下文**：使用 **`?` 操作符**传播错误，并必须使用 `map_err` 等方式提供**充足的上下文信息**（如函数名、位置、原因）。
* **禁止 Panic**：**严禁**在库代码中使用 **`unwrap`** 或 **`expect`**，除非有明确文档说明。
* **结构化日志**：必须使用 **`tracing`** 库进行结构化日志，错误日志必须包含上下文和错误信息。

---

### 7. 异步编程规范

* **异步 Trait**：异步 Trait 必须使用 **`async_trait`** 宏。
* **并发控制**：应使用 `tokio::sync::Semaphore` 或类似机制限制并发请求数量。
* **并发模式**：批量请求应使用 `futures::future::try_join_all`。
* **避免阻塞**：**禁止**在 `async` 函数中使用 `std::thread::sleep` 或阻塞 I/O 操作；应使用 `tokio` 提供的异步版本或 `tokio::task::spawn_blocking`。
* **锁管理**：必须**尽快释放**锁，**避免持有锁跨越 `await` 点**。

---

### 8. 内存与性能规范

* **避免分配**：使用 `&str`、`impl Into<String>`、**`Cow`** 避免不必要的堆分配和克隆。
* **迭代器**：优先使用**迭代器组合子**（`map`, `filter`, `any`, `find` 等）而非索引循环。
* **数据结构**：根据场景选择合适的集合（如 `IndexMap` 保持顺序，`HashMap` 频繁查找，`BTreeMap` 排序）。
* **热路径**：性能关键的代码可以使用 **`#[inline]`** 标记，并应通过基准测试 (`criterion`) 验证优化效果。

---

### 9. 文档与注释规范

* **公共文档**：所有公共 API（模块、类型、函数）都必须提供文档注释 (`//!` 或 `///`)。
* **函数文档**：必须包含参数、返回值、示例、**算法说明**、以及可能发生的 **`Panics`** 或 **错误**的详细描述。
* **注释目的**：注释应解释**“为什么”**而非“做什么”。
* **标记**：使用 **`TODO` / `FIXME` / `HACK`** 标记待办事项或临时方案；**`SAFETY`** 标记用于解释 `unsafe` 代码块的安全性。

---

### 10. 安全编码规范

* **数值安全**：所有算术运算必须使用 **`checked` 算术**（如 `checked_add`）防止溢出，或使用 `saturating`，并对 `U256` 使用 `alloy` 提供的安全方法。
* **输入验证**：必须对所有外部输入（源码、配置、外部数据）进行**长度和内容验证**。
* **敏感数据**：敏感数据应使用 **`secrecy`** 库保护，并在 `Debug` 实现中隐藏或脱敏。
* **依赖安全**：使用 **`cargo deny`** 检查依赖漏洞、许可证合规性和版本重复问题。
* **`unsafe` 代码**：任何使用 `unsafe` 的代码块必须提供详细的 **`SAFETY`** 说明，解释为何该代码是内存安全的。

---

### 11. Git 工作流与审查

* **分支策略**：采用 `main` (稳定), `develop` (集成), `feature/*`, `fix/*`, `refactor/*` 的分支模型。
* **Commit 格式**：严格遵循 **`<type>(<scope>): <subject>`** 格式，例如 `feat(analysis): 实现到达定值分析`。
* **PR 检查清单**：PR 必须包含变更描述、变更类型、测试说明，并确认通过所有检查 (`fmt`, `clippy`, **测试**)。
* **代码审查 (CR)**：CR 需覆盖：通用风格、**数值安全**、输入验证、性能优化、测试覆盖率和文档完善度。