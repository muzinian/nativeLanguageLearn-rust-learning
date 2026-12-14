# 基础机制覆盖与先修顺序修订

日期：2026-12-10。模式：工程协作／课程文档维护。
依据：用户要求再次审查遗漏，并授权“按照审查结果，修正内容，满足我们聊到的补齐”。

## 范围与预算

- Rust主计划更新为v1.5；仍为16周、80槽位、每槽位60～120分钟。
- 当前槽位32／第7周第2课；含当前未完课剩49槽位。修正主计划旧“26～80／55槽位”和“CLI当前未完”表述，不改写历史验收。
- 只修改计划、教案、导航、自测与教学准备状态；不编辑LogLens练习，不提交或推送。
- 缺口嵌入原课次并替换同构练习/非核心扩展；材料准备不等于新增必修课，也不是自动判定学习者掌握。

## 审查与处理对应

| 审查项 | 修正 | 后续验收位置 |
| --- | --- | --- |
| 默认方法被先用后讲 | Trait§1.1补必需/默认/覆盖、空impl条件、默认调用契约方法；与Default区别 | 槽位32，继续Error前一个指导变体 |
| 方法实现来源散落 | Trait§2.2连接显式impl、derive、通用实现、默认方法、supertrait和闭包编译器支持 | 槽位32用ToString/source对照，不重考整个闭包专题 |
| 组合与继承混淆 | Struct§5.1补完整委托例子、不自动提升、不自动实现内部trait；与Deref区分 | 复用已有过滤器解释，不增加重构任务 |
| 后续大主题缺少基础落点 | 主计划§5.7明确转换、库公开边界、退出清理、共享指针、原子操作和异步的先讲范围 | 原32～44相关课次，10～16周同样执行开课前检查 |
| 历史状态会误导续课 | 同步state、progress与review-queue，归档已过的槽位26先修触发条件 | 当前恢复先读teaching_preparation，不跳过默认方法验证 |

## 已有证据与未完成项

默认方法曾在Iterator::count文档中解释，但学习者近期明确表示未正式理解该概念；近期仅有教师口头说明。此次归因于先修教学组织缺口，不登记为学生遗忘。组合过滤器、supertrait和闭包已经存在实践/解释记录，不全部重学。

未新增学习者的解释、实现或迁移证据；capabilities保留原状态。教师编写和运行的示例只证明材料的预期行为，不证明教学闭环已经完成。From/Error项目接入、库入口及后续线程等仍待原课验收。

## 资料与验证

机制查证使用[Rust Book的Trait章节](https://doc.rust-lang.org/book/ch10-02-traits.html)、[Rust Reference的Trait定义](https://doc.rust-lang.org/reference/items/traits.html)、[Rust Book的组合与继承讨论](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html)。本次不引入新库或API框架。

本次实际验证：

- `python3 scripts/check-rust-doc-examples.py`：83个标记独立Rust示例（含预期编译失败）、1个单元测试示例、1个完整Cargo集成测试项目全部通过；新增默认方法/空impl/必需方法失败/通用实现/组合5例已纳入。
- `rustdoc --test --edition 2024 docs/rust-syntax/getting-started.md`：2项通过。
- `rustdoc --test --edition 2024 docs/rust-syntax/practice-and-review.md`：19项通过，含新增默认方法自测。
- YAML解析检查：state与review-queue均通过。
- 文本差异空白检查：`git diff --check`通过。

只修改教学文档，没有重跑LogLens应用门禁；独立文档项目测试不代表应用全量测试。学习者已有未提交代码与其他文档修改保留。

## 下次接续

按state.current.next_action先补默认方法，验收一个表面不同的小例后再继续Error。已有证据直接复用，每次只保持一个主要目标；不重做已通过的输出/Display，也不额外布置整章复习。
