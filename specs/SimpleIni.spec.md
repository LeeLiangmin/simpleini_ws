# SimpleIni.h Specification

## Source Context

- Source: `SimpleIni.h`
- Related Headers: `none`（header-only 库）
- Related Tests: `tests/ts-snippets.cpp`, `tests/ts-sections.cpp`, `tests/ts-numeric.cpp`, `tests/ts-boolean.cpp`, `tests/ts-deletion.cpp`, `tests/ts-edgecases.cpp`, `tests/ts-multiline.cpp`, `tests/ts-roundtrip.cpp`, `tests/ts-quotes.cpp`, `tests/ts-casesensitivity.cpp`, `tests/ts-utf8.cpp`, `tests/ts-utf8-conversion.cpp`, `tests/ts-generic.cpp`, `tests/ts-noconvert.cpp`, `tests/ts-regressions.cpp`, `tests/ts-iostream.cpp`, `tests/ts-bugfix.cpp`, `tests/ts-wchar.cpp`
- Related Dependencies: C++ STL（`<map>`, `<multimap>`, `<list>`, `<string>`, `<algorithm>`），可选 `<unicode/ustring.h>`（SI_CONVERT_ICU），可选 `<iostream>`（SI_SUPPORT_IOSTREAMS）
- Build/Compile Context: CMake ≥ 3.14, C++17, header-only library target `SimpleIni`。编译条件：`SI_CONVERT_GENERIC`、`SI_NO_CONVERSION`、`SI_CONVERT_ICU`、`SI_CONVERT_WIN32`、`_WIN32`、`_UNICODE`、`SI_SUPPORT_IOSTREAMS`、`SI_HAS_WIDE_FILE`

## Interface Summary

