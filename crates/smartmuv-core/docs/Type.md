# Type

`Type` 是对 Solidity 类型系统的抽象。该文档提供基本描述和示例。

示例：

```rust
use smartmuv_core::types::Type;
use smartmuv_core::types::ElementaryType;
use smartmuv_core::types::PrimitiveKind;

let t = Type::Elementary(ElementaryType { kind: PrimitiveKind::Uint, byte_size: 32 });
let json = serde_json::to_string(&t).unwrap();
println!("{}", json);
```
