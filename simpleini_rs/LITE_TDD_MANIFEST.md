# LITE_TDD_MANIFEST.md

## Skeleton

| Sys Module | Rs Module | Item Kind | Item Name | Status | Reason |
| --- | --- | --- | --- | --- | --- |
| simpleini_sys | simpleini_rs | module | simpleini | generated | 已创建 simpleini.rs 模块文件 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | struct | Error | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | field | Error::code | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | const | Error::OK | generated | 已同步常量真值 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | const | Error::UPDATED | generated | 已同步常量真值 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | const | Error::INSERTED | generated | 已同步常量真值 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | const | Error::FAIL | generated | 已同步常量真值 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | const | Error::NOMEM | generated | 已同步常量真值 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | const | Error::FILE | generated | 已同步常量真值 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | Error::from_status | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | Error::is_error | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | Error::is_ok | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | trait_impl | Display for Error | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | trait_impl | std::error::Error for Error | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | type | Result | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | struct | SimpleIni | generated | 已同步最小骨架，raw 字段映射为 SimpleIniHandle 自有类型 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | field | SimpleIni::raw | skipped | sys-internal: raw FFI handle，TDD 实现后替换为 IniData+配置字段 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::new | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::reset | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::is_empty | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::load_file | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::load_data | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::save_file | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::save_string | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_value | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_long | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_bool | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_value | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_value_rc | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_long | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_long_ex | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_long_ex_rc | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_bool | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_bool_ex | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_bool_ex_rc | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_all_sections | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_all_keys | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_section_size | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::delete | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::section_exists | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::key_exists | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_double | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_double | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_double_ex | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_double_ex_rc | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_all_values | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_section | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::delete_value | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_unicode | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::is_unicode | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_multi_key | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::is_multi_key | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_multi_line | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::is_multi_line | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_spaces | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::using_spaces | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_quotes | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::using_quotes | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::set_allow_key_only | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::get_allow_key_only | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::convert_to_store | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | trait_impl | Drop for SimpleIni | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::load_file_fp | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::save_file_fp | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::load_data_istream_file | generated | 已同步最小骨架，方法体保留 RED 信号，cfg(feature = "iostream") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::save_ostream_file | generated | 已同步最小骨架，方法体保留 RED 信号，cfg(feature = "iostream") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::save_output_writer | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::load_data_twice | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::load_file_mem | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIni::load_istream_twice | generated | 已同步最小骨架，方法体保留 RED 信号，cfg(feature = "iostream") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | struct | SimpleIniCase | generated | 已同步最小骨架，raw 字段映射为 SimpleIniCaseHandle 自有类型 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | field | SimpleIniCase::raw | skipped | sys-internal: raw FFI handle，TDD 实现后替换为 IniData+配置字段 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::new | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::load_data | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::get_value | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::section_exists | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::key_exists | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::set_value | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::set_value_rc | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::delete | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::get_all_keys | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::get_section_size | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniCase::get_all_sections | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | trait_impl | Drop for SimpleIniCase | generated | 已同步最小骨架，方法体保留 RED 信号 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | function | utf8_signature | generated | 已同步最小骨架，函数体保留 RED 信号 |
| simpleini_sys::simpleini | none | function | check_status | skipped | sys-internal: 私有辅助函数，直接封装 raw FFI 状态码检查 |
| simpleini_sys::simpleini | none | function | status_code | skipped | sys-internal: 私有辅助函数，直接封装 raw FFI 状态码检查 |
| simpleini_sys::simpleini | none | module | ffi | skipped | raw-ffi: raw bindgen extern block，不应进入 rs 骨架 |
| simpleini_sys::simpleini | none | function | coverage_set_add_entry_fail_after | skipped | sys-internal: FFI-only test injection hook，通过 ffi 直接操作 |
| simpleini_sys::simpleini | none | function | coverage_get_add_entry_fail_after | skipped | sys-internal: FFI-only test injection hook，通过 ffi 直接操作 |
| simpleini_sys::simpleini | none | function | coverage_set_converter_fail_after | skipped | sys-internal: FFI-only test injection hook，通过 ffi 直接操作 |
| simpleini_sys::simpleini | simpleini_rs::simpleini | struct | SimpleIniW | generated | 已同步最小骨架，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | field | SimpleIniW::raw | skipped | sys-internal: raw FFI handle，TDD 实现后替换为 inner: SimpleIni |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniW::new | generated | 已同步最小骨架，方法体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniW::load_file | generated | 已同步最小骨架，方法体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniW::load_data | generated | 已同步最小骨架，方法体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniW::get_value | generated | 已同步最小骨架，方法体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | method | SimpleIniW::save_string | generated | 已同步最小骨架，方法体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | trait_impl | Drop for SimpleIniW | generated | 已同步最小骨架，方法体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | function | utf8_decode | generated | 已同步最小骨架，函数体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | function | utf8_encode | generated | 已同步最小骨架，函数体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys::simpleini | simpleini_rs::simpleini | function | utf8_replacement | generated | 已同步最小骨架，函数体保留 RED 信号，需 cfg(feature = "convert-generic") |
| simpleini_sys | simpleini_rs | reexport | SimpleIniError | generated | 已同步 root re-export，源项已在 rs simpleini 模块中同步 |
| simpleini_sys | simpleini_rs | reexport | SimpleIniResult | generated | 已同步 root re-export，源项已在 rs simpleini 模块中同步 |
| simpleini_sys | simpleini_rs | reexport | SimpleIni | generated | 已同步 root re-export，源项已在 rs simpleini 模块中同步 |
| simpleini_sys | simpleini_rs | reexport | SimpleIniCase | generated | 已同步 root re-export，源项已在 rs simpleini 模块中同步 |
| simpleini_sys | simpleini_rs | reexport | utf8_signature | generated | 已同步 root re-export，源项已在 rs simpleini 模块中同步 |
| simpleini_sys | simpleini_rs | reexport | SimpleIniW | generated | 已同步 root re-export，需 cfg(feature = "convert-generic") |
| simpleini_sys | simpleini_rs | reexport | utf8_decode | generated | 已同步 root re-export，需 cfg(feature = "convert-generic") |
| simpleini_sys | simpleini_rs | reexport | utf8_encode | generated | 已同步 root re-export，需 cfg(feature = "convert-generic") |
| simpleini_sys | simpleini_rs | reexport | utf8_replacement | generated | 已同步 root re-export，需 cfg(feature = "convert-generic") |

