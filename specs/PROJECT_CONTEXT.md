# PROJECT_CONTEXT.md

## 项目概述

SimpleIni 是一个跨平台的 C++ INI 风格配置文件读写库。整个库以 header-only 形式实现在单个头文件 `SimpleIni.h` 中。

## Build System

- `CMakeLists.txt`（legacy root）：主构建文件，使用 CMake ≥ 3.14，定义 header-only library target `SimpleIni`
- `tests/CMakeLists.txt`：测试构建文件，依赖 GoogleTest v1.14.0（自动 FetchContent 或系统安装）
- `Makefile`：本地开发便捷封装，调用 CMake 流程

## Language/Standard

- C++17（CXX_STANDARD 17 required，详见 `tests/CMakeLists.txt`）
- CMake 项目声明 `LANGUAGES CXX C`，但实际库代码全部为 C++，仅当 `SI_CONVERT_GENERIC` 启用 UTF-8 转换时涉及内置 inline 实现
- 编译器要求：C++17 兼容编译器

## Compile Conditions

以下预处理宏影响公开接口行为：

| 宏 | 影响 |
|---|---|
| `SI_CONVERT_GENERIC` | 启用内置 UTF-8 转换（不依赖外部 ICU） |
| `SI_NO_CONVERSION` | 禁用所有字符编码转换 |
| `SI_CONVERT_ICU` | 启用 ICU 库转换 |
| `_WIN32` | Windows 平台宽字符接口（wchar_t） |

## Tests

18 个测试源文件（位于 `tests/` 目录），基于 GoogleTest 框架：

- `tests/ts-bugfix.cpp`
- `tests/ts-noconvert.cpp`
- `tests/ts-quotes.cpp`
- `tests/ts-roundtrip.cpp`
- `tests/ts-snippets.cpp`
- `tests/ts-utf8.cpp`
- `tests/ts-numeric.cpp`
- `tests/ts-boolean.cpp`
- `tests/ts-sections.cpp`
- `tests/ts-deletion.cpp`
- `tests/ts-edgecases.cpp`
- `tests/ts-multiline.cpp`
- `tests/ts-casesensitivity.cpp`
- `tests/ts-generic.cpp`
- `tests/ts-utf8-conversion.cpp`
- `tests/ts-regressions.cpp`
- `tests/ts-iostream.cpp`
- `tests/ts-wchar.cpp`（仅 Windows）

测试构建使用 C++17，`-Werror` 级别编译警告。

## GitNexus

- Index status: up-to-date（last indexed 2026-07-01 22:07:17）
- Repository: `/home/simpleini_ws`
- Indexed commit matches HEAD

## GitNexus Impact

Step 1 尚未执行接口级 impact 分析，留待 Step 2+ 的 worker subagent 处理。
