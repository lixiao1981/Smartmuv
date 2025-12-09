## **💎 Smartmuv 核心数据结构方案**

smartmuv-core Crate 定义了 Smartmuv 系统的基础数据契约和中间表示（IR）。所有结构体均实现了 serde::Serialize 和 serde::Deserialize，以支持序列化、缓存和跨模块通信.

## ---

**1\. 类型系统与基础结构**

### **1.1 Solidity 类型抽象 (Type)**

Type 是系统的核心类型枚举，将 Solidity 类型映射为 EVM 存储布局所需的属性.

| 变体 | 描述 | EVM 存储属性 |
| :---- | :---- | :---- |
| **Elementary(ElementaryType)** | 基础值类型（uint, address, bool, bytesN） | 包含 byte\_size，用于紧凑打包. |
| **Mapping(Box\<MappingType\>)** | 映射类型 | **动态根类型**，占据一个新 Slot. |
| **Array(Box\<ArrayType\>)** | 数组类型（固定/动态） | 动态数组是**动态根类型**. |
| **Struct(StructRef)** | 结构体类型 | 包含成员列表，用于递归计算打包. |
| **DynamicBytes, DynamicString** | 动态字节和字符串 | **动态根类型**，基槽存长度. |
| **UserDefinedValueType** | 用户自定义值类型 (UDVT) | 存储大小等于其底层类型. |

### **1.2 辅助类型结构**

| 结构名称 | 核心字段 | 职责 |
| :---- | :---- | :---- |
| **ElementaryType** | kind: PrimitiveKind, byte\_size: u8 | 提供精确的字节大小，驱动 SlotPackerContext. |
| **ArrayType** | element: Type, length: ArrayLength | 定义数组元素的类型和长度特性. |
| **StructRef** | name: String, members: Vec\<StructMember\> | 结构体成员列表，按定义顺序排列. |
| **SourceLocation** | file\_id: usize, start: usize, end: usize | 记录代码位置，用于错误报告和回溯. |

## ---

**2\. 合约中间表示 (Contract IR)**

ContractIR 是解析模块（smartmuv-parser）的输出，承载了合约的完整语义信息，是分析和布局模块的输入.

### **2.1 ContractIR**

| 字段 | 结构 | 描述 |
| :---- | :---- | :---- |
| **name** | String | 合约名称. |
| **inheritance** | InheritanceInfo | 包含 **C3 线性化链** (linearization)，确保变量顺序正确. |
| **state\_variables** | Vec\<StateVariableIR\> | 所有状态变量的集合（包括继承自父合约的）. |
| **functions** | Vec\<FunctionIR\> | 合约中的函数定义，用于 CFG 构建. |
| **constructor** | Option\<FunctionIR\> | 构造函数逻辑，用于分析不可变变量初始化. |

### **2.2 StateVariableIR**

| 字段 | 结构 | 职责 |
| :---- | :---- | :---- |
| **name, ty** | String, Type | 变量名称和类型. |
| **defined\_in** | String | 变量最初定义所在的合约名称（处理继承和覆盖）. |
| **is\_immutable** | bool | 标记不可变变量，用于切换到字节码提取策略. |
| **is\_constant** | bool | 标记常量，该变量将被提取模块跳过. |
| **source\_loc** | SourceLocation | 变量定义的源码位置. |

## ---

**3\. EVM 存储布局结构**

这些结构驱动 EVM 布局模块（smartmuv-evm）并为提取模块（smartmuv-extractor）提供寻址表.

| 结构名称 | 核心字段 | 职责 |
| :---- | :---- | :---- |
| **StorageLocation** | slot: U256, offset: u8, size\_bytes: u16 | 描述变量在 EVM 存储中的精确位置，支持紧凑打包. |
| **StorageLayout** | layout: HashMap\<String, StorageLocation\>, dynamic\_slots: Vec\<DynamicSlotReference\> | 完整的变量名 $\\to$ 位置映射，以及动态数据的基槽索引. |
| **DynamicSlotReference** | variable\_name, base\_slot: U256, kind: DynamicKind | 记录 Mapping 和动态数组的基准槽位，用于动态计算. |
| **SlotPackerContext** | current\_slot: U256, current\_offset: u8 | **EVM 布局算法状态机**，模拟 Solidity 编译器的打包行为. |

## ---

**4\. 静态分析 IR (Key Approximation)**

这些结构驱动分析模块（smartmuv-analysis）实现键值推导算法.

### **4.1 控制流图 (ControlFlowGraph) 元素**

* **BasicBlock**: CFG 节点，包含顺序执行的 statements，用于 RDA 的 gen\_set 和 kill\_set.  
* **MappingWriteInfo**: 关键数据结构，捕获程序中所有的 map\[key\] \= value 操作，记录 key\_expression 和关联的 key\_def\_ids.  
* **Expression**: 抽象程序中的值计算，包括 Literal, Variable, FunctionCall, 和 Environment(EnvVar).

### **4.2 键来源推导结果 (KeySource)**

这是回溯分析的最终产物，指导提取器模块如何获取实际的 Key 值.

| 变体 | 描述 | 提取策略（指导 smartmuv-extractor） |
| :---- | :---- | :---- |
| **Constant(Vec\<u8\>)** | 代码中硬编码的 Key 值. | 直接使用该值. |
| **FunctionArgument** | Key 来源于调用函数的入参 | 遍历交易历史，解码 input data 提取参数. |
| **EnvironmentVariable** | Key 来源于环境属性（如 msg.sender） | 遍历交易历史，提取交易发送者 (from). |
| **EventLog** | Key 来源于事件日志的索引参数 | 搜索事件日志，从 topics 中提取 Key. |
| **OneOf(Vec\<KeySource\>)** | 控制流分支导致的多重来源 | 递归尝试提取所有可能的来源. |
| **Unknown** | 无法静态确定的运行时值 | 标记为无法精确提取. |

## ---

**5\. 提取与迁移结果结构**

### **5.1 链交互与提取结果**

* **ChainProvider (Trait)**: 抽象链上数据读取能力的接口，用于解耦 RPC 实现.  
* **ExtractionTask**: 封装单个提取任务的上下文，包括 slot\_index, expected\_type, 和 Mapping 上下文.  
* **ExtractedState**: 最终的状态提取报告.  
* **DecodedValue**: **解码后的值**，将原始 32 字节数据转换为高级语言表示 (Uint, Address, Array 等).

### **5.2 布局差异与迁移辅助**

这些结构驱动升级模块（smartmuv-upgrade）进行新旧合约比对.

* **LayoutDiff**: 存储新旧合约布局对比的详细报告，包括 unchanged, type\_changed, added, removed 列表.  
* **CollisionWarning**: 报告新旧布局中槽位冲突的风险.  
* **MigrationConfig**: 允许用户配置重命名、默认值和忽略的变量，辅助比较器处理复杂迁移场景.

## ---

**6\. 错误处理体系**

整个系统使用统一的错误类型 **SmartmuvError**，并定义统一的 Result 类型：pub type Result\<T\> \= std::result::Result\<T, SmartmuvError\>;.

* **分类**：错误被清晰地分类为 ParseError (包含 SourceLocation), LayoutConflict, CfgBuildError, KeyAnalysisError, 以及对外部 I/O、RPC (RpcError) 和序列化错误的封装.

这份完整的方案定义了 Smartmuv 核心数据结构的所有要素，为后续模块的实现奠定了坚实的基础。