## Domains

| Domain | Test Entry | Test Path | Sys Use | Rs Use | Status | Reason |
| --- | --- | --- | --- | --- | --- | --- |
| spec/simpleini | spec_tests | tests/spec_cases/SimpleIni_spec.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniCase, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniCase, simpleini_rs::SimpleIniError | generated | 66/66 tests pass |
| translated/boolean | translated_tests | tests/translated_cases/tests/ts_boolean_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 13/13 tests pass，已实现 LoadData/SaveString/GetBool/SetBool/SetBoolEx/SetUnicode 等核心方法 Rust-native 逻辑 |
| translated/snippets | translated_tests | tests/translated_cases/tests/ts_snippets_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 9/9 tests pass，已实现 get_value/set_value/get_all_sections/get_all_keys/section_exists/key_exists/delete/load_file/save_file/set_value_rc |
| translated/numeric | translated_tests | tests/translated_cases/tests/ts_numeric_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 16/16 tests pass，已实现 get_long/set_long/set_long_ex/get_double/set_double/set_double_ex/ex_rc 系列 |
| translated/bugfix | translated_tests | tests/translated_cases/tests/ts_bugfix_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 4/4 tests pass |
| translated/roundtrip | translated_tests | tests/translated_cases/tests/ts_roundtrip_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 9/9 tests pass，全量回归 336 pass |
| translated/deletion | translated_tests | tests/translated_cases/tests/ts_deletion_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 13/13 tests pass，已实现 delete_value |
| translated/quotes | translated_tests | tests/translated_cases/tests/ts_quotes_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 测试通过，已支持引号解析 |
| translated/sections | translated_tests | tests/translated_cases/tests/ts_sections_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 16/16 tests pass，已实现 get_section |
| translated/multiline | translated_tests | tests/translated_cases/tests/ts_multiline_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 19/19 tests pass，已实现 multiline 解析和序列化 |
| translated/casesensitivity | translated_tests | tests/translated_cases/tests/ts_casesensitivity_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniCase, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniCase, simpleini_rs::SimpleIniError | generated | 14/14 tests pass，SimpleIniCase case-sensitive 实现 |
| translated/edgecases | translated_tests | tests/translated_cases/tests/ts_edgecases_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 测试通过，已修复 CR 行结尾 |
| translated/iostream | translated_tests | tests/translated_cases/tests/ts_iostream_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 测试通过，已实现 load_file_fp/save_file_fp |
| translated/regressions | translated_tests | tests/translated_cases/tests/ts_regressions_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 1/1 tests pass，已实现 reset 行为 |
| translated/generic | translated_tests | tests/translated_cases/tests/ts_generic_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 测试通过，无代码变更 |
| translated/noconvert | translated_tests | tests/translated_cases/tests/ts_noconvert_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 测试通过，无代码变更 |
| translated/utf8 | translated_tests | tests/translated_cases/tests/ts_utf8_translated.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniError | generated | 测试通过，无代码变更 |
| translated/wchar | translated_tests | tests/translated_cases/tests/ts_wchar_translated.rs | simpleini_sys::SimpleIniW | simpleini_rs::SimpleIniW | generated | 8/8 tests pass，已实现 SimpleIniW -> SimpleIni 委托 |
| translated/utf8_conversion | translated_tests | tests/translated_cases/tests/ts_utf8_conversion_translated.rs | simpleini_sys::utf8_decode, simpleini_sys::utf8_encode, simpleini_sys::utf8_replacement | simpleini_rs::utf8_decode, simpleini_rs::utf8_encode, simpleini_rs::utf8_replacement | generated | 3/3 tests pass，已实现 UTF-8 编解码 Rust-native 逻辑 |
| translated/generic_wide | translated_tests | tests/translated_cases/tests/ts_generic_wide_translated.rs | simpleini_sys::SimpleIniW | simpleini_rs::SimpleIniW | generated | 8/8 tests pass，已实现 SimpleIniW -> SimpleIni 委托 |
| coverage/simpleini | spec_tests | tests/coverage_cases/SimpleIni_coverage.rs | simpleini_sys::SimpleIni, simpleini_sys::SimpleIniCase, simpleini_sys::SimpleIniError | simpleini_rs::SimpleIni, simpleini_rs::SimpleIniCase, simpleini_rs::SimpleIniError | generated | 101/101 tests pass |

## 统计信息

- skeleton_generated: 102
- skeleton_skipped: 9
- skeleton_discovered: 0
- skeleton_total: 111
- domains_generated: 21
- domains_skipped: 0
- domains_discovered: 0
- domains_pending: 0
- domains_red: 0
- domains_total: 21
