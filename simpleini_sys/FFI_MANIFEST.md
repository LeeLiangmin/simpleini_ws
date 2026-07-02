# FFI_MANIFEST.md

## SimpleIni FFI 处理清单

| Source Type | Source | Completed Interfaces | C ABI Shims | Safe Binding | Status | Reason |
|---|---|---|---|---|---|---|
| baseline | SimpleIni.h | simpleini_create,simpleini_destroy,simpleini_reset,simpleini_is_empty,simpleini_load_file,simpleini_load_data,simpleini_save_file,simpleini_save_string,simpleini_free_string,simpleini_get_value,simpleini_get_long_value,simpleini_get_bool_value,simpleini_set_value,simpleini_set_long_value,simpleini_set_bool_value,simpleini_get_all_sections,simpleini_get_all_keys,simpleini_get_section_size,simpleini_delete,simpleini_section_exists,simpleini_key_exists,simpleini_last_error_message | simpleini_sys/shim/simpleini_ffi.h,simpleini_sys/shim/simpleini_ffi.cpp | simpleini_sys/src/simpleini.rs | generated | baseline批量暴露: CSimpleIniA 22个C ABI函数, 16 smoke tests pass, coverage 56.43% |
| baseline | tests/ts-boolean.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-bugfix.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-casesensitivity.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-deletion.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-edgecases.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-generic.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-iostream.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-multiline.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-noconvert.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-numeric.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-quotes.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-regressions.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-roundtrip.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-sections.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-snippets.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-utf8-conversion.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-utf8.cpp | none | none | none | skipped | upstream-skip: spec中标记为测试文件 |
| baseline | tests/ts-wchar.cpp | none | none | none | skipped | upstream-skip: Windows平台测试文件 |
| spec-origin | spec:specs/SimpleIni.spec.md@ffi-1 | simpleini_set_unicode,simpleini_is_unicode,simpleini_set_multi_key,simpleini_is_multi_key,simpleini_set_multi_line,simpleini_is_multi_line,simpleini_set_spaces,simpleini_using_spaces,simpleini_set_quotes,simpleini_using_quotes,simpleini_set_allow_key_only,simpleini_get_allow_key_only | simpleini_sys/shim/simpleini_ffi.h,simpleini_sys/shim/simpleini_ffi.cpp | simpleini_sys/src/simpleini.rs | generated | spec-origin: 配置接口12个C ABI函数, 9 smoke tests |
| spec-origin | spec:specs/SimpleIni.spec.md@ffi-2 | simpleini_get_double_value,simpleini_set_double_value,simpleini_get_all_values,simpleini_get_section,simpleini_delete_value,simpleini_set_long_value(hex) | simpleini_sys/shim/simpleini_ffi.h,simpleini_sys/shim/simpleini_ffi.cpp | simpleini_sys/src/simpleini.rs | generated | spec-origin: 数值/删除扩展6 functions + SetLongValue hex overload, 7 smoke tests pass |
| spec-origin | spec:specs/SimpleIni.spec.md@ffi-3 | simpleini_convert_to_store,simpleini_utf8_signature,simpleini_case_create,simpleini_case_destroy,simpleini_case_load_data,simpleini_case_get_value,simpleini_case_section_exists | simpleini_sys/shim/simpleini_ffi.h,simpleini_sys/shim/simpleini_ffi.cpp | simpleini_sys/src/simpleini.rs | generated | spec-origin: GetConverter(convert_to_store), SI_UTF8_SIGNATURE, CSimpleIniCaseA(case_create/destroy/load_data/get_value/section_exists) 5+3 function total=8, 6 smoke tests pass |
| spec-origin | spec:specs/SimpleIni.spec.md@ffi-4 | simpleini_load_file_fp,simpleini_save_file_fp,simpleini_load_data_istream_file,simpleini_save_ostream_file,simpleini_save_output_writer | simpleini_sys/shim/simpleini_ffi.h,simpleini_sys/shim/simpleini_ffi.cpp | simpleini_sys/src/simpleini.rs | generated | spec-origin: P0 FILE*/istream/ostream/OutputWriter接口(LoadFile(FILE*)/SaveFile(FILE*)/LoadData(istream via ifstream)/Save(ostream via ofstream)/Save(OutputWriter callback)) 5功能7CABI函数,8 smoke tests pass; P1 wide-char blocked: Linux默认SI_NO_CONVERSION不定义SI_HAS_WIDE_FILE需-DSI_CONVERT_GENERIC; P2 ffi-skip: Entry/SI_GenericCase/SI_GenericNoCase/SI_ConvertA纯编译时模板类型/CSimpleIniW/CSimpleIniCaseW宽字符模板实例化当前FFI仅面向char类型 |
| translation-origin | translate:tests/ts-snippets.cpp@ffi-1 | simpleini_set_value(nullable) | simpleini_sys/shim/simpleini_ffi.h,simpleini_sys/shim/simpleini_ffi.cpp | simpleini_sys/src/simpleini.rs | generated | translation-origin: set_value key/value参数改为Option<&str>,None时传递NULL到CABI(C ABI已支持NULL),1smoke test;来源TestSnippets.TestModifyingData(ts-snippets.cpp:202,208)调用SetValue(section,nullptr,nullptr)创建空section |

## 统计信息

- generated: 6
- skipped: 18
- pending: 0
- total: 24