| Interface | Kind | Signature | Decision | Reason |
| --- | --- | --- | --- | --- |
| SI_Error | type alias | using SI_Error = int; | Skip | 纯类型别名，无独立行为契约 |
| SI_OK | constant | constexpr int SI_OK = 0; | Skip | 错误码常量，通过返回值语义体现 |
| SI_UPDATED | constant | constexpr int SI_UPDATED = 1; | Skip | 错误码常量，通过返回值语义体现 |
| SI_INSERTED | constant | constexpr int SI_INSERTED = 2; | Skip | 错误码常量，通过返回值语义体现 |
| SI_FAIL | constant | constexpr int SI_FAIL = -1; | Skip | 错误码常量，通过返回值语义体现 |
| SI_NOMEM | constant | constexpr int SI_NOMEM = -2; | Skip | 错误码常量，通过返回值语义体现 |
| SI_FILE | constant | constexpr int SI_FILE = -3; | Skip | 错误码常量，通过返回值语义体现 |
| SI_MAX_FILE_SIZE | constant | constexpr size_t SI_MAX_FILE_SIZE = 1GiB; | Skip | 文件大小常量，在 Load/LoadData 的 Requirement 中体现 |
| SI_UTF8_SIGNATURE | macro | #define SI_UTF8_SIGNATURE "\xEF\xBB\xBF" | Include | 对外可见的 UTF-8 BOM 签名常量 |
| SI_NEWLINE_A | macro | #define SI_NEWLINE_A "\r\n"` or `"\n" | Skip | 平台换行符，内部使用 |
| SI_NEWLINE_W | macro | #define SI_NEWLINE_W L"\r\n"` or `L"\n" | Skip | 平台换行符，内部使用 |
| SI_HAS_WIDE_FILE | macro | #define SI_HAS_WIDE_FILE | Skip | 编译条件宏，外部不可直接使用 |
| SI_WCHAR_T | macro | #define SI_WCHAR_T wchar_t` or `UChar | Skip | 宽字符类型定义，内部使用 |
| CSimpleIniTempl | class template | template <class SI_CHAR, class SI_STRLESS, class SI_CONVERTER> class CSimpleIniTempl | Include | 主模板类，所有公开接口的容器 |
| Entry | struct | struct Entry { const SI_CHAR *pItem; const SI_CHAR *pComment; int nOrder; } | Include | INI 条目数据结构，影响指针生命周期和行为 |
| Entry::KeyOrder | functor | struct KeyOrder { bool operator()(...); } | Skip | Entry 内部比较器，通过 Entry 体现 |
| Entry::LoadOrder | functor | struct LoadOrder { bool operator()(...); } | Skip | Entry 内部比较器，通过 Entry 体现 |
| TNamesDepend | typedef | typedef std::list<Entry> TNamesDepend | Skip | 公开查询接口的返回值容器类型别名，无独立行为契约 |
| OutputWriter | class | class OutputWriter { virtual void Write(const char*) = 0; } | Include | Save 输出的抽象基类，定义写入接口契约 |
| FileWriter | class | class FileWriter : public OutputWriter | Skip | OutputWriter 的具体实现，无额外行为契约 |
| StringWriter | class | class StringWriter : public OutputWriter | Skip | OutputWriter 的具体实现，无额外行为契约 |
| Converter | class | class Converter : private SI_CONVERTER | Include | 字符编码转换器，对外提供转换能力 |
| CSimpleIniTempl_ctor | constructor | CSimpleIniTempl(bool a_bIsUtf8 = false, bool a_bMultiKey = false, bool a_bMultiLine = false) | Include | 构造函数，初始化配置选项 |
| ~CSimpleIniTempl | destructor | ~CSimpleIniTempl() | Include | 析构函数，自动释放资源 |
| Reset | method | void Reset() | Include | 释放所有内存并重置状态 |
| IsEmpty | method | bool IsEmpty() const | Include | 查询是否已加载任何数据 |
| SetUnicode | method | void SetUnicode(bool a_bIsUtf8 = true) | Include | 设置 UTF-8 存储格式 |
| IsUnicode | method | bool IsUnicode() const | Skip | SetUnicode 的配套查询，无独立契约 |
| SetMultiKey | method | void SetMultiKey(bool a_bAllowMultiKey = true) | Include | 设置是否允许多个同名键 |
| SetMultiLine | method | void SetMultiLine(bool a_bAllowMultiLine = true) | Include | 设置是否允许多行值 |
| SetSpaces | method | void SetSpaces(bool a_bSpaces = true) | Include | 设置保存时等号两侧是否添加空格 |
| SetQuotes | method | void SetQuotes(bool a_bParseQuotes = true) | Include | 设置是否解析引号内的值 |
| SetAllowKeyOnly | method | void SetAllowKeyOnly(bool a_bAllowKeyOnly = true) | Include | 设置是否允许无等号/值的键 |
| LoadFile-char | method | SI_Error LoadFile(const char *a_pszFile) | Include | 从文件路径加载 INI 数据 |
| LoadFile-wide | method | SI_Error LoadFile(const SI_WCHAR_T *a_pwszFile) | Include | 从宽字符路径加载 INI 数据 |
| LoadFile-FILE | method | SI_Error LoadFile(FILE *a_fpFile) | Include | 从文件指针加载 INI 数据 |
| LoadData-istream | method | SI_Error LoadData(std::istream &a_istream) | Include | 从输入流加载 INI 数据 |
| LoadData-string | method | SI_Error LoadData(const std::string &a_strData) | Include | 从 std::string 加载 INI 数据 |
| LoadData-buffer | method | SI_Error LoadData(const char *a_pData, size_t a_uDataLen) | Include | 从内存缓冲区加载 INI 数据 |
| SaveFile-char | method | SI_Error SaveFile(const char *a_pszFile, bool a_bAddSignature = true) const | Include | 将 INI 数据保存到文件路径 |
| SaveFile-wide | method | SI_Error SaveFile(const SI_WCHAR_T *a_pwszFile, bool a_bAddSignature = true) const | Include | 将 INI 数据保存到宽字符路径 |
| SaveFile-FILE | method | SI_Error SaveFile(FILE *a_pFile, bool a_bAddSignature = false) const | Include | 将 INI 数据写入文件指针 |
| Save-OutputWriter | method | SI_Error Save(OutputWriter &a_oOutput, bool a_bAddSignature = false) const | Include | 通过 OutputWriter 输出 INI 数据 |
| Save-ostream | method | SI_Error Save(std::ostream &a_ostream, bool a_bAddSignature = false) const | Include | 将 INI 数据写入输出流 |
| Save-string | method | SI_Error Save(std::string &a_sBuffer, bool a_bAddSignature = false) const | Include | 将 INI 数据追加到字符串 |
| GetAllSections | method | void GetAllSections(TNamesDepend &a_names) const | Include | 获取所有 section 名称 |
| GetAllKeys | method | bool GetAllKeys(const SI_CHAR *a_pSection, TNamesDepend &a_names) const | Include | 获取指定 section 的所有唯一键名 |
| GetAllValues | method | bool GetAllValues(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, TNamesDepend &a_values) const | Include | 获取指定 section/key 的所有值 |
| GetSectionSize | method | int GetSectionSize(const SI_CHAR *a_pSection) const | Include | 查询 section 中的键数量 |
| GetSection | method | const TKeyVal *GetSection(const SI_CHAR *a_pSection) const | Include | 获取 section 的所有键值对映射 |
| SectionExists | method | bool SectionExists(const SI_CHAR *a_pSection) const | Include | 检查 section 是否存在 |
| KeyExists | method | bool KeyExists(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey) const | Include | 检查 key 是否存在 |
| GetValue | method | const SI_CHAR *GetValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, const SI_CHAR *a_pDefault = NULL, bool *a_pHasMultiple = NULL) const | Include | 获取字符串值 |
| GetLongValue | method | long GetLongValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, long a_nDefault = 0, bool *a_pHasMultiple = NULL) const | Include | 获取数值（long） |
| GetDoubleValue | method | double GetDoubleValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, double a_nDefault = 0, bool *a_pHasMultiple = NULL) const | Include | 获取数值（double） |
| GetBoolValue | method | bool GetBoolValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, bool a_bDefault = false, bool *a_pHasMultiple = NULL) const | Include | 获取布尔值 |
| SetValue | method | SI_Error SetValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, const SI_CHAR *a_pValue, const SI_CHAR *a_pComment = NULL, bool a_bForceReplace = false) | Include | 设置键值对 |
| SetLongValue | method | SI_Error SetLongValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, long a_nValue, const SI_CHAR *a_pComment = NULL, bool a_bUseHex = false, bool a_bForceReplace = false) | Include | 设置数值（long） |
| SetDoubleValue | method | SI_Error SetDoubleValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, double a_nValue, const SI_CHAR *a_pComment = NULL, bool a_bForceReplace = false) | Include | 设置数值（double） |
| SetBoolValue | method | SI_Error SetBoolValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, bool a_bValue, const SI_CHAR *a_pComment = NULL, bool a_bForceReplace = false) | Include | 设置布尔值 |
| Delete | method | bool Delete(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, bool a_bRemoveEmpty = false) | Include | 删除 section 或 key |
| DeleteValue | method | bool DeleteValue(const SI_CHAR *a_pSection, const SI_CHAR *a_pKey, const SI_CHAR *a_pValue, bool a_bRemoveEmpty = false) | Include | 删除特定值的 key |
| GetConverter | method | Converter GetConverter() const | Include | 获取编码转换器 |
| SI_GenericCase | struct template | template <class SI_CHAR> struct SI_GenericCase | Include | 通用大小写敏感字符串比较器 |
| SI_GenericNoCase | struct template | template <class SI_CHAR> struct SI_GenericNoCase | Include | 通用 ASCII 大小写不敏感字符串比较器 |
| SI_ConvertA | class template | template <class SI_CHAR> class SI_ConvertA | Include | 无操作字符编码转换器（用于 char 类型） |
| CSimpleIniA | typedef | typedef CSimpleIniTempl<char, SI_NoCase<char>, SI_ConvertA<char>> CSimpleIniA; | Include | char 型、大小写不敏感默认实例类型 |
| CSimpleIniCaseA | typedef | typedef CSimpleIniTempl<char, SI_Case<char>, SI_ConvertA<char>> CSimpleIniCaseA; | Include | char 型、大小写敏感实例类型 |
| CSimpleIniW | typedef | typedef CSimpleIniTempl<...> CSimpleIniW; | Include | 宽字符、大小写不敏感实例类型 |
| CSimpleIniCaseW | typedef | typedef CSimpleIniTempl<...> CSimpleIniCaseW; | Include | 宽字符、大小写敏感实例类型 |

## Data Model Summary

