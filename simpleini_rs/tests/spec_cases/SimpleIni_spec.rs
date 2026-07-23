// tests/spec_cases/simpleini_spec.rs
// Spec-driven test for specs/SimpleIni.spec.md.
use simpleini_rs::{SimpleIni, SimpleIniError};
// Trace: SimpleIni.h:Reset, tests/ts-snippets.cpp:TestSnippets.TestSimple
// Spec: Reset 重置全部数据#重置后为空
// - **GIVEN** 实例已加载包含多个 section 和 key 的 INI 数据
// - **WHEN** 调用 `Reset()`
// - **THEN** `IsEmpty()` MUST 返回 true，且之前通过 `GetValue` 获得的指针 MUST 被视为无效
#[test]
fn test_simpleini_scenario() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s1]\nk1=v1\n[s2]\nk2=v2\n").unwrap();
    assert!(!ini.is_empty());
    ini.reset();
    assert!(ini.is_empty());
}
// Trace: SimpleIni.h:IsEmpty
// Spec: IsEmpty 判空查询#刚构造返回 true
// - **GIVEN** 刚构造的实例
// - **WHEN** 调用 `IsEmpty()`
// - **THEN** MUST 返回 true
#[test]
fn test_simpleini_true() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    assert!(ini.is_empty());
}
// Trace: SimpleIni.h:IsEmpty, tests/ts-snippets.cpp:TestSnippets.TestLoadFile
// Spec: IsEmpty 判空查询#加载后返回 false
// - **GIVEN** 实例已加载 INI 数据
// - **WHEN** 调用 `IsEmpty()`
// - **THEN** MUST 返回 false
#[test]
fn test_simpleini_false() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=value\n").unwrap();
    assert!(!ini.is_empty());
}
// Trace: SimpleIni.h:LoadFile, tests/ts-snippets.cpp:TestSnippets.TestLoadFile, tests/ts-snippets.cpp:TestSnippets.TestSimple
// Spec: LoadFile-char 从文件路径加载#正常加载
// - **GIVEN** 文件路径指向包含有效 INI 数据且可读的文件
// - **WHEN** 调用 `LoadFile("example.ini")`
// - **THEN** MUST 返回 `SI_OK`，且 `IsEmpty()` MUST 返回 false
#[test]
fn test_simpleini_scenario_2() {
    let dir = std::env::temp_dir();
    let p = dir.join("test_load_file_ok.ini");
    std::fs::write(&p, "[section]\nkey=value\n").unwrap();
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_file(p.to_str().unwrap()).unwrap();
    assert!(!ini.is_empty());
}
// Trace: SimpleIni.h:LoadFile
// Spec: LoadFile-char 从文件路径加载#文件不存在
// - **GIVEN** 文件路径指向不存在的文件
// - **WHEN** 调用 `LoadFile("nonexistent.ini")`
// - **THEN** MUST 返回 `SI_FILE`
#[test]
fn test_simpleini_scenario_3() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let err = ini.load_file("/nonexistent_path_test.ini").unwrap_err();
    assert_eq!(err.code, SimpleIniError::FAIL);
}
// Trace: SimpleIni.h:LoadData, tests/ts-snippets.cpp:TestSnippets.TestLoadString
// Spec: LoadData-string 从 std::string 加载#字符串加载
// - **GIVEN** 包含 `"[section]\nkey = value\n"` 的 std::string
// - **WHEN** 调用 `LoadData(example)`
// - **THEN** MUST 返回 `SI_OK`，且 `GetValue("section", "key")` 返回 "value"
#[test]
fn test_simpleini_scenario_4() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey = value\n").unwrap();
    let (val, _) = ini.get_value("section", "key").unwrap();
    assert_eq!(val, "value");
}
// Trace: SimpleIni.h:LoadData
// Spec: LoadData-buffer 从内存缓冲区加载#缓冲区加载
// - **GIVEN** 指向 INI 格式字符串的指针和对应长度
// - **WHEN** 调用 `LoadData(data, len)`
// - **THEN** MUST 返回 `SI_OK`
#[test]
fn test_simpleini_scenario_5() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[a]\nx=1\n").unwrap();
    assert!(ini.section_exists("a"));
}
// Trace: SimpleIni.h:SaveFile
// Spec: SaveFile-char 保存到文件#写入文件路径
// - **GIVEN** 已加载 INI 数据的实例
// - **WHEN** 调用 `SaveFile("output.ini")`
// - **THEN** MUST 返回 `SI_OK`，且磁盘文件内容与预期的 INI 格式一致
#[test]
fn test_simpleini_scenario_6() {
    let dir = std::env::temp_dir();
    let out = dir.join("test_save_file_ok.ini");
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    ini.save_file(out.to_str().unwrap(), false).unwrap();
    let content = std::fs::read_to_string(&out).unwrap();
    assert!(content.contains("[s]"));
    assert!(content.contains("k = v"));
}
// Trace: SimpleIni.h:Save, tests/ts-roundtrip.cpp:TestRoundTrip.TestStandard
// Spec: Save-string 保存到字符串#追加到字符串
// - **GIVEN** 已加载 INI 数据的实例
// - **WHEN** 调用 `Save(output)`
// - **THEN** MUST 返回 `SI_OK`，且 output 包含 INI 格式文本，内容与原始数据一致（保留顺序和注释）
#[test]
fn test_simpleini_scenario_7() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    let s = ini.save_string(false).unwrap();
    assert!(s.contains("[s]"));
    assert!(s.contains("k = v"));
}
// Trace: SimpleIni.h:GetAllSections, tests/ts-snippets.cpp:TestSnippets.TestSectionsAndKeys
// Spec: GetAllSections 获取所有 section#获取全部 section 名称
// - **GIVEN** 已加载包含 `[section1]`、`[section2]`、`[section3]` 的 INI 数据
// - **WHEN** 调用 `GetAllSections(sections)`
// - **THEN** sections MUST 包含 "section1"、"section2"、"section3"，且 `sections.size()` MUST 为 3
#[test]
fn test_simpleini_section() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section1]\na=1\n[section2]\nb=2\n[section3]\nc=3\n")
        .unwrap();
    let secs = ini.get_all_sections().unwrap();
    assert_eq!(secs.len(), 3);
    assert!(secs.iter().any(|s| s == "section1"));
    assert!(secs.iter().any(|s| s == "section2"));
    assert!(secs.iter().any(|s| s == "section3"));
}
// Trace: SimpleIni.h:GetAllKeys, tests/ts-snippets.cpp:TestSnippets.TestSectionsAndKeys
// Spec: GetAllKeys 获取 section 内所有键名#获取键名
// - **GIVEN** section1 包含 `key1 = v1` 和 `key2 = v2`
// - **WHEN** 调用 `GetAllKeys("section1", keys)`
// - **THEN** keys MUST 包含 "key1" 和 "key2"
#[test]
fn test_simpleini_scenario_8() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section1]\nkey1=v1\nkey2=v2\n").unwrap();
    let keys = ini.get_all_keys("section1").unwrap();
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&"key1".to_string()));
    assert!(keys.contains(&"key2".to_string()));
}
// Trace: SimpleIni.h:GetAllKeys
// Spec: GetAllKeys 获取 section 内所有键名#section 不存在
// - **GIVEN** 不存在的 section 名称
// - **WHEN** 调用 `GetAllKeys("missing", keys)`
// - **THEN** MUST 返回 false
#[test]
fn test_simpleini_section_2() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    assert!(!ini.section_exists("missing"));
    let keys = ini.get_all_keys("missing").unwrap();
    assert!(keys.is_empty());
}
// Trace: SimpleIni.h:GetSectionSize, tests/ts-sections.cpp:TestSections.TestGetSectionSize
// Spec: GetSectionSize 查询 section 大小#正常 section
// - **GIVEN** section 包含 3 个键
// - **WHEN** 调用 `GetSectionSize("section")`
// - **THEN** MUST 返回 3
#[test]
fn test_simpleini_section_3() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nk1=a\nk2=b\nk3=c\n").unwrap();
    assert_eq!(ini.get_section_size("section").unwrap(), 3);
}
// Trace: SimpleIni.h:GetSectionSize, tests/ts-sections.cpp:TestSections.TestGetSectionSize
// Spec: GetSectionSize 查询 section 大小#空 section
// - **GIVEN** 空的 section
// - **WHEN** 调用 `GetSectionSize("empty")`
// - **THEN** MUST 返回 0
#[test]
fn test_simpleini_section_4() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[empty]\n").unwrap();
    assert_eq!(ini.get_section_size("empty").unwrap(), 0);
}
// Trace: SimpleIni.h:GetSectionSize, tests/ts-sections.cpp:TestSections.TestGetSectionSize
// Spec: GetSectionSize 查询 section 大小#不存在的 section
// - **GIVEN** section 不存在
// - **WHEN** 调用 `GetSectionSize("missing")`
// - **THEN** MUST 返回 -1
#[test]
fn test_simpleini_section_5() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let result = ini.get_section_size("missing");
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().code,
        SimpleIniError::FAIL
    );
}
// Trace: SimpleIni.h:SectionExists, tests/ts-sections.cpp:TestSections.TestSectionExists
// Spec: SectionExists 检查 section 存在性#存在 section
// - **GIVEN** INI 数据包含该 section
// - **WHEN** 调用 `SectionExists("section1")`
// - **THEN** MUST 返回 true
#[test]
fn test_simpleini_section_6() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section1]\nk=v\n").unwrap();
    assert!(ini.section_exists("section1"));
}
// Trace: SimpleIni.h:SectionExists, tests/ts-sections.cpp:TestSections.TestSectionExists
// Spec: SectionExists 检查 section 存在性#不存在 section
// - **GIVEN** INI 数据不包含该 section
// - **WHEN** 调用 `SectionExists("missing")`
// - **THEN** MUST 返回 false
#[test]
fn test_simpleini_section_7() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    assert!(!ini.section_exists("missing"));
}
// Trace: SimpleIni.h:KeyExists, tests/ts-sections.cpp:TestSections.TestKeyExists
// Spec: KeyExists 检查 key 存在性#key 存在
// - **GIVEN** section 包含该 key
// - **WHEN** 调用 `KeyExists("section", "key")`
// - **THEN** MUST 返回 true
#[test]
fn test_simpleini_key() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=val\n").unwrap();
    assert!(ini.key_exists("section", "key"));
}
// Trace: SimpleIni.h:KeyExists, tests/ts-sections.cpp:TestSections.TestKeyExists
// Spec: KeyExists 检查 key 存在性#key 不存在
// - **GIVEN** section 不包含该 key
// - **WHEN** 调用 `KeyExists("section", "missing")`
// - **THEN** MUST 返回 false
#[test]
fn test_simpleini_key_2() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=val\n").unwrap();
    assert!(!ini.key_exists("section", "missing"));
}
// Trace: SimpleIni.h:GetValue, tests/ts-snippets.cpp:TestSnippets.TestSimple
// Spec: GetValue 获取字符串值#获取存在的值
// - **GIVEN** 加载 `[section]\nkey = value`
// - **WHEN** 调用 `GetValue("section", "key", "default")`
// - **THEN** MUST 返回 "value"
#[test]
fn test_simpleini_scenario_9() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey = value\n").unwrap();
    let (val, _) = ini.get_value("section", "key").unwrap();
    assert_eq!(val, "value");
}
// Trace: SimpleIni.h:GetValue
// Spec: GetValue 获取字符串值#获取不存在的 key
// - **GIVEN** key 不存在
// - **WHEN** 调用 `GetValue("section", "missing", "default")`
// - **THEN** MUST 返回 "default"
#[test]
fn test_simpleini_key_3() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=value\n").unwrap();
    assert!(ini.get_value("section", "missing").is_none());
}
// Trace: SimpleIni.h:GetLongValue, tests/ts-numeric.cpp:TestNumeric.TestGetLongValuePositive
// Spec: GetLongValue 获取数值#解析正数
// - **GIVEN** INI 数据包含 `positive = 42`
// - **WHEN** 调用 `GetLongValue("numbers", "positive", 0)`
// - **THEN** MUST 返回 42
#[test]
fn test_simpleini_scenario_10() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[numbers]\npositive = 42\n").unwrap();
    let (val, _) = ini.get_long("numbers", "positive", 0);
    assert_eq!(val, 42);
}
// Trace: SimpleIni.h:GetLongValue, tests/ts-numeric.cpp:TestNumeric.TestGetLongValuePositive
// Spec: GetLongValue 获取数值#解析负数
// - **GIVEN** INI 数据包含 `negative = -123`
// - **WHEN** 调用 `GetLongValue("numbers", "negative", 0)`
// - **THEN** MUST 返回 -123
#[test]
fn test_simpleini_scenario_11() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[numbers]\nnegative = -123\n").unwrap();
    let (val, _) = ini.get_long("numbers", "negative", 0);
    assert_eq!(val, -123);
}
// Trace: SimpleIni.h:GetLongValue, tests/ts-numeric.cpp:TestNumeric.TestGetLongValueHex
// Spec: GetLongValue 获取数值#解析十六进制
// - **GIVEN** INI 数据包含 `hex = 0xFF`
// - **WHEN** 调用 `GetLongValue("numbers", "hex", 0)`
// - **THEN** MUST 返回 255
#[test]
fn test_simpleini_scenario_12() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[numbers]\nhex = 0xFF\n").unwrap();
    let (val, _) = ini.get_long("numbers", "hex", 0);
    assert_eq!(val, 255);
}
// Trace: SimpleIni.h:GetLongValue, tests/ts-numeric.cpp:TestNumeric.TestGetLongValueInvalid
// Spec: GetLongValue 获取数值#无效文本返回默认值
// - **GIVEN** INI 数据包含 `text = hello`
// - **WHEN** 调用 `GetLongValue("numbers", "text", 999)`
// - **THEN** MUST 返回 999
#[test]
fn test_simpleini_scenario_13() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[numbers]\ntext = hello\n").unwrap();
    let (val, _) = ini.get_long("numbers", "text", 999);
    assert_eq!(val, 999);
}
// Trace: SimpleIni.h:GetBoolValue, tests/ts-boolean.cpp:TestBoolean.TestGetBoolValueTrue
// Spec: GetBoolValue 获取布尔值#识别 true 值
// - **GIVEN** INI 数据包含 `flag = true`
// - **WHEN** 调用 `GetBoolValue("bools", "flag", false)`
// - **THEN** MUST 返回 true
#[test]
fn test_simpleini_true_2() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[bools]\nflag = true\n").unwrap();
    let (val, _) = ini.get_bool("bools", "flag", false);
    assert!(val);
}
// Trace: SimpleIni.h:GetBoolValue, tests/ts-boolean.cpp:TestBoolean.TestGetBoolValueFalse
// Spec: GetBoolValue 获取布尔值#识别 false 值
// - **GIVEN** INI 数据包含 `flag = false`
// - **WHEN** 调用 `GetBoolValue("bools", "flag", true)`
// - **THEN** MUST 返回 false
#[test]
fn test_simpleini_false_2() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[bools]\nflag = false\n").unwrap();
    let (val, _) = ini.get_bool("bools", "flag", true);
    assert!(!val);
}
// Trace: SimpleIni.h:GetBoolValue, tests/ts-boolean.cpp:TestBoolean.TestGetBoolValueUnrecognized
// Spec: GetBoolValue 获取布尔值#无法识别的值
// - **GIVEN** INI 数据包含 `flag = maybe`
// - **WHEN** 调用 `GetBoolValue("bools", "flag", true)`
// - **THEN** MUST 返回 true（即默认值）
#[test]
fn test_simpleini_scenario_14() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[bools]\nflag = maybe\n").unwrap();
    let (val, _) = ini.get_bool("bools", "flag", true);
    assert!(val);
}
// Trace: SimpleIni.h:SetValue, tests/ts-snippets.cpp:TestSnippets.TestSimple
// Spec: SetValue 设置键值对#插入新值
// - **GIVEN** 空实例
// - **WHEN** 调用 `SetValue("section", "key", "value")`
// - **THEN** MUST 返回 `SI_INSERTED`，且 `GetValue("section", "key")` MUST 返回 "value"
#[test]
fn test_simpleini_scenario_15() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_value("section", Some("key"), Some("value"))
        .unwrap();
    let (val, _) = ini.get_value("section", "key").unwrap();
    assert_eq!(val, "value");
}
// Trace: SimpleIni.h:SetValue, tests/ts-snippets.cpp:TestSnippets.TestSimple
// Spec: SetValue 设置键值对#更新现有值
// - **GIVEN** 已有 `[section]\nkey = old`
// - **WHEN** 调用 `SetValue("section", "key", "new")`
// - **THEN** MUST 返回 `SI_UPDATED`，且 `GetValue("section", "key")` MUST 返回 "new"
#[test]
fn test_simpleini_scenario_16() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey = old\n").unwrap();
    ini.set_value("section", Some("key"), Some("new")).unwrap();
    let (val, _) = ini.get_value("section", "key").unwrap();
    assert_eq!(val, "new");
}
// Trace: SimpleIni.h:SetLongValue, tests/ts-numeric.cpp:TestNumeric.TestSetLongValue
// Spec: SetLongValue 设置数值#插入数值
// - **GIVEN** 空实例
// - **WHEN** 调用 `SetLongValue("numbers", "val", 12345)`
// - **THEN** MUST 返回 `SI_INSERTED`，且 `GetLongValue("numbers", "val", 0)` MUST 返回 12345
#[test]
fn test_simpleini_scenario_17() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_long("numbers", "val", 12345).unwrap();
    let (val, _) = ini.get_long("numbers", "val", 0);
    assert_eq!(val, 12345);
}
// Trace: SimpleIni.h:SetLongValue, tests/ts-numeric.cpp:TestNumeric.TestSetLongValue
// Spec: SetLongValue 设置数值#更新数值
// - **GIVEN** 已有 `[numbers]\nval=12345`
// - **WHEN** 调用 `SetLongValue("numbers", "val", 67890)`
// - **THEN** MUST 返回 `SI_UPDATED`
#[test]
fn test_simpleini_scenario_18() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[numbers]\nval=12345\n").unwrap();
    ini.set_long("numbers", "val", 67890).unwrap();
    let (val, _) = ini.get_long("numbers", "val", 0);
    assert_eq!(val, 67890);
}
// Trace: SimpleIni.h:SetBoolValue, tests/ts-boolean.cpp:TestBoolean.TestSetBoolValue
// Spec: SetBoolValue 设置布尔值#插入 true
// - **GIVEN** 空实例
// - **WHEN** 调用 `SetBoolValue("bools", "flag", true)`
// - **THEN** MUST 返回 `SI_INSERTED`，且 `GetBoolValue("bools", "flag", false)` MUST 返回 true
#[test]
fn test_simpleini_true_3() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_bool("bools", "flag", true).unwrap();
    let (val, _) = ini.get_bool("bools", "flag", false);
    assert!(val);
}
// Trace: SimpleIni.h:Delete, tests/ts-deletion.cpp:TestDeletion.TestDeleteSection
// Spec: Delete 删除 section 或 key#删除整个 section
// - **GIVEN** 包含 section1 的 INI 数据
// - **WHEN** 调用 `Delete("section1", nullptr)`
// - **THEN** `SectionExists("section1")` MUST 返回 false
#[test]
fn test_simpleini_section_8() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section1]\nk1=v1\nk2=v2\n").unwrap();
    assert!(ini.delete("section1", None, false));
    assert!(!ini.section_exists("section1"));
}
// Trace: SimpleIni.h:Delete, tests/ts-deletion.cpp:TestDeletion.TestDeleteKey
// Spec: Delete 删除 section 或 key#删除单个 key
// - **GIVEN** section 包含 key1、key2、key3
// - **WHEN** 调用 `Delete("section", "key2")`
// - **THEN** `KeyExists("section", "key2")` MUST 返回 false，但 key1 和 key3 MUST 仍然存在
#[test]
fn test_simpleini_key_4() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey1=v1\nkey2=v2\nkey3=v3\n")
        .unwrap();
    assert!(ini.delete("section", Some("key2"), false));
    assert!(!ini.key_exists("section", "key2"));
    assert!(ini.key_exists("section", "key1"));
    assert!(ini.key_exists("section", "key3"));
}
// Trace: SimpleIni.h:Delete, tests/ts-deletion.cpp:TestDeletion.TestDeleteKeyRemoveEmpty
// Spec: Delete 删除 section 或 key#删除并移除空 section
// - **GIVEN** section 只含一个 key
// - **WHEN** 调用 `Delete("section", "key", true)`
// - **THEN** `SectionExists("section")` MUST 返回 false
#[test]
fn test_simpleini_section_9() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=only\n").unwrap();
    assert!(ini.delete("section", Some("key"), true));
    assert!(!ini.section_exists("section"));
}
// Trace: SimpleIni.h:Delete, tests/ts-deletion.cpp:TestDeletion.TestDeleteKeyKeepEmpty
// Spec: Delete 删除 section 或 key#删除后保留空 section
// - **GIVEN** section 只含一个 key
// - **WHEN** 调用 `Delete("section", "key", false)`
// - **THEN** `SectionExists("section")` MUST 返回 true 且 `GetSectionSize("section")` MUST 返回 0
#[test]
fn test_simpleini_section_10() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=only\n").unwrap();
    assert!(ini.delete("section", Some("key"), false));
    assert!(ini.section_exists("section"));
    assert_eq!(ini.get_section_size("section").unwrap(), 0);
}
// Trace: SimpleIni.h:CSimpleIniA
// Spec: CSimpleIniA 预定义类型#使用预定义类型
// - **GIVEN** 标准使用场景
// - **WHEN** 声明 `CSimpleIniA ini`
// - **THEN** ini MUST 使用 char 字符类型、ASCII 大小写不敏感比较、无编码转换
#[test]
fn test_simpleini_scenario_19() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_value("Section", Some("Key"), Some("value"))
        .unwrap();
    let (v1, _) = ini.get_value("section", "key").unwrap();
    assert_eq!(v1, "value");
    let (v2, _) = ini.get_value("SECTION", "KEY").unwrap();
    assert_eq!(v2, "value");
}
// Trace: SimpleIni.h:~CSimpleIniTempl
// Spec: ~CSimpleIniTempl 析构释放资源#析构自动清理
// - **GIVEN** 已加载数据的 `CSimpleIniTempl` 实例
// - **WHEN** 实例超出作用域被销毁
// - **THEN** 所有内部动态分配的内存 MUST 被释放
#[test]
fn test_simpleini_scenario_20() {
    {
        let mut ini = SimpleIni::new(false, false, false).unwrap();
        ini.load_data("[s]\nk=v\n").unwrap();
        let (val, _) = ini.get_value("s", "k").unwrap();
        assert_eq!(val, "v");
    }
}
// Trace: SimpleIni.h:CSimpleIniTempl_ctor, tests/ts-snippets.cpp:TestSnippets.TestSimple
// Spec: CSimpleIniTempl_ctor 构造函数初始化#默认构造空实例
// - **GIVEN** 不传入任何参数
// - **WHEN** 构造 `CSimpleIniTempl` 实例
// - **THEN** `IsEmpty()` MUST 返回 true，`IsUnicode()` MUST 返回 false，`IsMultiKey()` MUST 返回 false，`IsMultiLine()` MUST 返回 false
#[test]
fn test_simpleini_scenario_21() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    assert!(ini.is_empty());
    assert!(!ini.is_unicode());
    assert!(!ini.is_multi_key());
    assert!(!ini.is_multi_line());
}
// Trace: SimpleIni.h:CSimpleIniTempl, tests/ts-snippets.cpp:TestSnippets.TestSimple
// Spec: CSimpleIniTempl 构造函数初始化系统#默认构造产生空实例
// - **GIVEN** 不传入任何参数
// - **WHEN** 构造 `CSimpleIniTempl` 实例
// - **THEN** `IsEmpty()` MUST 返回 true，`IsUnicode()` MUST 返回 false，且无任何 section 或 key 数据
#[test]
fn test_simpleini_scenario_22() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    assert!(ini.is_empty());
    assert!(!ini.is_unicode());
    assert_eq!(ini.get_all_sections().unwrap().len(), 0);
}
// Trace: SimpleIni.h:SetUnicode, SimpleIni.h:IsUnicode
// Spec: SetUnicode 设置 UTF-8 格式#设置 UTF-8
// - **GIVEN** 刚构造的实例
// - **WHEN** 调用 `SetUnicode(true)`
// - **THEN** `IsUnicode()` MUST 返回 true
#[test]
fn test_simpleini_utf_8() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    assert!(ini.is_unicode());
}
// Trace: SimpleIni.h:SetMultiKey, SimpleIni.h:IsMultiKey, tests/ts-roundtrip.cpp:TestRoundTrip.TestMultiGood
// Spec: SetMultiKey 多键配置#启用多键保留全部值
// - **GIVEN** `SetMultiKey(true)` 且加载 `[section]\nkey=v1\nkey=v2`
// - **WHEN** 调用 `GetAllValues("section", "key", values)`
// - **THEN** values MUST 同时包含 "v1" 和 "v2"
#[test]
fn test_simpleini_scenario_23() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[section]\nkey=v1\nkey=v2\n").unwrap();
    let vals = ini.get_all_values("section", "key").unwrap();
    assert!(vals.contains(&"v1".to_string()));
    assert!(vals.contains(&"v2".to_string()));
}
// Trace: SimpleIni.h:SetMultiKey, SimpleIni.h:IsMultiKey, tests/ts-roundtrip.cpp:TestRoundTrip.TestMultiBad
// Spec: SetMultiKey 多键配置#禁用多键只保留最后值
// - **GIVEN** `SetMultiKey(false)` 且加载 `[section]\nkey=v1\nkey=v2`
// - **WHEN** 调用 `GetValue("section", "key")`
// - **THEN** MUST 返回 "v2"
#[test]
fn test_simpleini_scenario_24() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=v1\nkey=v2\n").unwrap();
    assert_eq!(ini.get_value("section", "key").unwrap().0, "v2");
}
// Trace: SimpleIni.h:SetMultiLine, SimpleIni.h:IsMultiLine, tests/ts-multiline.cpp:TestMultiline.TestBasicMultiline
// Spec: SetMultiLine 多行值配置#基本多行值
// - **GIVEN** `SetMultiLine(true)` 且加载 `[section]\nkey = <<<END\nLine1\nLine2\nEND`
// - **WHEN** 调用 `GetValue("section", "key")`
// - **THEN** MUST 返回 `"Line1\nLine2"`，开头和结尾的边界换行符被移除
#[test]
fn test_simpleini_scenario_25() {
    let mut ini = SimpleIni::new(false, false, true).unwrap();
    ini.load_data("[section]\nkey = <<<END\nLine1\nLine2\nEND\n")
        .unwrap();
    let (val, _) = ini.get_value("section", "key").unwrap();
    assert_eq!(val, "Line1\nLine2");
}
// Trace: SimpleIni.h:SetSpaces, SimpleIni.h:UsingSpaces, tests/ts-roundtrip.cpp:TestRoundTrip.TestSpacesTrue
// Spec: SetSpaces 输出空格配置#启用等号空格
// - **GIVEN** `SetSpaces(true)` 且已加载包含 `key = value` 的数据
// - **WHEN** 保存并通过 `Save(string)` 获取输出
// - **THEN** 输出中 MUST 保留 `key = value` 格式（等号两侧各有一个空格）
#[test]
fn test_simpleini_scenario_26() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_spaces(true).unwrap();
    ini.load_data("[section]\nkey=value\n").unwrap();
    let out = ini.save_string(false).unwrap();
    assert!(out.contains("key = value"));
}
// Trace: SimpleIni.h:SetQuotes, SimpleIni.h:UsingQuotes, tests/ts-quotes.cpp:TestQuotes.TestGeneral
// Spec: SetQuotes 引号解析配置#引号解析去除包围引号
// - **GIVEN** `SetQuotes(true)` 且加载 `[section]\nkey = "foo"`
// - **WHEN** 调用 `GetValue("section", "key")`
// - **THEN** MUST 返回 `"foo"`（不含外围引号）
#[test]
fn test_simpleini_scenario_27() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_quotes(true).unwrap();
    ini.load_data("[section]\nkey = \"foo\"\n").unwrap();
    let (val, _) = ini.get_value("section", "key").unwrap();
    assert_eq!(val, "foo");
}
// Trace: SimpleIni.h:SetQuotes, SimpleIni.h:UsingQuotes, tests/ts-quotes.cpp:TestQuotes.TestEmptyDisabled
// Spec: SetQuotes 引号解析配置#禁用引号保留原值
// - **GIVEN** `SetQuotes(false)` 且加载 `[section]\nkey = "foo"`
// - **WHEN** 调用 `GetValue("section", "key")`
// - **THEN** MUST 返回 `"\"foo\""`（保留外围引号）
#[test]
fn test_simpleini_scenario_28() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_quotes(false).unwrap();
    ini.load_data("[section]\nkey = \"foo\"\n").unwrap();
    let (val, _) = ini.get_value("section", "key").unwrap();
    assert!(val.starts_with('\"'));
}
// Trace: SimpleIni.h:SetAllowKeyOnly, SimpleIni.h:GetAllowKeyOnly
// Spec: SetAllowKeyOnly 键-only 配置#允许无值键
// - **GIVEN** `SetAllowKeyOnly(true)` 且加载 `[section]\nbarekey`
// - **WHEN** 调用 `KeyExists("section", "barekey")`
// - **THEN** MUST 返回 true
#[test]
fn test_simpleini_scenario_29() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_allow_key_only(true).unwrap();
    ini.load_data("[section]\nbarekey\n").unwrap();
    assert!(ini.key_exists("section", "barekey"));
}
// Trace: SimpleIni.h:GetDoubleValue
// Spec: GetDoubleValue 获取浮点值#解析浮点数
// - **GIVEN** INI 数据包含 `pi = 3.14159`
// - **WHEN** 调用 `GetDoubleValue("section", "pi", 0.0)`
// - **THEN** MUST 返回 3.14159
#[test]
fn test_simpleini_scenario_30() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("pi = 3.14159\n").unwrap();
    let (val, _) = ini.get_double("", "pi", 0.0);
    assert!((val - 3.14159).abs() < 0.00001);
}
// Trace: SimpleIni.h:SetDoubleValue
// Spec: SetDoubleValue 设置浮点值#插入浮点值
// - **GIVEN** 空实例
// - **WHEN** 调用 `SetDoubleValue("section", "pi", 3.14)`
// - **THEN** MUST 返回 `SI_INSERTED`，且 `GetDoubleValue("section", "pi", 0.0)` MUST 返回 3.14
#[test]
fn test_simpleini_scenario_31() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let result = ini.set_double("section", "pi", 3.14);
    assert!(result.is_ok());
    let (val, _) = ini.get_double("section", "pi", 0.0);
    assert!((val - 3.14).abs() < 0.00001);
}
// Trace: SimpleIni.h:GetAllValues
// Spec: GetAllValues 获取键对应的所有值#多值返回
// - **GIVEN** 多键模式启用的数据 `[section]\nkey=v1\nkey=v2`
// - **WHEN** 调用 `GetAllValues("section", "key", values)`
// - **THEN** values MUST 同时包含 "v1" 和 "v2"
#[test]
fn test_simpleini_scenario_32() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[section]\nkey=v1\nkey=v2\n").unwrap();
    let vals = ini.get_all_values("section", "key").unwrap();
    assert_eq!(vals.len(), 2);
    assert!(vals.contains(&"v1".to_string()));
    assert!(vals.contains(&"v2".to_string()));
}
// Trace: SimpleIni.h:GetSection, tests/ts-sections.cpp:TestSections.TestGetSection
// Spec: GetSection 获取 section 映射#获取映射
// - **GIVEN** section 包含 3 个键值对
// - **WHEN** 调用 `GetSection("section1")`
// - **THEN** MUST 返回非空指针，且映射大小等于键值对数量
#[test]
fn test_simpleini_scenario_33() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section1]\nk1=v1\nk2=v2\nk3=v3\n").unwrap();
    let entries = ini.get_section("section1").unwrap();
    assert_eq!(entries.len(), 3);
}
// Trace: SimpleIni.h:GetSection, tests/ts-sections.cpp:TestSections.TestGetSectionMissing
// Spec: GetSection 获取 section 映射#不存在的 section
// - **GIVEN** 不存在的 section 名称
// - **WHEN** 调用 `GetSection("missing")`
// - **THEN** MUST 返回 NULL
#[test]
fn test_simpleini_section_11() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let entries = ini.get_section("missing").unwrap();
    assert!(entries.is_empty());
}
// Trace: SimpleIni.h:DeleteValue, tests/ts-deletion.cpp:TestDeletion.TestDeleteValueMultikey
// Spec: DeleteValue 按值删除条目#删除指定值
// - **GIVEN** 多键模式启用的数据 `[section]\nkey=v1\nkey=v2\nkey=v3`
// - **WHEN** 调用 `DeleteValue("section", "key", "v2")`
// - **THEN** MUST 返回 true，且 `GetAllValues` 返回值中不包含 "v2"
#[test]
fn test_simpleini_scenario_34() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[section]\nkey=v1\nkey=v2\nkey=v3\n")
        .unwrap();
    assert!(ini.delete_value("section", "key", "v2", false));
    let vals = ini.get_all_values("section", "key").unwrap();
    assert!(!vals.contains(&"v2".to_string()));
}
// Trace: SimpleIni.h:GetConverter
// Spec: GetConverter 获取转换器#获取并使用转换器
// - **GIVEN** 已配置存储格式的实例
// - **WHEN** 调用 `GetConverter()`
// - **THEN** MUST 返回可用的 `Converter` 实例，其 `ConvertToStore()` 和 `Data()` 方法可正常工作
#[test]
fn test_simpleini_scenario_35() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let result = ini.convert_to_store("hello");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "hello");
}
// Trace: SimpleIni.h:SI_UTF8_SIGNATURE
// Spec: SI_UTF8_SIGNATURE UTF-8 BOM 常量#获取常量值
// - **GIVEN** 包含 SimpleIni.h
// - **WHEN** 引用 `SI_UTF8_SIGNATURE`
// - **THEN** MUST 展开为 `"\xEF\xBB\xBF"`
#[test]
fn test_simpleini_scenario_36() {
    let sig = simpleini_rs::utf8_signature();
    assert_eq!(sig.as_bytes(), &[0xEF, 0xBB, 0xBF]);
}
// Trace: SimpleIni.h:CSimpleIniCaseA, tests/ts-casesensitivity.cpp:TestCaseSensitive.TestSectionCaseSensitive
// Spec: CSimpleIniCaseA 预定义类型（大小写敏感）#大小写敏感实例
// - **GIVEN** 需要大小写敏感的场景
// - **WHEN** 声明 `CSimpleIniCaseA ini`
// - **THEN** 查询 "Section" 和 "section" MUST 视为不同的 section
#[test]
fn test_simpleini_scenario_37() {
    use simpleini_rs::SimpleIniCase;
    let mut ini = SimpleIniCase::new(false, false, false).unwrap();
    ini.load_data("[Section]\nk=v\n[section]\nk=v\n").unwrap();
    assert!(ini.section_exists("Section"));
    assert!(ini.section_exists("section"));
}
// Trace: SimpleIni.h:LoadFile
// Spec: LoadFile-FILE 从文件指针加载#文件指针加载
// - **GIVEN** 以二进制读取模式打开的有效 `FILE*` 指针
// - **WHEN** 调用 `LoadFile(fp)`
// - **THEN** MUST 返回 `SI_OK`，且数据可正常查询
#[test]
fn test_simpleini_scenario_38() {
    let dir = std::env::temp_dir();
    let p = dir.join("test_load_fp.ini");
    std::fs::write(&p, "[section]\nkey=value\n").unwrap();
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_file_fp(p.to_str().unwrap()).unwrap();
    assert_eq!(ini.get_value("section", "key").unwrap().0, "value");
}
// Trace: SimpleIni.h:SaveFile
// Spec: SaveFile-FILE 保存到文件指针#写入文件指针
// - **GIVEN** 以二进制写入模式打开的有效 `FILE*` 指针
// - **WHEN** 调用 `SaveFile(fp)`
// - **THEN** MUST 返回 `SI_OK`
#[test]
fn test_simpleini_scenario_39() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=value\n").unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_save_fp.ini");
    ini.save_file_fp(p.to_str().unwrap(), false).unwrap();
    let content = std::fs::read_to_string(&p).unwrap();
    assert!(content.contains("[section]"));
}
// Trace: SimpleIni.h:LoadData, SimpleIni.h:SI_SUPPORT_IOSTREAMS
// Spec: LoadData-istream 从输入流加载#从 istream 加载
// - **GIVEN** 包含有效 INI 数据的 `std::istream`
// - **WHEN** 调用 `LoadData(istream)`
// - **THEN** MUST 返回 `SI_OK`
#[test]
#[cfg(feature = "iostream")]
fn test_simpleini_istream() {
    let dir = std::env::temp_dir();
    let p = dir.join("test_load_istream.ini");
    std::fs::write(&p, "[section]\nkey=value\n").unwrap();
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data_istream_file(p.to_str().unwrap()).unwrap();
    assert_eq!(ini.get_value("section", "key").unwrap().0, "value");
}
// Trace: SimpleIni.h:Save
// Spec: Save-ostream 保存到输出流#ostream 输出
// - **GIVEN** 已加载数据的实例
// - **WHEN** 调用 `Save(ostream)`
// - **THEN** MUST 返回 `SI_OK`
#[test]
#[cfg(feature = "iostream")]
fn test_simpleini_ostream() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=value\n").unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_save_ostream.ini");
    ini.save_ostream_file(p.to_str().unwrap(), false).unwrap();
    let content = std::fs::read_to_string(&p).unwrap();
    assert!(content.contains("[section]"));
}
// Trace: SimpleIni.h:Save
// Spec: Save-OutputWriter 通过 OutputWriter 输出#OutputWriter 输出
// - **GIVEN** 已加载数据的实例和 `OutputWriter` 子类实例
// - **WHEN** 调用 `Save(writer)`
// - **THEN** MUST 返回 `SI_OK`，且 writer 接收到 INI 格式文本
#[test]
fn test_simpleini_outputwriter() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[section]\nkey=value\n").unwrap();
    let out = ini.save_output_writer(false).unwrap();
    assert!(out.contains("[section]"));
    assert!(out.contains("key"));
    assert!(out.contains("value"));
}
// Trace: SimpleIni.h:OutputWriter
// Spec: OutputWriter 输出抽象#自定义输出
// - **GIVEN** `OutputWriter` 的子类实例
// - **WHEN** 调用 `Save(writer)`
// - **THEN** `writer.Write()` MUST 被调用至少一次，传入 INI 格式文本片段
#[test]
fn test_simpleini_scenario_40() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    let out = ini.save_output_writer(false).unwrap();
    assert!(!out.is_empty());
}
// Trace: SimpleIni.h:Converter
// Spec: Converter 字符编码转换#编码转换
// - **GIVEN** 存储格式为 UTF-8 的实例
// - **WHEN** 调用 `converter.ConvertToStore(text)`
// - **THEN** MUST 返回 true，且 `converter.Data()` MUST 返回有效的 UTF-8 编码数据
#[test]
fn test_simpleini_scenario_41() {
    let ini = SimpleIni::new(true, false, false).unwrap();
    let result = ini.convert_to_store("test").unwrap();
    assert_eq!(result, "test");
}
// Trace: SimpleIni.h:SetLongValue, tests/ts-numeric.cpp:TestNumeric.TestSetLongValueHex
// Spec: SetLongValue 设置数值#十六进制保存
// - **GIVEN** 空实例
// - **WHEN** 调用 `SetLongValue("numbers", "h", 255, nullptr, true)` 并 `Save(output)`
// - **THEN** output SHOULD 包含 "0xff"
#[test]
fn test_simpleini_scenario_42() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_long_ex("numbers", "h", 255, true, false).unwrap();
    let (val, _) = ini.get_long("numbers", "h", 0);
    assert_eq!(val, 255);
    let out = ini.save_string(false).unwrap();
    assert!(out.to_lowercase().contains("0xff"));
}
