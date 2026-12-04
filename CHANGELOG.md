# Changelog

All notable changes to `thai-id-card-validation-laravel-rust` are documented in this file.

## 0.1.0 - 2026-12-04

- The `ThaiId` validation rule for Thai national ID and tax ID numbers, with a Thai default message.
- `is_valid_thai_id()` and `normalize_thai_id()`, which accept dashes and spaces between the digits.
- Moved out of `thaidate-laravel-rust` 0.1.0, which has been yanked.