| Type/Macro | Kind | Definition | Notes |
| --- | --- | --- | --- |
| Entry | struct | SimpleIni.h:Entry | INI 条目：包含 pItem, pComment, nOrder 字段，指针指向内部存储 |
| Entry::KeyOrder | nested struct | SimpleIni.h:Entry::KeyOrder | 严格按键名字典序排列的比较器 |
| Entry::LoadOrder | nested struct | SimpleIni.h:Entry::LoadOrder | 先按 nOrder 再按 KeyOrder 排列的比较器 |
| TKeyVal | typedef | SimpleIni.h:TKeyVal | std::multimap<Entry, const SI_CHAR*, KeyOrder> |
| TSection | typedef | SimpleIni.h:TSection | std::map<Entry, TKeyVal, KeyOrder> |
| TNamesDepend | typedef | SimpleIni.h:TNamesDepend | std::list<Entry> |
| OutputWriter | class | SimpleIni.h:OutputWriter | Save 输出的抽象基类 |
| FileWriter | class | SimpleIni.h:FileWriter | 写入 FILE* 的输出器 |
| StringWriter | class | SimpleIni.h:StringWriter | 写入 std::string 的输出器 |
| Converter | class | SimpleIni.h:Converter | 调用方文本与存储格式之间的编码转换器 |
| SI_GenericCase | struct template | SimpleIni.h:SI_GenericCase | 通用大小写敏感字符串比较 |
| SI_GenericNoCase | struct template | SimpleIni.h:SI_GenericNoCase | 通用 ASCII 大小写不敏感字符串比较 |
| SI_ConvertA | class template | SimpleIni.h:SI_ConvertA | 无操作转换（ASCII/MBCS/UTF-8 无需转换） |
| SI_Error | type alias | SimpleIni.h:SI_Error | int 类型别名，用作所有 API 的返回类型 |
| SI_OK | constant | SimpleIni.h:SI_OK | 成功 |
| SI_UPDATED | constant | SimpleIni.h:SI_UPDATED | 值已更新 |
| SI_INSERTED | constant | SimpleIni.h:SI_INSERTED | 值已插入 |
| SI_FAIL | constant | SimpleIni.h:SI_FAIL | 通用失败 |
| SI_NOMEM | constant | SimpleIni.h:SI_NOMEM | 内存不足 |
| SI_FILE | constant | SimpleIni.h:SI_FILE | 文件错误 |
| SI_MAX_FILE_SIZE | constant | SimpleIni.h:SI_MAX_FILE_SIZE | 1 GiB 文件大小上限 |
| SI_UTF8_SIGNATURE | macro | SimpleIni.h:SI_UTF8_SIGNATURE | UTF-8 BOM 字节序列 |
| CSimpleIniA | typedef | SimpleIni.h:CSimpleIniA | char/大小写不敏感实例 |
| CSimpleIniCaseA | typedef | SimpleIni.h:CSimpleIniCaseA | char/大小写敏感实例 |
| CSimpleIniW | typedef | SimpleIni.h:CSimpleIniW | wchar_t/UChar/大小写不敏感实例 |
| CSimpleIniCaseW | typedef | SimpleIni.h:CSimpleIniCaseW | wchar_t/UChar/大小写敏感实例 |

## ADDED Requirements

### Requirement: CSimpleIniTempl 构造函数初始化系统
系统 MUST 创建一个处于空状态的 INI 数据管理器实例，根据构造函数参数初始化存储格式、多键和多行值的配置。

#### Scenario: 默认构造产生空实例
- **GIVEN** 不传入任何参数
- **WHEN** 构造 `CSimpleIniTempl` 实例
- **THEN** `IsEmpty()` MUST 返回 true，`IsUnicode()` MUST 返回 false，且无任何 section 或 key 数据

Trace: `SimpleIni.h:CSimpleIniTempl`, `tests/ts-snippets.cpp:TestSnippets.TestSimple`

### Requirement: ~CSimpleIniTempl 析构释放资源
系统 MUST 在析构时自动释放所有已分配内存，包括 INI 数据缓冲区和动态分配的字符串副本，无内存泄漏。

#### Scenario: 析构自动清理
- **GIVEN** 已加载数据的 `CSimpleIniTempl` 实例
- **WHEN** 实例超出作用域被销毁
- **THEN** 所有内部动态分配的内存 MUST 被释放

Trace: `SimpleIni.h:~CSimpleIniTempl`

### Requirement: CSimpleIniTempl_ctor 构造函数初始化
系统 MUST 创建一个处于空状态的 INI 数据管理器实例，根据构造函数参数设置存储格式、多键和多行值的初始配置。

#### Scenario: 默认构造空实例
- **GIVEN** 不传入任何参数
- **WHEN** 构造 `CSimpleIniTempl` 实例
- **THEN** `IsEmpty()` MUST 返回 true，`IsUnicode()` MUST 返回 false，`IsMultiKey()` MUST 返回 false，`IsMultiLine()` MUST 返回 false

Trace: `SimpleIni.h:CSimpleIniTempl_ctor`, `tests/ts-snippets.cpp:TestSnippets.TestSimple`

### Requirement: Reset 重置全部数据
系统 MUST 释放所有已加载的 INI 数据、字符串副本和文件注释，将内部状态恢复为构造后的初始值，但不改变配置选项。

#### Scenario: 重置后为空
- **GIVEN** 实例已加载包含多个 section 和 key 的 INI 数据
- **WHEN** 调用 `Reset()`
- **THEN** `IsEmpty()` MUST 返回 true，且之前通过 `GetValue` 获得的指针 MUST 被视为无效

Trace: `SimpleIni.h:Reset`, `tests/ts-snippets.cpp:TestSnippets.TestSimple`

### Requirement: IsEmpty 判空查询
系统 MUST 返回当前实例是否包含任何已解析的 INI 数据。

#### Scenario: 刚构造返回 true
- **GIVEN** 刚构造的实例
- **WHEN** 调用 `IsEmpty()`
- **THEN** MUST 返回 true

Trace: `SimpleIni.h:IsEmpty`

#### Scenario: 加载后返回 false
- **GIVEN** 实例已加载 INI 数据
- **WHEN** 调用 `IsEmpty()`
- **THEN** MUST 返回 false

Trace: `SimpleIni.h:IsEmpty`, `tests/ts-snippets.cpp:TestSnippets.TestLoadFile`

### Requirement: SetUnicode 设置 UTF-8 格式
系统 MUST 在未加载任何 INI 数据时设置 UTF-8 存储格式标志，但 MUST NOT 在已加载数据后更改该标志。

#### Scenario: 设置 UTF-8
- **GIVEN** 刚构造的实例
- **WHEN** 调用 `SetUnicode(true)`
- **THEN** `IsUnicode()` MUST 返回 true

Trace: `SimpleIni.h:SetUnicode`, `SimpleIni.h:IsUnicode`

### Requirement: SetMultiKey 多键配置
系统 MUST 根据 `SetMultiKey` 的配置决定是否允许同一个 section 中存在多个同名键的条目。启用时所有值 SHOULD 可查询；禁用时只有最后一个值 SHOULD 保留。

#### Scenario: 启用多键保留全部值
- **GIVEN** `SetMultiKey(true)` 且加载 `[section]\nkey=v1\nkey=v2`
- **WHEN** 调用 `GetAllValues("section", "key", values)`
- **THEN** values MUST 同时包含 "v1" 和 "v2"

Trace: `SimpleIni.h:SetMultiKey`, `SimpleIni.h:IsMultiKey`, `tests/ts-roundtrip.cpp:TestRoundTrip.TestMultiGood`

#### Scenario: 禁用多键只保留最后值
- **GIVEN** `SetMultiKey(false)` 且加载 `[section]\nkey=v1\nkey=v2`
- **WHEN** 调用 `GetValue("section", "key")`
- **THEN** MUST 返回 "v2"

Trace: `SimpleIni.h:SetMultiKey`, `SimpleIni.h:IsMultiKey`, `tests/ts-roundtrip.cpp:TestRoundTrip.TestMultiBad`

