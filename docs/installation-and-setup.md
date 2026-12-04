---
title: Installation and setup
weight: 2
---

Requires Rust 1.99+ and `laravel-rust` 0.2 or later.

```sh
cargo add thai-id-card-validation-laravel-rust
```

The library is imported as `thai_id_card`. There is no service provider to register and nothing
to configure: use the rule in `#[validate(...)]`.

```rust
use thai_id_card::ThaiId;

#[derive(serde::Deserialize, laravel::validation::Validate)]
struct Customer {
    #[validate(required, ThaiId)]
    id_card: String,
}
```
