# Thai ID card validation for Laravel for Rust

[![Latest Version on crates.io](https://img.shields.io/crates/v/thai-id-card-validation-laravel-rust.svg?style=flat-square)](https://crates.io/crates/thai-id-card-validation-laravel-rust)
[![Tests](https://img.shields.io/github/actions/workflow/status/phattarachai/thai-id-card-validation-rust/ci.yml?branch=main&label=tests&style=flat-square)](https://github.com/phattarachai/thai-id-card-validation-rust/actions/workflows/ci.yml?query=branch%3Amain)
[![docs.rs](https://img.shields.io/docsrs/thai-id-card-validation-laravel-rust?style=flat-square&logo=docs.rs)](https://docs.rs/thai-id-card-validation-laravel-rust)
[![Rust Version](https://img.shields.io/crates/msrv/thai-id-card-validation-laravel-rust?style=flat-square&label=rust&logo=rust&logoColor=white)](https://crates.io/crates/thai-id-card-validation-laravel-rust)
![Laravel for Rust Version](https://img.shields.io/badge/laravel--rust-0.2%2B-FF2D20?style=flat-square&logo=laravel&logoColor=white)
[![Total Downloads](https://img.shields.io/crates/d/thai-id-card-validation-laravel-rust.svg?style=flat-square)](https://crates.io/crates/thai-id-card-validation-laravel-rust)

Thai national ID and tax ID validation for [Laravel for Rust](https://laravel.com/rust): a rule for
`#[validate(...)]` that checks the 13th digit against the first twelve, accepts the dashes and
spaces people type, and answers in Thai.

It ports [phattarachai/thai-id-card-validation](https://github.com/phattarachai/thai-id-card-validation)
and brings its test cases along. For Thai dates, see
[thaidate-laravel-rust](https://crates.io/crates/thaidate-laravel-rust).

## Installation

Requires Rust 1.99+ and `laravel-rust` 0.2 or later.

```sh
cargo add thai-id-card-validation-laravel-rust
```

The library is imported as `thai_id_card`. There is no service provider to register.

## Usage

`ThaiId` is a `ValidationRule`. A national ID card number and a tax ID (a juristic person's starts
with `0`) use the same check digit, so one rule covers both. Dashes and spaces between the digits
are accepted, and the default message is Thai: `รหัสบัตรประชาชนไม่ถูกต้อง`.

```rust
use thai_id_card::ThaiId;

#[derive(serde::Deserialize, laravel::validation::Validate)]
struct Customer {
    #[validate(required, ThaiId)]
    id_card: String,
    #[validate(ThaiId::message(":attribute ไม่ถูกต้อง"), label = "เลขประจำตัวผู้เสียภาษี")]
    tax_id: Option<String>,
}
```

`ThaiId::message()` replaces the message and fills in `:attribute`. Like every rule but `required`,
it skips missing and blank values, so add `required` when the number must be there.

The rule also works where rules are built by hand:

```rust
use laravel::validation::{Rule, Rules};
use thai_id_card::ThaiId;

let rules = Rules::new().field("id_card", [Rule::required(), Rule::custom(ThaiId)]);
# let _ = rules;
```

It checks the check digit only. A random number with a correct check digit passes; it doesn't
prove the number was issued to anyone. Outside validation, and to store the number without dashes:

```rust
assert!(thai_id_card::is_valid_thai_id("1-7370-63686-01-3"));
assert!(!thai_id_card::is_valid_thai_id("1737063686012"));
assert_eq!(
    thai_id_card::normalize_thai_id("1 7370 63686 01 3").as_deref(),
    Some("1737063686013")
);
```

## Testing

```sh
cargo test --all-targets --all-features
cargo test --doc --all-features
```

The PHP package's test cases live in `tests/thai_id.rs`.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).

## ผู้พัฒนา

พัฒนาและดูแลโดย [บริษัท ภัทรชัย อาร์ทิซาน จำกัด](https://phattarachai.dev) (Phattarachai Artisan)
บริษัทที่ปรึกษาและพัฒนาเว็บ ที่เรียนรู้และแบ่งปันกับชุมชน Laravel
แพ็กเกจนี้แบ่งปันให้ชุมชนนำไปใช้และต่อยอดได้อย่างอิสระ

ดูแพ็กเกจอื่นของเราได้ที่ [phattarachai.dev/open-source](https://phattarachai.dev/open-source)