### Requirement: SetMultiLine 多行值配置
系统 MUST 在启用多行值时，解析 `<<<TAG ... TAG` 格式的多行值，并将行内换行符统一为 `\n`。禁用时 SHALL 将 `<<<TAG` 开始的文本作为普通单行值返回。

#### Scenario: 基本多行值
- **GIVEN** `SetMultiLine(true)` 且加载 `[section]\nkey = <<<END\nLine1\nLine2\nEND`
- **WHEN** 调用 `GetValue("section", "key")`
- **THEN** MUST 返回 `"Line1\nLine2"`，开头和结尾的边界换行符被移除

Trace: `SimpleIni.h:SetMultiLine`, `SimpleIni.h:IsMultiLine`, `tests/ts-multiline.cpp:TestMultiline.TestBasicMultiline`

### Requirement: SetSpaces 输出空格配置
系统 MUST 控制保存 INI 数据时等号两侧是否添加空格。

#### Scenario: 启用等号空格
- **GIVEN** `SetSpaces(true)` 且已加载包含 `key = value` 的数据
- **WHEN** 保存并通过 `Save(string)` 获取输出
- **THEN** 输出中 MUST 保留 `key = value` 格式（等号两侧各有一个空格）

Trace: `SimpleIni.h:SetSpaces`, `SimpleIni.h:UsingSpaces`, `tests/ts-roundtrip.cpp:TestRoundTrip.TestSpacesTrue`

### Requirement: SetQuotes 引号解析配置
系统 MUST 在启用引号解析时，去除值外围的匹配双引号；禁用时 SHALL 保留所有双引号字符。

#### Scenario: 引号解析去除包围引号
- **GIVEN** `SetQuotes(true)` 且加载 `[section]\nkey = "foo"`
- **WHEN** 调用 `GetValue("section", "key")`
- **THEN** MUST 返回 `"foo"`（不含外围引号）

Trace: `SimpleIni.h:SetQuotes`, `SimpleIni.h:UsingQuotes`, `tests/ts-quotes.cpp:TestQuotes.TestGeneral`

#### Scenario: 禁用引号保留原值
- **GIVEN** `SetQuotes(false)` 且加载 `[section]\nkey = "foo"`
- **WHEN** 调用 `GetValue("section", "key")`
- **THEN** MUST 返回 `"\"foo\""`（保留外围引号）

Trace: `SimpleIni.h:SetQuotes`, `SimpleIni.h:UsingQuotes`, `tests/ts-quotes.cpp:TestQuotes.TestEmptyDisabled`

### Requirement: SetAllowKeyOnly 键-only 配置
系统 MUST 在启用时，将 INI 文件中无等号的行识别为有效键；禁用时 SHALL 忽略无等号的行。

#### Scenario: 允许无值键
- **GIVEN** `SetAllowKeyOnly(true)` 且加载 `[section]\nbarekey`
- **WHEN** 调用 `KeyExists("section", "barekey")`
- **THEN** MUST 返回 true

Trace: `SimpleIni.h:SetAllowKeyOnly`, `SimpleIni.h:GetAllowKeyOnly`

### Requirement: LoadFile-char 从文件路径加载
系统 MUST 从指定的文件路径读取 INI 格式数据并解析到内存中。文件不存在或无法打开时 MUST 返回 `SI_FILE`。

#### Scenario: 正常加载
- **GIVEN** 文件路径指向包含有效 INI 数据且可读的文件
- **WHEN** 调用 `LoadFile("example.ini")`
- **THEN** MUST 返回 `SI_OK`，且 `IsEmpty()` MUST 返回 false

Trace: `SimpleIni.h:LoadFile`, `tests/ts-snippets.cpp:TestSnippets.TestLoadFile`, `tests/ts-snippets.cpp:TestSnippets.TestSimple`

#### Scenario: 文件不存在
- **GIVEN** 文件路径指向不存在的文件
- **WHEN** 调用 `LoadFile("nonexistent.ini")`
- **THEN** MUST 返回 `SI_FILE`

Trace: `SimpleIni.h:LoadFile`

### Requirement: LoadFile-wide 从宽字符路径加载
系统 MUST 在定义了 `SI_HAS_WIDE_FILE` 时，从宽字符路径读取 INI 文件并解析到内存中。文件不存在时 MUST 返回 `SI_FILE`。

#### Scenario: 宽字符路径正常加载
- **GIVEN** `SI_HAS_WIDE_FILE` 已定义且路径存在有效 INI 文件
- **WHEN** 调用 `LoadFile(L"example.ini")`
- **THEN** MUST 返回 `SI_OK`

Trace: `SimpleIni.h:LoadFile`, `SimpleIni.h:SI_HAS_WIDE_FILE`

### Requirement: LoadFile-FILE 从文件指针加载
系统 MUST 从已打开的 `FILE*` 指针读取数据直到 EOF，并将内容解析为 INI 数据。

#### Scenario: 文件指针加载
- **GIVEN** 以二进制读取模式打开的有效 `FILE*` 指针
- **WHEN** 调用 `LoadFile(fp)`
- **THEN** MUST 返回 `SI_OK`，且数据可正常查询

Trace: `SimpleIni.h:LoadFile`

### Requirement: LoadData-string 从 std::string 加载
系统 MUST 从 `std::string` 对象的内容加载并解析 INI 数据。加载后可通过 `GetValue`、`SectionExists` 等查询接口访问数据。

#### Scenario: 字符串加载
- **GIVEN** 包含 `"[section]\nkey = value\n"` 的 std::string
- **WHEN** 调用 `LoadData(example)`
- **THEN** MUST 返回 `SI_OK`，且 `GetValue("section", "key")` 返回 "value"

Trace: `SimpleIni.h:LoadData`, `tests/ts-snippets.cpp:TestSnippets.TestLoadString`

### Requirement: LoadData-buffer 从内存缓冲区加载
系统 MUST 从 `const char*` 指针和长度参数指定的内存缓冲区加载并解析 INI 数据。

#### Scenario: 缓冲区加载
- **GIVEN** 指向 INI 格式字符串的指针和对应长度
- **WHEN** 调用 `LoadData(data, len)`
- **THEN** MUST 返回 `SI_OK`

Trace: `SimpleIni.h:LoadData`

### Requirement: LoadData-istream 从输入流加载
系统 MUST 在定义了 `SI_SUPPORT_IOSTREAMS` 时，从 `std::istream` 读取 INI 数据直到 EOF。流中包含 NUL 字节 MUST 被拒绝返回 `SI_FAIL`；流大小超过 `SI_MAX_FILE_SIZE` MUST 被拒绝返回 `SI_FILE`。

#### Scenario: 从 istream 加载
- **GIVEN** 包含有效 INI 数据的 `std::istream`
- **WHEN** 调用 `LoadData(istream)`
- **THEN** MUST 返回 `SI_OK`

Trace: `SimpleIni.h:LoadData`, `SimpleIni.h:SI_SUPPORT_IOSTREAMS`

