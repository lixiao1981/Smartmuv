# KeySource

`KeySource` 表示静态分析中键（mapping key）来源的抽象。

示例：

```rust
use smartmuv_core::types::KeySource;
let k = KeySource::EnvironmentVariable("msg.sender".to_string());
let json = serde_json::to_string(&k).unwrap();
println!("{}", json);
```
