# ContractIR

`ContractIR` 表示解析器输出的合约中间表示，包含合约名、继承线性化、状态变量和函数占位符等。

示例：

```rust
use smartmuv_core::types::ContractIR;

let ir = ContractIR {
    name: "MyContract".to_string(),
    inheritance: vec![],
    state_variables: vec![],
    functions: vec![],
    constructor: None,
};
let json = serde_json::to_string_pretty(&ir).unwrap();
println!("{}", json);
```