### Requirement: SaveFile-char 保存到文件
系统 MUST 将内存中的 INI 数据写入指定文件路径，可选择在 UTF-8 输出前附加 BOM。写入失败时 MUST 返回 `SI_FILE`。

#### Scenario: 写入文件路径
- **GIVEN** 已加载 INI 数据的实例
- **WHEN** 调用 `SaveFile("output.ini")`
- **THEN** MUST 返回 `SI_OK`，且磁盘文件内容与预期的 INI 格式一致

Trace: `SimpleIni.h:SaveFile`

### Requirement: SaveFile-wide 保存到宽字符路径
系统 MUST 在定义了 `SI_HAS_WIDE_FILE` 时，将 INI 数据写入宽字符路径指定的文件。

#### Scenario: 宽字符路径写入
- **GIVEN** `SI_HAS_WIDE_FILE` 已定义且已加载数据的实例
- **WHEN** 调用 `SaveFile(L"output.ini")`
- **THEN** MUST 返回 `SI_OK`

Trace: `SimpleIni.h:SaveFile`

### Requirement: SaveFile-FILE 保存到文件指针
系统 MUST 将内存中的 INI 数据写入已打开的 `FILE*` 指针。

#### Scenario: 写入文件指针
- **GIVEN** 以二进制写入模式打开的有效 `FILE*` 指针
- **WHEN** 调用 `SaveFile(fp)`
- **THEN** MUST 返回 `SI_OK`

Trace: `SimpleIni.h:SaveFile`

### Requirement: Save-OutputWriter 通过 OutputWriter 输出
系统 MUST 通过 `OutputWriter::Write()` 回调逐段输出 INI 格式数据。可选择前置 UTF-8 BOM。

#### Scenario: OutputWriter 输出
- **GIVEN** 已加载数据的实例和 `OutputWriter` 子类实例
- **WHEN** 调用 `Save(writer)`
- **THEN** MUST 返回 `SI_OK`，且 writer 接收到 INI 格式文本

Trace: `SimpleIni.h:Save`

### Requirement: Save-ostream 保存到输出流
系统 MUST 在定义了 `SI_SUPPORT_IOSTREAMS` 时，将 INI 数据写入 `std::ostream`。

#### Scenario: ostream 输出
- **GIVEN** 已加载数据的实例
- **WHEN** 调用 `Save(ostream)`
- **THEN** MUST 返回 `SI_OK`

Trace: `SimpleIni.h:Save`

### Requirement: Save-string 保存到字符串
系统 MUST 将 INI 格式数据追加到 `std::string` 尾部。

#### Scenario: 追加到字符串
- **GIVEN** 已加载 INI 数据的实例
- **WHEN** 调用 `Save(output)`
- **THEN** MUST 返回 `SI_OK`，且 output 包含 INI 格式文本，内容与原始数据一致（保留顺序和注释）

Trace: `SimpleIni.h:Save`, `tests/ts-roundtrip.cpp:TestRoundTrip.TestStandard`

### Requirement: GetAllSections 获取所有 section
系统 MUST 将所有 section 名称追加到 `TNamesDepend` 容器中。section 名称的返回顺序 SHALL 不保证。

#### Scenario: 获取全部 section 名称
- **GIVEN** 已加载包含 `[section1]`、`[section2]`、`[section3]` 的 INI 数据
- **WHEN** 调用 `GetAllSections(sections)`
- **THEN** sections MUST 包含 "section1"、"section2"、"section3"，且 `sections.size()` MUST 为 3

Trace: `SimpleIni.h:GetAllSections`, `tests/ts-snippets.cpp:TestSnippets.TestSectionsAndKeys`

### Requirement: GetAllKeys 获取 section 内所有键名
系统 MUST 将指定 section 中所有唯一的键名追加到 `TNamesDepend` 容器中。section 不存在时 MUST 返回 false。

#### Scenario: 获取键名
- **GIVEN** section1 包含 `key1 = v1` 和 `key2 = v2`
- **WHEN** 调用 `GetAllKeys("section1", keys)`
- **THEN** keys MUST 包含 "key1" 和 "key2"

Trace: `SimpleIni.h:GetAllKeys`, `tests/ts-snippets.cpp:TestSnippets.TestSectionsAndKeys`

#### Scenario: section 不存在
- **GIVEN** 不存在的 section 名称
- **WHEN** 调用 `GetAllKeys("missing", keys)`
- **THEN** MUST 返回 false

Trace: `SimpleIni.h:GetAllKeys`

### Requirement: GetAllValues 获取键对应的所有值
系统 MUST 将指定 section 和 key 对应的所有值追加到 `TNamesDepend` 容器中。多键模式下，全部值均被返回。

#### Scenario: 多值返回
- **GIVEN** 多键模式启用的数据 `[section]\nkey=v1\nkey=v2`
- **WHEN** 调用 `GetAllValues("section", "key", values)`
- **THEN** values MUST 同时包含 "v1" 和 "v2"

Trace: `SimpleIni.h:GetAllValues`

### Requirement: GetSectionSize 查询 section 大小
系统 MUST 返回指定 section 中的键数量。多键模式下 SHALL 统计唯一键数。section 不存在时 MUST 返回 -1。

#### Scenario: 正常 section
- **GIVEN** section 包含 3 个键
- **WHEN** 调用 `GetSectionSize("section")`
- **THEN** MUST 返回 3

Trace: `SimpleIni.h:GetSectionSize`, `tests/ts-sections.cpp:TestSections.TestGetSectionSize`

#### Scenario: 空 section
- **GIVEN** 空的 section
- **WHEN** 调用 `GetSectionSize("empty")`
- **THEN** MUST 返回 0

Trace: `SimpleIni.h:GetSectionSize`, `tests/ts-sections.cpp:TestSections.TestGetSectionSize`

#### Scenario: 不存在的 section
- **GIVEN** section 不存在
- **WHEN** 调用 `GetSectionSize("missing")`
- **THEN** MUST 返回 -1

Trace: `SimpleIni.h:GetSectionSize`, `tests/ts-sections.cpp:TestSections.TestGetSectionSize`

### Requirement: GetSection 获取 section 映射
系统 MUST 返回指定 section 的键值对映射指针。section 不存在时 MUST 返回 NULL。

#### Scenario: 获取映射
- **GIVEN** section 包含 3 个键值对
- **WHEN** 调用 `GetSection("section1")`
- **THEN** MUST 返回非空指针，且映射大小等于键值对数量

Trace: `SimpleIni.h:GetSection`, `tests/ts-sections.cpp:TestSections.TestGetSection`

#### Scenario: 不存在的 section
- **GIVEN** 不存在的 section 名称
- **WHEN** 调用 `GetSection("missing")`
- **THEN** MUST 返回 NULL

Trace: `SimpleIni.h:GetSection`, `tests/ts-sections.cpp:TestSections.TestGetSectionMissing`

