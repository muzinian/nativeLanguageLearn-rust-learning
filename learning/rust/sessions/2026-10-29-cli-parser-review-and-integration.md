# CLI 纯解析复查与接入任务：2026-10-29

## 单元与目标

第 6 周第 1 课／槽位 26，物理分支仍为 `rust-learning-week-05`。这是同一课的下一步，不增加课时、不重做已完成内容。模式为指导练习，核心代码仍由学习者实现。

本步目标：让真实程序通过 `CliOptions::parse` 获取请求，`run` 只执行帮助、配置加载、过滤器构造和扫描，不再重复解析参数。交付物为接入后的入口代码、两项配置契约的集成回归和通过的质量门禁。

前置语法 `match`、`map_err`、`?`、结构体字段和 `Option` 已介绍并使用，本步不引入新语法或 CLI 框架。

## 本次审查证据

- `loglens/src/cli.rs` 的帮助、位置参数、五类 flags、逐项合法性和最终时间范围校验符合已确认契约。
- 22 个 CLI 单元测试包括参数顺序、重复有效选项最后取胜，以及 `--level DEBUG --level INFO` 不能掩盖前一个非法值。
- `test_end_lt_begin` 与 `end=100、begin=200` 输入一致，上次命名问题已解决。
- 实现风格／职责边界与需求逻辑复核未发现阻断继续接入的缺陷；不再新增纯解析测试要求。

| 本次执行 | 结果 |
| --- | --- |
| `cargo fmt --check` | 未通过，帮助测试附近存在空格与空行差异 |
| `cargo check --offline` | 成功；6 个 dead_code 警告 |
| `cargo test --offline --all-targets` | 98 个主程序单元测试（含 22 个 CLI 测试）＋29 个集成测试＋15 个 example 测试，共 142 个通过，0 失败 |
| `cargo clippy --offline -- -D warnings` | 未通过，仅上述 6 个 dead_code 诊断 |

未使用诊断来自新解析器尚未被生产 `run` 调用。不能用抑制属性代替接入；旧入口的集成测试通过也不能证明新入口已完成。

## 接入步骤与边界

以下行号基于本次检查快照，修改后会变化：`loglens/src/main.rs` 的 `run` 从第 55 行开始，旧参数解析位于第 60～147 行，旧时间辅助函数从第 236 行开始。

1. 保留获取 `args` 与跳过程序名；把剩余迭代器交给 `CliOptions::parse`，只解析一次。
2. 用已学过的 `map_err` 将 `CliError.message` 放入 `AppError::Usage`，再用 `?` 传播。纯解析模块不依赖 `AppError`。
3. 匹配 `CliAction`：`Help` 在外层打印帮助并成功返回；`Run(options)` 提供后续执行所需数据。
4. 仅当 `options.config_path` 有值时加载那个配置文件。配置内容与读取错误保持原来的 `AppError` 映射；没有配置文件时保留 `None`，继续以默认值 < 文件 < CLI 决议大小写。
5. 用解析后的等级与时间构造过滤器，复用现有组合与 `scan_log`。`TimeRangeFilter::new` 自身的不变量保护继续保留，不用 `unwrap` 掩盖构造失败。
6. 移除旧的参数遍历、旧 `main.rs::parse_time` 及失去用途的导入。`main` 的退出码处理、`scan_log` 与日志解析器不需要修改。

这一步不要求同时引入其他结构体、抽象层、配置来源或参数格式。格式问题随本步执行 `cargo fmt` 收尾。

## 两处错误文案衔接

当前新旧实现含义一致，但文案不同。现有集成测试精确比较 stderr，接入后会直接观察到差异：

| 场景 | 原程序／集成测试 | 新纯解析器 |
| --- | --- | --- |
| `--config` 缺值 | `pls input config file path` | `pls input config path` |
| `--level DEBUG` | `unknown level DEBUG` | `unknown level: DEBUG` |

本次以重构为目标，建议保留原程序文案：调整新解析器及对应单元测试，不为了通过测试而随意放宽旧集成断言。若主动改进文案，应明确记录该行为变化并同步测试，而不是误认为完全无变化。

## 集成验收

在 `loglens` 目录运行下列命令，并在现有 `tests/cli.rs` 中增加对应真实进程测试。继续用既有测试验证过滤、帮助、时间范围、错误上下文与退出码，不重复建项目。

| 场景 | 命令追加在 `cargo run --` 后 | 预期 |
| --- | --- | --- |
| 用法错误优先于配置 I/O | `fixtures/filter.log retry --config fixtures/missing.conf --bad` | 退出码 2；stderr 包含 `unknown flag: --bad`；stdout 为空 |
| 仅读取最后一个配置路径 | `fixtures/filter.log RETRY --config fixtures/missing.conf --config fixtures/config-ignore-case-true.conf` | 退出码 0；原样输出两条匹配行及原有统计；stderr 为空 |

仓库当前无 `fixtures/missing.conf`；不要为此创建文件。测试用 `Command` 直接启动二进制，参数逐个传递，stderr 不包含 Cargo 自己的构建输出。

以上两项不是新增产品需求，而是 2026-10-22 已获学习者确认的契约。完整收尾需 `cargo fmt --check`、`cargo check`、`cargo test --all-targets`、`cargo clippy --all-targets -- -D warnings` 全部通过。

## 学习记录与下一步

- 纯解析能力记为“指导下完成”，不由测试数量推断独立掌握或迁移能力。
- 已修正：范围错误测试名称；逐项合法性与最后有效值覆盖的区别已有实现和测试证据。
- 剩余验证：从纯解析到实际运行的职责衔接、配置错误优先级和覆盖行为；尚未观察到新的机制薄弱点，不另增复习题。
- 本次只更新学习记录，未修改练习源码、未提交或推送。
- 下一步由学习者接入 `run`，再走读与执行门禁；完成这一课后按既有计划进入集合专题。
