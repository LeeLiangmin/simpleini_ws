# TRANSLATION_MANIFEST.md

## Files

| Test File | Status | Reason |
| --- | --- | --- |
| tests/ts_boolean.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_bugfix.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_casesensitivity.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_deletion.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_edgecases.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_generic.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_iostream.cpp | generated | 2个翻译已完成，2个跳过 |
| tests/ts_multiline.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_noconvert.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_numeric.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_quotes.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_regressions.cpp | generated | 1个翻译已完成，7个跳过 |
| tests/ts_roundtrip.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_sections.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_snippets.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts_utf8.cpp | generated | 所有测试函数已翻译完成 |
| tests/ts-utf8-conversion.cpp | generated | 部分翻译完成：3个SI_UTF8测试已翻译，5个需求参数化/系统库/外部数据，保持skipped |
| tests/ts_wchar.cpp | generated | CSimpleIniW shim已添加，8个测试全部翻译 |

## Details

| Test File | Test Function | Rust Test | FFI Request | Assertion Count | Status | Reason |
| --- | --- | --- | --- | --- | --- | --- |
| tests/ts_boolean.cpp | TestBoolean.TestGetBoolValueTrue | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testgetboolvaluetrue | none | 7 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestGetBoolValueFalse | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testgetboolvaluefalse | none | 7 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestGetBoolValueCaseInsensitive | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testgetboolvaluecaseinsensitive | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestGetBoolValueUnrecognized | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testgetboolvalueunrecognized | none | 9 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestGetBoolValueMissing | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testgetboolvaluemissing | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestSetBoolValue | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testsetboolvalue | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestSetBoolValueUpdate | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testsetboolvalueupdate | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestSetBoolValueFormat | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testsetboolvalueformat | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestGetBoolValueWhitespace | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testgetboolvaluewhitespace | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestBooleanMultikey | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testbooleanmultikey | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestSetBoolValueForceReplace | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testsetboolvalueforcereplace | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestBooleanRoundtrip | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testbooleanroundtrip | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_boolean.cpp | TestBoolean.TestBoolValueOfTypo | tests::ts_boolean_translated::test_translate_ts_boolean_testboolean_testboolvalueoftypo | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_bugfix.cpp | TestBugFix.TestEmptySection | tests::ts_bugfix_translated::test_translate_ts_bugfix_testbugfix_testemptysection | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_bugfix.cpp | TestBugFix.TestMultiLineIgnoreTrailSpace0 | tests::ts_bugfix_translated::test_translate_ts_bugfix_testbugfix_testmultilineignoretrailspace0 | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_bugfix.cpp | TestBugFix.TestMultiLineIgnoreTrailSpace1 | tests::ts_bugfix_translated::test_translate_ts_bugfix_testbugfix_testmultilineignoretrailspace1 | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_bugfix.cpp | TestBugFix.TestMultiLineIgnoreTrailSpace2 | tests::ts_bugfix_translated::test_translate_ts_bugfix_testbugfix_testmultilineignoretrailspace2 | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestSectionCaseInsensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testsectioncaseinsensitive | none | 8 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestKeyCaseInsensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testkeycaseinsensitive | none | 8 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestSetValueCaseInsensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testsetvaluecaseinsensitive | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseSensitive.TestSectionCaseSensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcasesensitive_testsectioncasesensitive | none | 9 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseSensitive.TestKeyCaseSensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcasesensitive_testkeycasesensitive | none | 9 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseSensitive.TestSetValueCaseSensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcasesensitive_testsetvaluecasesensitive | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestDeleteCaseInsensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testdeletecaseinsensitive | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseSensitive.TestDeleteCaseSensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcasesensitive_testdeletecasesensitive | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestGetAllKeysCaseInsensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testgetallkeyscaseinsensitive | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseSensitive.TestGetAllKeysCaseSensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcasesensitive_testgetallkeyscasesensitive | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestValueCaseSensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testvaluecasesensitive | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestUnicodeCaseSensitive | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testunicodecasesensitive | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseInsensitive.TestRoundtripPreservesCase | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcaseinsensitive_testroundtrippreservescase | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_casesensitivity.cpp | TestCaseSensitive.TestIndependentSections | tests::ts_casesensitivity_translated::test_translate_ts_casesensitivity_testcasesensitive_testindependentsections | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteSection | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletesection | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteKey | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletekey | none | 8 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteKeyRemoveEmpty | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletekeyremoveempty | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteKeyKeepEmpty | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletekeykeepempty | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteMissing | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletemissing | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteValueMultikey | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletevaluemultikey | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteValueNull | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletevaluenull | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteValueRemoveEmpty | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletevalueremoveempty | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteValueMissing | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletevaluemissing | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteAllKeys | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeleteallkeys | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeletePreservesOthers | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletepreservesothers | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteRoundtrip | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeleteroundtrip | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_deletion.cpp | TestDeletion.TestDeleteValueExactMatch | tests::ts_deletion_translated::test_translate_ts_deletion_testdeletion_testdeletevalueexactmatch | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestSpecialCharsSectionNames | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testspecialcharssectionnames | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestSpecialCharsKeyNames | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testspecialcharskeynames | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestEqualsInValue | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testequalsinvalue | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestSemicolonInValue | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testsemicoloninvalue | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestHashInValue | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testhashinvalue | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestBracketInValue | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testbracketinvalue | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestLongSectionName | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testlongsectionname | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestLongKeyName | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testlongkeyname | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestLongValue | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testlongvalue | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestLeadingWhitespaceSection | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testleadingwhitespacesection | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestWhitespaceKeyName | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testwhitespacekeyname | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestWhitespaceValue | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testwhitespacevalue | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestTabWhitespace | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testtabwhitespace | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestEmptyLines | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testemptylines | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestMixedNewlines | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testmixednewlines | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestMalformedSection | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testmalformedsection | none | 0 | generated | 断言计数为0，测试仅验证无panic |
| tests/ts_edgecases.cpp | TestEdgeCases.TestMultipleEquals | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testmultipleequals | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestEmptyVsNoEquals | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testemptyvsnoequals | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestUnicode | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testunicode | none | 0 | generated | 断言计数为0，测试仅验证无panic |
| tests/ts_edgecases.cpp | TestEdgeCases.TestManySections | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testmanysections | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestManyKeys | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testmanykeys | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestSetValueWithComment | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testsetvaluewithcomment | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestKeyWithoutSection | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testkeywithoutsection | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestDuplicateSections | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testduplicatesections | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_edgecases.cpp | TestEdgeCases.TestWhitespaceOnlyValue | tests::ts_edgecases_translated::test_translate_ts_edgecases_testedgecases_testwhitespaceonlyvalue | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionAKeyAValA | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionakeyavala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionAKeyAValU | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionakeyavalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionAKeyUValA | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionakeyuvala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionAKeyUValU | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionakeyuvalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionUKeyAValA | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionukeyavala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionUKeyAValU | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionukeyavalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionUKeyUValA | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionukeyuvala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericChar.TestSectionUKeyUValU | tests::ts_generic_translated::test_translate_ts_generic_testgenericchar_testsectionukeyuvalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionAKeyAValA | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionakeyavala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionAKeyAValU | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionakeyavalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionAKeyUValA | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionakeyuvala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionAKeyUValU | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionakeyuvalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionUKeyAValA | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionukeyavala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionUKeyAValU | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionukeyavalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionUKeyUValA | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionukeyuvala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_generic.cpp | TestGenericWide.TestSectionUKeyUValU | tests::ts_generic_wide_translated::test_translate_ts_generic_testgenericwide_testsectionukeyuvalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature，原为#ifdef _WIN32 |
| tests/ts_iostream.cpp | IostreamLoad.LoadsTextStream | tests::ts_iostream_translated::test_translate_ts_iostream_iostreamload_loadstextstream | none | 2 | generated | 使用load_data替代istream接口 |
| tests/ts_iostream.cpp | IostreamLoad.RejectsBinaryStreamWithNulByte | none | none | 2 | skipped | ffi-skip: C++ istream/custom streambuf API不可复现 |
| tests/ts_iostream.cpp | IostreamLoad.RejectsStreamLargerThanMaxFileSize | none | none | 2 | skipped | ffi-skip: C++ istream/custom streambuf API不可复现 |
| tests/ts_iostream.cpp | LoadFileRegression.LoadsFromFilePointer | tests::ts_iostream_translated::test_translate_ts_iostream_loadfileregression_loadsfromfilepointer | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestBasicMultiline | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testbasicmultiline | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestDifferentEndTags | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testdifferentendtags | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineEmpty | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilineempty | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineEmptyLines | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilineemptylines | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineSpecialChars | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilinespecialchars | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineEndTagInContent | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilineendtagincontent | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestSetValueMultiline | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testsetvaluemultiline | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineRoundtrip | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilineroundtrip | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultipleMultiline | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultiplemultiline | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineDisabled | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilinedisabled | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineWhitespace | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilinewhitespace | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineUnicode | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilineunicode | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestVeryLongMultiline | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testverylongmultiline | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineTagSpaces | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilinetagspaces | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineEmptySection | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilineemptysection | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineWindowsNewlines | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilinewindowsnewlines | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineBeforeSection | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilinebeforesection | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMalformedMultilineMissingEnd | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmalformedmultilinemissingend | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_multiline.cpp | TestMultiline.TestMultilineEmptyTag | tests::ts_multiline_translated::test_translate_ts_multiline_testmultiline_testmultilineemptytag | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionAKeyAValA | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionakeyavala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionAKeyAValU | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionakeyavalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionAKeyUValA | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionakeyuvala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionAKeyUValU | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionakeyuvalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionUKeyAValA | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionukeyavala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionUKeyAValU | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionukeyavalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionUKeyUValA | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionukeyuvala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_noconvert.cpp | TestNoConvert.TestSectionUKeyUValU | tests::ts_noconvert_translated::test_translate_ts_noconvert_testnoconvert_testsectionukeyuvalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestGetLongValuePositive | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testgetlongvaluepositive | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestGetLongValueHex | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testgetlongvaluehex | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestGetLongValueInvalid | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testgetlongvalueinvalid | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestGetLongValueMissing | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testgetlongvaluemissing | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestSetLongValue | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testsetlongvalue | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestSetLongValueHex | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testsetlongvaluehex | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestSetLongValueNegative | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testsetlongvaluenegative | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestGetDoubleValue | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testgetdoublevalue | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestGetDoubleValueInvalid | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testgetdoublevalueinvalid | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestSetDoubleValue | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testsetdoublevalue | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestSetDoubleValueFormats | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testsetdoublevalueformats | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestMultikeyNumeric | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testmultikeynumeric | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestSetLongValueForceReplace | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testsetlongvalueforcereplace | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestExtremeValues | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testextremevalues | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestNumericWhitespace | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testnumericwhitespace | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_numeric.cpp | TestNumeric.TestNumericRoundtrip | tests::ts_numeric_translated::test_translate_ts_numeric_testnumeric_testnumericroundtrip | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_quotes.cpp | TestQuotes.TestEmpty | tests::ts_quotes_translated::test_translate_ts_quotes_testquotes_testempty | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_quotes.cpp | TestQuotes.TestEmptyDisabled | tests::ts_quotes_translated::test_translate_ts_quotes_testquotes_testemptydisabled | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_quotes.cpp | TestQuotes.TestGeneral | tests::ts_quotes_translated::test_translate_ts_quotes_testquotes_testgeneral | none | 11 | generated | 翻译测试已生成并通过验证 |
| tests/ts_quotes.cpp | TestQuotes.TestGeneralDisabled | tests::ts_quotes_translated::test_translate_ts_quotes_testquotes_testgeneraldisabled | none | 11 | generated | 翻译测试已生成并通过验证 |
| tests/ts_regressions.cpp | SetValueRegression.SetLongValueFailsWhenConversionFails | none | none | 2 | skipped | ffi-skip: 自定义模板转换器未暴露 |
| tests/ts_regressions.cpp | SaveRegression.DoesNotCorruptMultilineValueWhenOutputFails | none | none | 3 | skipped | ffi-skip: 自定义模板转换器未暴露 |
| tests/ts_regressions.cpp | ResetRegression.RestoresLoadOrderCounter | tests::ts_regressions_translated::test_translate_ts_regressions_resetregression_restoresloadordercounter | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_regressions.cpp | DeleteRegression.DoesNotLeakCopiedComments | none | none | 1 | skipped | external-env: 需要glibc malloc环境 |
| tests/ts_regressions.cpp | LoadDataRegression.DoesNotLeakParseBufferOnAddEntryFailure | none | none | 3 | skipped | ffi-skip: 自定义模板转换器未暴露 |
| tests/ts_regressions.cpp | LoadDataRegression.DoesNotPartiallyMergeOnAddEntryFailure | none | none | 8 | skipped | ffi-skip: 自定义模板转换器未暴露 |
| tests/ts_regressions.cpp | SetValueRegression.DoesNotLeakReplacedValues | none | none | 1 | skipped | ffi-skip: 自定义模板转换器未暴露 |
| tests/ts_regressions.cpp | SetValueRegression.RejectsOversizedValue | none | none | 2 | skipped | ffi-skip: 自定义模板转换器未暴露 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestStandard | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_teststandard | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestMultiGood | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testmultigood | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestMultiBad | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testmultibad | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestSpacesTrue | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testspacestrue | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestSpacesFalse | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testspacesfalse | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestWithBOM | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testwithbom | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestWithoutBOM | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testwithoutbom | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestAllowKeyOnly1 | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testallowkeyonly1 | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_roundtrip.cpp | TestRoundTrip.TestAllowKeyOnly2 | tests::ts_roundtrip_translated::test_translate_ts_roundtrip_testroundtrip_testallowkeyonly2 | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetSectionSize | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetsectionsize | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetSectionSizeMultikey | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetsectionsizemultikey | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetSection | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetsection | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetSectionMissing | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetsectionmissing | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestSectionExists | tests::ts_sections_translated::test_translate_ts_sections_testsections_testsectionexists | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestKeyExists | tests::ts_sections_translated::test_translate_ts_sections_testsections_testkeyexists | none | 8 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestKeyExistsEmptySection | tests::ts_sections_translated::test_translate_ts_sections_testsections_testkeyexistsemptysection | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetAllSections | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetallsections | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetAllKeys | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetallkeys | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetAllKeysMissing | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetallkeysmissing | none | 3 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetAllKeysMultikey | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetallkeysmultikey | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestCreateEmptySection | tests::ts_sections_translated::test_translate_ts_sections_testsections_testcreateemptysection | none | 4 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestSectionWithKeyOnly | tests::ts_sections_translated::test_translate_ts_sections_testsections_testsectionwithkeyonly | none | 6 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestGetSectionMultikey | tests::ts_sections_translated::test_translate_ts_sections_testsections_testgetsectionmultikey | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestEmptyIni | tests::ts_sections_translated::test_translate_ts_sections_testsections_testemptyini | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_sections.cpp | TestSections.TestReset | tests::ts_sections_translated::test_translate_ts_sections_testsections_testreset | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestSimple | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testsimple | none | 2 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestLoadFile | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testloadfile | none | 0 | generated | 断言计数为0，测试仅验证无panic |
| tests/ts_snippets.cpp | TestSnippets.TestLoadString | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testloadstring | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestSectionsAndKeys | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testsectionsandkeys | none | 8 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestGettingValues | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testgettingvalues | none | 10 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestExists | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testexists | none | 13 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestModifyingData | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testmodifyingdata | none | 7 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestDeletingData | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testdeletingdata | none | 5 | generated | 翻译测试已生成并通过验证 |
| tests/ts_snippets.cpp | TestSnippets.TestSavingData | tests::ts_snippets_translated::test_translate_ts_snippets_testsnippets_testsavingdata | none | 0 | generated | 断言计数为0，测试仅验证无panic |
| tests/ts_utf8.cpp | TestUTF8.TestSectionAKeyAValA | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionakeyavala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_utf8.cpp | TestUTF8.TestSectionAKeyAValU | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionakeyavalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_utf8.cpp | TestUTF8.TestSectionAKeyUValA | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionakeyuvala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_utf8.cpp | TestUTF8.TestSectionAKeyUValU | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionakeyuvalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_utf8.cpp | TestUTF8.TestSectionUKeyAValA | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionukeyavala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_utf8.cpp | TestUTF8.TestSectionUKeyAValU | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionukeyavalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_utf8.cpp | TestUTF8.TestSectionUKeyUValA | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionukeyuvala | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts_utf8.cpp | TestUTF8.TestSectionUKeyUValU | tests::ts_utf8_translated::test_translate_ts_utf8_testutf8_testsectionukeyuvalu | none | 1 | generated | 翻译测试已生成并通过验证 |
| tests/ts-utf8-conversion.cpp | Utf8RejectTest.Decode_Rejects | none | none | 1 | skipped | ffi-skip: SI_UTF8低层工具未暴露 |
| tests/ts-utf8-conversion.cpp | Utf8RejectTest.ConvertFromStore_Rejects | none | none | 1 | skipped | ffi-skip: SI_UTF8低层工具未暴露 |
| tests/ts-utf8-conversion.cpp | Utf8RejectTest.LoadData_Rejects | none | none | 1 | skipped | ffi-skip: CSimpleIniW未暴露 |
| tests/ts-utf8-conversion.cpp | Utf8Conversion.EncodeAndDecodeMatchSystemLibraryForAllAssignedScalars | none | none | 12 | skipped | ffi-skip: SI_UTF8低层工具未暴露 |
| tests/ts-utf8-conversion.cpp | Utf8Conversion.BomScalar_EncodesAndDecodes | tests::ts_utf8_conversion_translated::test_translate_ts_utf8_conversion_utf8conversion_bomscalar_encodesanddecodes | none | 6 | generated | SI_UTF8 shim已添加，convert-generic feature |
| tests/ts-utf8-conversion.cpp | Utf8Conversion.OutOfRangeScalar_EncodesReplacement | tests::ts_utf8_conversion_translated::test_translate_ts_utf8_conversion_utf8conversion_outofrangescalar_encodesreplacement | none | 6 | generated | SI_UTF8 shim已添加，convert-generic feature |
| tests/ts-utf8-conversion.cpp | Utf8Conversion.SurrogateScalar_EncodesReplacement | tests::ts_utf8_conversion_translated::test_translate_ts_utf8_conversion_utf8conversion_surrogatescalar_encodesreplacement | none | 6 | generated | SI_UTF8 shim已添加，convert-generic feature |
| tests/ts-utf8-conversion.cpp | Utf8IniRoundtripTest.LoadSave_PreservesUnicodeValues | none | none | 15 | skipped | ffi-skip: CSimpleIniW未暴露 |
| tests/ts_wchar.cpp | TestWide.TestSectionAKeyAValA | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionakeyavala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |
| tests/ts_wchar.cpp | TestWide.TestSectionAKeyAValU | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionakeyavalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |
| tests/ts_wchar.cpp | TestWide.TestSectionAKeyUValA | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionakeyuvala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |
| tests/ts_wchar.cpp | TestWide.TestSectionAKeyUValU | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionakeyuvalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |
| tests/ts_wchar.cpp | TestWide.TestSectionUKeyAValA | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionukeyavala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |
| tests/ts_wchar.cpp | TestWide.TestSectionUKeyAValU | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionukeyavalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |
| tests/ts_wchar.cpp | TestWide.TestSectionUKeyUValA | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionukeyuvala | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |
| tests/ts_wchar.cpp | TestWide.TestSectionUKeyUValU | tests::ts_wchar_translated::test_translate_ts_wchar_testwide_testsectionukeyuvalu | none | 1 | generated | CSimpleIniW shim已添加，convert-generic feature |

## 统计信息

- generated: 188
- skipped: 14
- ffi_pending: 0
- discovered: 0
- pending: 0
- total: 202
- files_total: 18
- files_generated: 18
- files_discovered: 0
- files_pending: 0
- files_skipped: 0