### Requirement: SectionExists 检查 section 存在性
系统 MUST 返回指定 section 是否存在于已加载的 INI 数据中。

#### Scenario: 存在 section
- **GIVEN** INI 数据包含该 section
- **WHEN** 调用 `SectionExists("section1")`
- **THEN** MUST 返回 true

Trace: `SimpleIni.h:SectionExists`, `tests/ts-sections.cpp:TestSections.TestSectionExists`

#### Scenario: 不存在 section
- **GIVEN** INI 数据不包含该 section
- **WHEN** 调用 `SectionExists("missing")`
- **THEN** MUST 返回 false

Trace: `SimpleIni.h:SectionExists`, `tests/ts-sections.cpp:TestSections.TestSectionExists`

### Requirement: KeyExists 检查 key 存在性
系统 MUST 返回指定 section 中是否存在指定 key。

#### Scenario: key 存在
- **GIVEN** section 包含该 key
- **WHEN** 调用 `KeyExists("section", "key")`
- **THEN** MUST 返回 true

Trace: `SimpleIni.h:KeyExists`, `tests/ts-sections.cpp:TestSections.TestKeyExists`

#### Scenario: key 不存在
- **GIVEN** section 不包含该 key
- **WHEN** 调用 `KeyExists("section", "missing")`
- **THEN** MUST 返回 false

Trace: `SimpleIni.h:KeyExists`, `tests/ts-sections.cpp:TestSections.TestKeyExists`

### Requirement: GetValue 获取字符串值
系统 MUST 返回指定 section 和 key 对应的字符串值指针。key 不存在时 MUST 返回 `a_pDefault`。当存在多个同名 key 时，`a_pHasMultiple` MUST 被设置为 true。

#### Scenario: 获取存在的值
- **GIVEN** 加载 `[section]\nkey = value`
- **WHEN** 调用 `GetValue("section", "key", "default")`
- **THEN** MUST 返回 "value"

Trace: `SimpleIni.h:GetValue`, `tests/ts-snippets.cpp:TestSnippets.TestSimple`

#### Scenario: 获取不存在的 key
- **GIVEN** key 不存在
- **WHEN** 调用 `GetValue("section", "missing", "default")`
- **THEN** MUST 返回 "default"

Trace: `SimpleIni.h:GetValue`

### Requirement: GetLongValue 获取数值
系统 MUST 将指定 section/key 的值解析为 `long` 整数。`0x` 或 `0X` 前缀字符串 MUST 按十六进制解析。非数字字符串或空字符串 MUST 返回 `a_nDefault`。部分匹配的字符串（如 "123abc"）MUST 返回默认值。

#### Scenario: 解析正数
- **GIVEN** INI 数据包含 `positive = 42`
- **WHEN** 调用 `GetLongValue("numbers", "positive", 0)`
- **THEN** MUST 返回 42

Trace: `SimpleIni.h:GetLongValue`, `tests/ts-numeric.cpp:TestNumeric.TestGetLongValuePositive`

#### Scenario: 解析负数
- **GIVEN** INI 数据包含 `negative = -123`
- **WHEN** 调用 `GetLongValue("numbers", "negative", 0)`
- **THEN** MUST 返回 -123

Trace: `SimpleIni.h:GetLongValue`, `tests/ts-numeric.cpp:TestNumeric.TestGetLongValuePositive`

#### Scenario: 解析十六进制
- **GIVEN** INI 数据包含 `hex = 0xFF`
- **WHEN** 调用 `GetLongValue("numbers", "hex", 0)`
- **THEN** MUST 返回 255

Trace: `SimpleIni.h:GetLongValue`, `tests/ts-numeric.cpp:TestNumeric.TestGetLongValueHex`

#### Scenario: 无效文本返回默认值
- **GIVEN** INI 数据包含 `text = hello`
- **WHEN** 调用 `GetLongValue("numbers", "text", 999)`
- **THEN** MUST 返回 999

Trace: `SimpleIni.h:GetLongValue`, `tests/ts-numeric.cpp:TestNumeric.TestGetLongValueInvalid`

### Requirement: GetDoubleValue 获取浮点值
系统 MUST 将指定 section/key 的值解析为 `double` 并返回。解析失败时 MUST 返回 `a_nDefault`。

#### Scenario: 解析浮点数
- **GIVEN** INI 数据包含 `pi = 3.14159`
- **WHEN** 调用 `GetDoubleValue("section", "pi", 0.0)`
- **THEN** MUST 返回 3.14159

Trace: `SimpleIni.h:GetDoubleValue`

### Requirement: GetBoolValue 获取布尔值
系统 MUST 将指定 section/key 的值解析为布尔值。以 `"t"`、`"true"`、`"y"`、`"yes"`、`"on"` 或 `"1"` 开头（大小写不敏感）的值 MUST 返回 true；以 `"f"`、`"false"`、`"n"`、`"no"`、`"off"` 或 `"0"` 开头的值 MUST 返回 false。无法识别的值 MUST 返回 `a_bDefault`。

#### Scenario: 识别 true 值
- **GIVEN** INI 数据包含 `flag = true`
- **WHEN** 调用 `GetBoolValue("bools", "flag", false)`
- **THEN** MUST 返回 true

Trace: `SimpleIni.h:GetBoolValue`, `tests/ts-boolean.cpp:TestBoolean.TestGetBoolValueTrue`

#### Scenario: 识别 false 值
- **GIVEN** INI 数据包含 `flag = false`
- **WHEN** 调用 `GetBoolValue("bools", "flag", true)`
- **THEN** MUST 返回 false

Trace: `SimpleIni.h:GetBoolValue`, `tests/ts-boolean.cpp:TestBoolean.TestGetBoolValueFalse`

#### Scenario: 无法识别的值
- **GIVEN** INI 数据包含 `flag = maybe`
- **WHEN** 调用 `GetBoolValue("bools", "flag", true)`
- **THEN** MUST 返回 true（即默认值）

Trace: `SimpleIni.h:GetBoolValue`, `tests/ts-boolean.cpp:TestBoolean.TestGetBoolValueUnrecognized`

### Requirement: SetValue 设置键值对
系统 MUST 插入或更新指定 section 和 key 的值。插入成功时 MUST 返回 `SI_INSERTED`；更新已有值时 MUST 返回 `SI_UPDATED`。传入 `a_pComment` 且条目为新插入时 MUST 同时设置注释。

#### Scenario: 插入新值
- **GIVEN** 空实例
- **WHEN** 调用 `SetValue("section", "key", "value")`
- **THEN** MUST 返回 `SI_INSERTED`，且 `GetValue("section", "key")` MUST 返回 "value"

Trace: `SimpleIni.h:SetValue`, `tests/ts-snippets.cpp:TestSnippets.TestSimple`

