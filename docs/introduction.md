---
title: Introduction
weight: 1
---

This package brings [phattarachai/thai-id-card-validation](https://github.com/phattarachai/thai-id-card-validation)
to Laravel for Rust: the check-digit rule for Thai national ID and tax ID numbers, as a
`ValidationRule` for `#[validate(...)]` with a Thai default message.

Laravel for Rust 0.2 has no localization yet, so its own validation messages are English. This
rule answers in Thai, `รหัสบัตรประชาชนไม่ถูกต้อง`, unless you pass a message of your own.

Differences from the PHP package:

- The rule accepts dashes and spaces between the digits, as people type them from the card.
- `normalize_thai_id()` returns the 13 digits without them, ready to store.

For Thai dates, Buddhist-era years and the Thai fiscal year, see
[thaidate-laravel-rust](https://crates.io/crates/thaidate-laravel-rust).
