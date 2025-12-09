# StorageLayout

`StorageLayout` 描述变量名到 `StorageLocation` 的映射，并记录动态槽位参考项。

示例：

```rust
use std::collections::HashMap;
use smartmuv_core::types::{StorageLayout, StorageLocation};

let mut layout = HashMap::new();
layout.insert("x".to_string(), StorageLocation { slot: "0x0".to_string(), offset: 0, size_bytes: 32 });
let sl = StorageLayout { layout, dynamic_slots: vec![] };
let json = serde_json::to_string_pretty(&sl).unwrap();
println!("{}", json);
```