#### Scenario: 更新现有值
- **GIVEN** 已有 `[section]\nkey = old`
- **WHEN** 调用 `SetValue("section", "key", "new")`
- **THEN** MUST 返回 `SI_UPDATED`，且 `GetValue("section", "key")` MUST 返回 "new"

Trace: `SimpleIni.h:SetValue`, `tests/ts-snippets.cpp:TestSnippets.TestSimple`

### Requirement: SetLongValue 设置数值
系统 MUST 插入或更新指定 section/key 的 `long` 数值。`a_bUseHex` 为 true 时 SHOULD 以十六进制格式写入文件。

#### Scenario: 插入数值
- **GIVEN** 空实例
- **WHEN** 调用 `SetLongValue("numbers", "val", 12345)`
- **THEN** MUST 返回 `SI_INSERTED`，且 `GetLongValue("numbers", "val", 0)` MUST 返回 12345

Trace: `SimpleIni.h:SetLongValue`, `tests/ts-numeric.cpp:TestNumeric.TestSetLongValue`

#### Scenario: 更新数值
- **GIVEN** 已有 `[numbers]\nval=12345`
- **WHEN** 调用 `SetLongValue("numbers", "val", 67890)`
- **THEN** MUST 返回 `SI_UPDATED`

Trace: `SimpleIni.h:SetLongValue`, `tests/ts-numeric.cpp:TestNumeric.TestSetLongValue`

#### Scenario: 十六进制保存
- **GIVEN** 空实例
- **WHEN** 调用 `SetLongValue("numbers", "h", 255, nullptr, true)` 并 `Save(output)`
- **THEN** output SHOULD 包含 "0xff"

Trace: `SimpleIni.h:SetLongValue`, `tests/ts-numeric.cpp:TestNumeric.TestSetLongValueHex`

### Requirement: SetDoubleValue 设置浮点值
系统 MUST 插入或更新指定 section/key 的 `double` 数值。

#### Scenario: 插入浮点值
- **GIVEN** 空实例
- **WHEN** 调用 `SetDoubleValue("section", "pi", 3.14)`
- **THEN** MUST 返回 `SI_INSERTED`，且 `GetDoubleValue("section", "pi", 0.0)` MUST 返回 3.14

Trace: `SimpleIni.h:SetDoubleValue`

### Requirement: SetBoolValue 设置布尔值
系统 MUST 插入或更新指定 section/key 的布尔值。true 值 SHALL 保存为字符串 "true"，false 值 SHALL 保存为字符串 "false"。

#### Scenario: 插入 true
- **GIVEN** 空实例
- **WHEN** 调用 `SetBoolValue("bools", "flag", true)`
- **THEN** MUST 返回 `SI_INSERTED`，且 `GetBoolValue("bools", "flag", false)` MUST 返回 true

Trace: `SimpleIni.h:SetBoolValue`, `tests/ts-boolean.cpp:TestBoolean.TestSetBoolValue`

### Requirement: Delete 删除 section 或 key
系统 MUST 删除指定 section 或 key。删除不存在的条目时 MUST 返回 false。`a_bRemoveEmpty` 为 true 时，删除最后一个 key 后 SHOULD 同时删除所属 section。

#### Scenario: 删除整个 section
- **GIVEN** 包含 section1 的 INI 数据
- **WHEN** 调用 `Delete("section1", nullptr)`
- **THEN** `SectionExists("section1")` MUST 返回 false

Trace: `SimpleIni.h:Delete`, `tests/ts-deletion.cpp:TestDeletion.TestDeleteSection`

#### Scenario: 删除单个 key
- **GIVEN** section 包含 key1、key2、key3
- **WHEN** 调用 `Delete("section", "key2")`
- **THEN** `KeyExists("section", "key2")` MUST 返回 false，但 key1 和 key3 MUST 仍然存在

Trace: `SimpleIni.h:Delete`, `tests/ts-deletion.cpp:TestDeletion.TestDeleteKey`

#### Scenario: 删除并移除空 section
- **GIVEN** section 只含一个 key
- **WHEN** 调用 `Delete("section", "key", true)`
- **THEN** `SectionExists("section")` MUST 返回 false

Trace: `SimpleIni.h:Delete`, `tests/ts-deletion.cpp:TestDeletion.TestDeleteKeyRemoveEmpty`

#### Scenario: 删除后保留空 section
- **GIVEN** section 只含一个 key
- **WHEN** 调用 `Delete("section", "key", false)`
- **THEN** `SectionExists("section")` MUST 返回 true 且 `GetSectionSize("section")` MUST 返回 0

Trace: `SimpleIni.h:Delete`, `tests/ts-deletion.cpp:TestDeletion.TestDeleteKeyKeepEmpty`

### Requirement: DeleteValue 按值删除条目
系统 MUST 在多键模式下删除指定 section/key 的特定值条目。不存在的键、section 或值 MUST 返回 false。

#### Scenario: 删除指定值
- **GIVEN** 多键模式启用的数据 `[section]\nkey=v1\nkey=v2\nkey=v3`
- **WHEN** 调用 `DeleteValue("section", "key", "v2")`
- **THEN** MUST 返回 true，且 `GetAllValues` 返回值中不包含 "v2"

Trace: `SimpleIni.h:DeleteValue`, `tests/ts-deletion.cpp:TestDeletion.TestDeleteValueMultikey`

### Requirement: GetConverter 获取转换器
系统 MUST 返回一个 `Converter` 对象，用于将调用方文本转换为当前存储编码格式（UTF-8 或 MBCS）。

#### Scenario: 获取并使用转换器
- **GIVEN** 已配置存储格式的实例
- **WHEN** 调用 `GetConverter()`
- **THEN** MUST 返回可用的 `Converter` 实例，其 `ConvertToStore()` 和 `Data()` 方法可正常工作

Trace: `SimpleIni.h:GetConverter`

### Requirement: Entry 数据结构
系统 MUST 使用 `Entry` 结构体表示 INI 条目。`pItem` 指向名称，`pComment` 指向注释，`nOrder` 记录加载顺序。`KeyOrder` MUST 按字符字典序排列；`LoadOrder` MUST 优先按 `nOrder` 再按字典序排列。返回的指针在 `Reset()` 或析构后 MUST NOT 被使用。

#### Scenario: Entry 指针生命周期
- **GIVEN** 已加载 INI 数据的实例
- **WHEN** 调用 `GetAllSections` 获得 Entry 列表
- **THEN** Entry 的 `pItem` 和 `pComment` 指针指向实例内部存储

Trace: `SimpleIni.h:Entry`, `SimpleIni.h:Entry::KeyOrder`, `SimpleIni.h:Entry::LoadOrder`

### Requirement: OutputWriter 输出抽象
系统 MUST 支持通过 `OutputWriter` 抽象基类输出 INI 数据。`OutputWriter::Write(const char*)` 为纯虚方法，由子类实现具体输出目标。

