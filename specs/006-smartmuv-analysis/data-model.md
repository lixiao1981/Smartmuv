# Data Model: SmartMuv Analysis

**Feature**: `006-smartmuv-analysis`
**Status**: Draft

## Core Entities

### AnalyzerConfig
Configuration for the analysis engine.

| Field | Type | Description |
| :--- | :--- | :--- |
| `parallel` | `bool` | Enable multi-threaded batch analysis. |
| `enable_interproc` | `bool` | Enable inter-procedural analysis (call graph). |
| `rda_sparse` | `bool` | Enable sparse RDA optimization. |
| `function_timeout_ms` | `u64` | Max time per function (ms). |
| `max_backtrack_depth` | `usize` | Max depth for key backtracking. |

### AnalysisResult
The final output of the analysis.

| Field | Type | Description |
| :--- | :--- | :--- |
| `contract_address` | `Option<Address>` | Address of the analyzed contract. |
| `contract_name` | `Option<String>` | Name of the contract. |
| `mappings` | `Vec<MappingInfo>` | List of detected mappings and their keys. |
| `function_errors` | `Vec<FunctionError>` | List of errors encountered during function analysis. |

### FunctionError
Details about a failure in analyzing a specific function.

| Field | Type | Description |
| :--- | :--- | :--- |
| `function_name` | `String` | Name of the function that failed. |
| `error` | `String` | Error message (e.g., "Timeout", "Depth Exceeded"). |

### MappingInfo
Details about a specific storage mapping.

| Field | Type | Description |
| :--- | :--- | :--- |
| `name` | `String` | Variable name of the mapping. |
| `slot` | `U256` | Storage slot index. |
| `key_type` | `Type` | Type of the mapping key. |
| `value_type` | `Type` | Type of the mapping value. |
| `keys` | `Vec<KeyInfo>` | List of keys accessed in this mapping. |

### KeyInfo
Information about a specific key access.

| Field | Type | Description |
| :--- | :--- | :--- |
| `source` | `KeyApproximation` | The origin of the key. |
| `access_pattern` | `AccessPattern` | Read, Write, or ReadWrite. |

### KeyApproximation
Describes the origin of a key with confidence level.

| Field | Type | Description |
| :--- | :--- | :--- |
| `mapping_slot` | `U256` | The slot of the mapping being accessed. |
| `sources` | `Vec<KeySource>` | Potential sources of the key. |
| `confidence` | `f32` | Confidence score (0.0 - 1.0). Unknown sources default to 0.1. |

### KeySource (Enum)
The specific origin type.

- `TransactionSender`: `msg.sender` / `tx.origin`
- `FunctionParameter`: Argument passed to the function
- `Constant`: Hardcoded value
- `FromStorage`: Loaded from another storage slot
- `Range`: A numeric range (e.g., loop index)
- `Unknown`: Could not be determined

## Internal Structures (CFG & RDA)
- `FromStorage`: Loaded from another storage slot
- `Range`: A numeric range (e.g., loop index)
- `Unknown`: Could not be determined

## Internal Structures (CFG & RDA)

### BasicBlock
A node in the Control Flow Graph.

| Field | Type | Description |
| :--- | :--- | :--- |
| `id` | `NodeIndex` | Graph node ID. |
| `instructions` | `Vec<Instruction>` | Linear sequence of IR instructions. |
| `terminator` | `Terminator` | How the block ends (Jump, Branch, Return). |

### Definition
A variable definition point for RDA.

| Field | Type | Description |
| :--- | :--- | :--- |
| `id` | `DefinitionId` | Unique ID. |
| `variable` | `VariableRef` | The variable being defined. |
| `block` | `NodeIndex` | Block where definition occurs. |
| `kind` | `DefinitionKind` | Assignment, Param, Phi, etc. |

### RdaState
The result of Reaching Definitions Analysis.

| Field | Type | Description |
| :--- | :--- | :--- |
| `in_sets` | `Map<NodeIndex, BitSet>` | Definitions reaching the start of a block. |
| `out_sets` | `Map<NodeIndex, BitSet>` | Definitions reaching the end of a block. |
