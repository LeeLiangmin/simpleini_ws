# TEST_MANIFEST.md

## Files

| Spec File | Status | Reason |
| --- | --- | --- |
| specs/SimpleIni.spec.md | generated | 66 Scenario generated, 8 skipped（模板类型/宽字符/析构不可观察） |

## Details

| Spec File | Scenario | Test | FFI Request | Status | Reason |
| --- | --- | --- | --- | --- | --- |
| specs/SimpleIni.spec.md | CSimpleIniTempl 构造函数初始化系统#默认构造产生空实例 | simpleini_spec::test_simpleini_scenario_22 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | ~CSimpleIniTempl 析构释放资源#析构自动清理 | simpleini_spec::test_simpleini_scenario_20 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | CSimpleIniTempl_ctor 构造函数初始化#默认构造空实例 | simpleini_spec::test_simpleini_scenario_21 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Reset 重置全部数据#重置后为空 | simpleini_spec::test_simpleini_scenario | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | IsEmpty 判空查询#刚构造返回 true | simpleini_spec::test_simpleini_true | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | IsEmpty 判空查询#加载后返回 false | simpleini_spec::test_simpleini_false | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetUnicode 设置 UTF-8 格式#设置 UTF-8 | simpleini_spec::test_simpleini_utf_8 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetMultiKey 多键配置#启用多键保留全部值 | simpleini_spec::test_simpleini_scenario_23 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetMultiKey 多键配置#禁用多键只保留最后值 | simpleini_spec::test_simpleini_scenario_24 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetMultiLine 多行值配置#基本多行值 | simpleini_spec::test_simpleini_scenario_25 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetSpaces 输出空格配置#启用等号空格 | simpleini_spec::test_simpleini_scenario_26 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetQuotes 引号解析配置#引号解析去除包围引号 | simpleini_spec::test_simpleini_scenario_27 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetQuotes 引号解析配置#禁用引号保留原值 | simpleini_spec::test_simpleini_scenario_28 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetAllowKeyOnly 键-only 配置#允许无值键 | simpleini_spec::test_simpleini_scenario_29 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | LoadFile-char 从文件路径加载#正常加载 | simpleini_spec::test_simpleini_scenario_2 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | LoadFile-char 从文件路径加载#文件不存在 | simpleini_spec::test_simpleini_scenario_3 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | LoadFile-wide 从宽字符路径加载#宽字符路径正常加载 | none | none | skipped | ffi-skip: SI_HAS_WIDE_FILE 在 Linux 默认未定义，宽字符 LoadFile 不可用 |
| specs/SimpleIni.spec.md | LoadFile-FILE 从文件指针加载#文件指针加载 | simpleini_spec::test_simpleini_scenario_38 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | LoadData-string 从 std::string 加载#字符串加载 | simpleini_spec::test_simpleini_scenario_4 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | LoadData-buffer 从内存缓冲区加载#缓冲区加载 | simpleini_spec::test_simpleini_scenario_5 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | LoadData-istream 从输入流加载#从 istream 加载 | simpleini_spec::test_simpleini_istream | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SaveFile-char 保存到文件#写入文件路径 | simpleini_spec::test_simpleini_scenario_6 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SaveFile-wide 保存到宽字符路径#宽字符路径写入 | none | none | skipped | ffi-skip: SI_HAS_WIDE_FILE 在 Linux 默认未定义，宽字符 SaveFile 不可用 |
| specs/SimpleIni.spec.md | SaveFile-FILE 保存到文件指针#写入文件指针 | simpleini_spec::test_simpleini_scenario_39 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Save-OutputWriter 通过 OutputWriter 输出#OutputWriter 输出 | simpleini_spec::test_simpleini_outputwriter | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Save-ostream 保存到输出流#ostream 输出 | simpleini_spec::test_simpleini_ostream | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Save-string 保存到字符串#追加到字符串 | simpleini_spec::test_simpleini_scenario_7 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetAllSections 获取所有 section#获取全部 section 名称 | simpleini_spec::test_simpleini_section | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetAllKeys 获取 section 内所有键名#获取键名 | simpleini_spec::test_simpleini_scenario_8 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetAllKeys 获取 section 内所有键名#section 不存在 | simpleini_spec::test_simpleini_section_2 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetAllValues 获取键对应的所有值#多值返回 | simpleini_spec::test_simpleini_scenario_32 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetSectionSize 查询 section 大小#正常 section | simpleini_spec::test_simpleini_section_3 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetSectionSize 查询 section 大小#空 section | simpleini_spec::test_simpleini_section_4 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetSectionSize 查询 section 大小#不存在的 section | simpleini_spec::test_simpleini_section_5 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetSection 获取 section 映射#获取映射 | simpleini_spec::test_simpleini_scenario_33 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetSection 获取 section 映射#不存在的 section | simpleini_spec::test_simpleini_section_11 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SectionExists 检查 section 存在性#存在 section | simpleini_spec::test_simpleini_section_6 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SectionExists 检查 section 存在性#不存在 section | simpleini_spec::test_simpleini_section_7 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | KeyExists 检查 key 存在性#key 存在 | simpleini_spec::test_simpleini_key | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | KeyExists 检查 key 存在性#key 不存在 | simpleini_spec::test_simpleini_key_2 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetValue 获取字符串值#获取存在的值 | simpleini_spec::test_simpleini_scenario_9 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetValue 获取字符串值#获取不存在的 key | simpleini_spec::test_simpleini_key_3 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetLongValue 获取数值#解析正数 | simpleini_spec::test_simpleini_scenario_10 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetLongValue 获取数值#解析负数 | simpleini_spec::test_simpleini_scenario_11 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetLongValue 获取数值#解析十六进制 | simpleini_spec::test_simpleini_scenario_12 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetLongValue 获取数值#无效文本返回默认值 | simpleini_spec::test_simpleini_scenario_13 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetDoubleValue 获取浮点值#解析浮点数 | simpleini_spec::test_simpleini_scenario_30 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetBoolValue 获取布尔值#识别 true 值 | simpleini_spec::test_simpleini_true_2 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetBoolValue 获取布尔值#识别 false 值 | simpleini_spec::test_simpleini_false_2 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetBoolValue 获取布尔值#无法识别的值 | simpleini_spec::test_simpleini_scenario_14 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetValue 设置键值对#插入新值 | simpleini_spec::test_simpleini_scenario_15 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetValue 设置键值对#更新现有值 | simpleini_spec::test_simpleini_scenario_16 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetLongValue 设置数值#插入数值 | simpleini_spec::test_simpleini_scenario_17 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetLongValue 设置数值#更新数值 | simpleini_spec::test_simpleini_scenario_18 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetLongValue 设置数值#十六进制保存 | simpleini_spec::test_simpleini_scenario_42 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetDoubleValue 设置浮点值#插入浮点值 | simpleini_spec::test_simpleini_scenario_31 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SetBoolValue 设置布尔值#插入 true | simpleini_spec::test_simpleini_true_3 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Delete 删除 section 或 key#删除整个 section | simpleini_spec::test_simpleini_section_8 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Delete 删除 section 或 key#删除单个 key | simpleini_spec::test_simpleini_key_4 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Delete 删除 section 或 key#删除并移除空 section | simpleini_spec::test_simpleini_section_9 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Delete 删除 section 或 key#删除后保留空 section | simpleini_spec::test_simpleini_section_10 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | DeleteValue 按值删除条目#删除指定值 | simpleini_spec::test_simpleini_scenario_34 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | GetConverter 获取转换器#获取并使用转换器 | simpleini_spec::test_simpleini_scenario_35 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Entry 数据结构#Entry 指针生命周期 | none | none | skipped | ffi-skip: Entry/SI_GenericCase/SI_GenericNoCase/SI_ConvertA 是纯编译时模板类型，无法通过 C ABI 暴露为独立接口 |
| specs/SimpleIni.spec.md | OutputWriter 输出抽象#自定义输出 | simpleini_spec::test_simpleini_scenario_40 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | Converter 字符编码转换#编码转换 | simpleini_spec::test_simpleini_scenario_41 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | SI_GenericCase 大小写敏感比较#大小写敏感 | none | none | skipped | ffi-skip: 纯编译时模板比较器类型，无法通过 C ABI 暴露 |
| specs/SimpleIni.spec.md | SI_GenericNoCase 大小写不敏感比较#大小写不敏感 | none | none | skipped | ffi-skip: 纯编译时模板比较器类型，无法通过 C ABI 暴露 |
| specs/SimpleIni.spec.md | SI_ConvertA 无操作字符转换#无操作复制 | none | none | skipped | ffi-skip: 纯编译时模板转换器类型，无法通过 C ABI 暴露 |
| specs/SimpleIni.spec.md | SI_UTF8_SIGNATURE UTF-8 BOM 常量#获取常量值 | simpleini_spec::test_simpleini_scenario_36 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | CSimpleIniA 预定义类型#使用预定义类型 | simpleini_spec::test_simpleini_scenario_19 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | CSimpleIniCaseA 预定义类型（大小写敏感）#大小写敏感实例 | simpleini_spec::test_simpleini_scenario_37 | none | generated | 已生成并通过验证 |
| specs/SimpleIni.spec.md | CSimpleIniW 预定义宽字符类型#宽字符实例 | none | none | skipped | ffi-skip: 宽字符 wchar_t 模板实例化，当前 FFI 仅面向 char 类型 |
| specs/SimpleIni.spec.md | CSimpleIniCaseW 预定义宽字符类型（大小写敏感）#宽字符大小写敏感实例 | none | none | skipped | ffi-skip: 宽字符 wchar_t 模板实例化，当前 FFI 仅面向 char 类型 |

## 统计信息

- generated: 66
- skipped: 8
- ffi_pending: 0
- pending: 0
- total: 74
- files_total: 1
- files_generated: 1
- files_pending: 0
- files_skipped: 0