#### Scenario: 自定义输出
- **GIVEN** `OutputWriter` 的子类实例
- **WHEN** 调用 `Save(writer)`
- **THEN** `writer.Write()` MUST 被调用至少一次，传入 INI 格式文本片段

Trace: `SimpleIni.h:OutputWriter`

### Requirement: Converter 字符编码转换
系统 MUST 提供 `Converter` 类用于调用方文本与存储格式之间的编码转换。`ConvertToStore()` 将输入的 SI_CHAR* 转换为 char* 存储格式，`Data()` 返回转换后的数据指针。

#### Scenario: 编码转换
- **GIVEN** 存储格式为 UTF-8 的实例
- **WHEN** 调用 `converter.ConvertToStore(text)`
- **THEN** MUST 返回 true，且 `converter.Data()` MUST 返回有效的 UTF-8 编码数据

Trace: `SimpleIni.h:Converter`

### Requirement: SI_GenericCase 大小写敏感比较
系统 MUST 提供 ASCII 大小写敏感的字符串比较器，按字符数值顺序比较。

#### Scenario: 大小写敏感
- **GIVEN** 字符串 "ABC" 和 "abc"
- **WHEN** 使用 `SI_GenericCase` 的 `operator()`
- **THEN** "ABC" MUST 排在 "abc" 之前

Trace: `SimpleIni.h:SI_GenericCase`

### Requirement: SI_GenericNoCase 大小写不敏感比较
系统 MUST 提供 ASCII 大小写不敏感的字符串比较器，将 'A'-'Z' 映射到 'a'-'z' 后比较差异。此比较器 MUST NOT 用于 MBCS 多字节字符集的文本比较。

#### Scenario: 大小写不敏感
- **GIVEN** 字符串 "Section"、"SECTION" 和 "section"
- **WHEN** 使用 `SI_GenericNoCase` 比较
- **THEN** 三者 MUST 被认为是相等的

Trace: `SimpleIni.h:SI_GenericNoCase`, `tests/ts-casesensitivity.cpp:TestCaseInsensitive.TestSectionCaseInsensitive`, `tests/ts-casesensitivity.cpp:TestCaseInsensitive.TestKeyCaseInsensitive`

### Requirement: SI_ConvertA 无操作字符转换
系统 MUST 提供不进行任何实际编码转换的转换器。`SizeFromStore`、`ConvertFromStore`、`SizeToStore`、`ConvertToStore` MUST 通过 memcpy 直接复制数据，在缓冲区足够时 MUST 成功。

#### Scenario: 无操作复制
- **GIVEN** char 类型数据
- **WHEN** 调用 `ConvertFromStore` 输出缓冲区足够
- **THEN** 数据 MUST 被直接复制而不进行编码转换

Trace: `SimpleIni.h:SI_ConvertA`

### Requirement: SI_UTF8_SIGNATURE UTF-8 BOM 常量
系统 MUST 将 `SI_UTF8_SIGNATURE` 定义为 UTF-8 BOM 字节序列 `"\xEF\xBB\xBF"`。

#### Scenario: 获取常量值
- **GIVEN** 包含 SimpleIni.h
- **WHEN** 引用 `SI_UTF8_SIGNATURE`
- **THEN** MUST 展开为 `"\xEF\xBB\xBF"`

Trace: `SimpleIni.h:SI_UTF8_SIGNATURE`

### Requirement: CSimpleIniA 预定义类型
系统 MUST 提供 `CSimpleIniA` 作为 `CSimpleIniTempl<char, SI_NoCase<char>, SI_ConvertA<char>>` 的别名。

#### Scenario: 使用预定义类型
- **GIVEN** 标准使用场景
- **WHEN** 声明 `CSimpleIniA ini`
- **THEN** ini MUST 使用 char 字符类型、ASCII 大小写不敏感比较、无编码转换

Trace: `SimpleIni.h:CSimpleIniA`

### Requirement: CSimpleIniCaseA 预定义类型（大小写敏感）
系统 MUST 提供 `CSimpleIniCaseA` 作为 `CSimpleIniTempl<char, SI_Case<char>, SI_ConvertA<char>>` 的别名。

#### Scenario: 大小写敏感实例
- **GIVEN** 需要大小写敏感的场景
- **WHEN** 声明 `CSimpleIniCaseA ini`
- **THEN** 查询 "Section" 和 "section" MUST 视为不同的 section

Trace: `SimpleIni.h:CSimpleIniCaseA`, `tests/ts-casesensitivity.cpp:TestCaseSensitive.TestSectionCaseSensitive`

### Requirement: CSimpleIniW 预定义宽字符类型
系统 MUST 在非 `SI_NO_CONVERSION` 条件下提供 `CSimpleIniW` 作为 `CSimpleIniTempl<wchar_t/UChar, SI_NoCase<>, SI_ConvertW<>>` 的别名。

#### Scenario: 宽字符实例
- **GIVEN** 需要宽字符接口的场景
- **WHEN** 声明 `CSimpleIniW ini`
- **THEN** ini MUST 使用 wchar_t（或 UChar）字符类型、大小写不敏感比较

Trace: `SimpleIni.h:CSimpleIniW`

### Requirement: CSimpleIniCaseW 预定义宽字符类型（大小写敏感）
系统 MUST 在非 `SI_NO_CONVERSION` 条件下提供 `CSimpleIniCaseW` 作为宽字符大小写敏感实例。

#### Scenario: 宽字符大小写敏感实例
- **GIVEN** 需要宽字符且大小写敏感的场景
- **WHEN** 声明 `CSimpleIniCaseW ini`
- **THEN** ini MUST 使用宽字符类型和大小写敏感比较

Trace: `SimpleIni.h:CSimpleIniCaseW`

## Open Questions

| ID | Question | Related Interface | Reason |
| --- | --- | --- | --- |
| Q-001 | `SaveFile` 在写入 UTF-8 BOM 时，哪些平台组合下 `a_bAddSignature` 参数被忽略？ | SaveFile | 源码注释说明非 UTF-8 格式忽略该参数，但缺少跨平台验证测试 |
| Q-002 | `SetUnicode()` 在数据加载后调用时，忽略配置变更的行为是否有专用测试覆盖？ | SetUnicode | 源码仅在 `!m_pData` 时更新，但无专用测试验证该边界 |
| Q-003 | `IsSingleLineQuotedValue` 的精确引号匹配规则是什么？与 `SetQuotes` 的完整交互边界需要进一步确认 | SetQuotes | 该私有方法的实现细节和测试覆盖有限 |
| Q-004 | `SetAllowKeyOnly` 是否与 `SetQuotes` 或其他配置存在互斥/优先级关系？ | SetAllowKeyOnly | 未发现直接测试覆盖该组合场景 |
| Q-005 | `SaveFile` 写入宽字符路径时，在 SI_CONVERT_ICU 条件下路径转换的具体错误处理路径？ | SaveFile | 依赖 ICU 的 UChar 路径转换代码路径，测试覆盖有限 |
