# Modern C++ Resources

## Knowledge

- [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines)
  现代 C++ 资源安全、接口和并发设计准则。用于核对 RAII、所有权、生命周期和接口设计。
- [cppreference: C++ language](https://en.cppreference.com/w/cpp/language.html)
  高质量语言与标准库参考。用于查询 C++17/C++20 特性、feature-test macro 和标准库行为。
- [CMake: Compile Features](https://cmake.org/cmake/help/latest/manual/cmake-compile-features.7.html)
  CMake 官方编译特性文档。用于 target 级标准声明和工具链能力判断。
- [CMake: Presets](https://cmake.org/cmake/help/latest/manual/cmake-presets.7.html)
  CMake 官方 Preset 文档。用于管理不同编译器、标准、构建类型和 Sanitizer 配置。
- [Ninja Manual](https://ninja-build.org/manual.html)
  Ninja 官方手册。用于理解依赖图、增量构建、并行执行、头文件依赖与构建诊断工具；不把开发路线提案当作稳定功能。
- [CMake: Ninja Generator](https://cmake.org/cmake/help/latest/generator/Ninja.html)
  用于核对 CMake 生成 Ninja 构建文件的职责与支持范围。
- [CMake: Ninja Multi-Config](https://cmake.org/cmake/help/latest/generator/Ninja%20Multi-Config.html)
  用于区分单配置与多配置的选择方式；作为后续配置管理对照，不在第一课展开复杂跨配置规则。
- [CMake: Build a Project](https://cmake.org/cmake/help/latest/manual/cmake.1.html#build-a-project)
  用于核对统一构建入口、目标选择、并行度和详细命令输出；教学时按实际安装版本选取可用选项。
- [GCC: C++ Standards Support](https://gcc.gnu.org/projects/cxx-status.html)
  GCC 官方标准支持矩阵。用于核对 C++17/C++20 编译能力和版本差异。
- [Clang: C++ Programming Language Status](https://clang.llvm.org/cxx_status.html)
  Clang 官方标准支持矩阵。用于跨编译器实验和最低版本判断。
- [Microsoft: C++ Language Conformance](https://learn.microsoft.com/en-us/cpp/overview/visual-cpp-language-conformance)
  MSVC 官方一致性表。用于 MSVC、`_MSVC_LANG`、`/std:` 和工具链差异教学。

## Wisdom (Communities)

- [Standard C++](https://isocpp.org/)
  标准委员会动态、调查和社区文章入口。用于观察标准落地与行业讨论。
- [C++ Questions on Stack Overflow](https://stackoverflow.com/questions/tagged/c%2b%2b)
  适合检索可复现的具体工程问题；使用时优先选择有标准引用和可运行示例的高质量回答。

## Gaps

- 学生尚未表明具体操作系统、主编译器、IDE 和每周可投入时间；首次诊断后补充针对性资源。
