# SmartmuvError

`SmartmuvError` 是一个统一的错误枚举，用于 core crate 中的错误分类。

示例：

```rust
use smartmuv_core::types::SmartmuvError;
let e = SmartmuvError::ParseError("failed to parse".to_string());
println!("{}", e);
```
