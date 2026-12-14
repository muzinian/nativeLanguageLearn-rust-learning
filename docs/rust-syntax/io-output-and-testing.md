# 文本输出与可测试边界

## 1. 目标与先备知识

第7周第2课首读：理解调用者提供输出目标，掌握`std::io::Write`、`&mut impl Write`和`writeln!`的最小用法。

先备：trait约束、可变借用、Vec<u8>、Result与尾表达式。首个交付物是能向内存缓冲区写入一行文本并断言其字节内容的独立实验；本页介绍不代表学习者已完成实现。

## 2. 为什么由调用者选择输出目标

固定使用println!会把输出绑定到标准输出。扫描函数不应通过“是否处于测试环境”选择行为；调用者可以在正常运行时提供标准输出，在测试时提供内存缓冲区。

这里分开的是“输出什么”与“写到哪里”。本阶段扫描流程仍组织匹配原文和统计文本，只是不再决定目的地。不需要同时引入多种格式、自定义输出框架或全量收集记录。

## 3. 最小接口与语法

`std::io::Write`是标准库的trait，描述向目标写入字节的能力。Vec<u8>实现该trait，写入会向集合追加字节；文件与标准输出也有相应实现。不是每种Vec<T>都能作为这个字节输出目标。

```rust,ignore
fn write_line(output: &mut impl Write, text: &str) -> std::io::Result<()>
```

上面仅为签名示意：

- `impl Write`表示某个实现Write的具体类型，与此前`impl Filter`同类。
- `&mut`表示可变借用输出目标，调用者仍拥有目标；写入会改变目标状态。
- `text: &str`只借看文本，不取得其所有权。
- `std::io::Result<()>`是`Result<(), std::io::Error>`的类型别名，不是新的Result类型。

`writeln!(output, "{text}")`的第一个参数是输出目标，后面是格式字符串与格式化参数；它写入文本并追加`\n`。在这里返回`std::io::Result<()>`，应由调用者处理或继续传播写入错误。

与println!不同，writeln!显式指定目标。它也能配合其他写入trait，但本课只讨论std::io::Write，不混入std::fmt::Write的不同错误类型。

## 4. 独立可运行示例

<!-- standalone-example: write-line-to-owned-byte-buffer -->
```rust
use std::io::Write;

fn write_line(output: &mut impl Write, text: &str) -> std::io::Result<()> {
    writeln!(output, "{text}")
}

fn main() {
    let mut buffer: Vec<u8> = Vec::new();
    write_line(&mut buffer, "retry").expect("write should succeed");
    assert_eq!(buffer, b"retry\n");
}
```

函数尾部没有分号，直接把writeln!的Result交给调用者。示例中的expect仅用于这个验证实验；生产扫描函数的写入失败应传播，后续再接入AppError。

buffer的所有者始终是main中的绑定，函数只在调用期间借用它。返回后可以检查内容，也可以再次可变借用它进行追加写入，不需要clone。

## 5. 复习与当前验收边界

先预测，再运行：

1. 连续调用write_line写入retry、failed后，缓冲区保存什么字节？文本会覆盖还是追加？
2. 为什么参数使用&mut impl Write，而不是取得输出目标的所有权？

<details>
<summary>核对</summary>

内容是`b"retry\nfailed\n"`；Vec<u8>的Write实现追加字节。可变借用允许写入，又保留调用者后续读取、重复使用输出目标的能力。

</details>

LogLens下一步应用：替换原有正常输出的位置，维持原文、统计格式和过滤行为，再用内存输出断言完整文本。自定义错误转换、失败写入器与库入口按课程顺序介绍，不在本页预先要求实现。

## 6. 接入扫描：输出目标与失败传播

调用者选择目的地。CLI的薄包装函数可以用`let mut output = std::io::stdout();`创建标准输出句柄，再以`&mut output`传给扫描实现；测试则创建Vec<u8>。stdout()返回Stdout值，实现Write，并不是创建一个新的终端窗口。扫描实现不判断是否处于测试环境。

签名片段中的`output: &mut impl Write`与示例write_line相同；将该参数追加到scan_log_with_limit，保持过滤和数量上限逻辑不变。引入`use std::io::Write`，使写入trait的方法可用于writeln!。

扫描目前返回Result<(), AppError>，写入返回Result<(), std::io::Error>。尚未实现自动错误转换时，需要先用map_err将错误包装成AppError::WriteOutput，再用?提前返回。以下是项目上下文片段，不是独立程序：

```rust
writeln!(output, "{text}")
    .map_err(|source| AppError::WriteOutput { source })?;
```

WriteOutput变体携带`source: std::io::Error`，保留底层原因。每处正常输出（原始行、匹配总数、等级统计）都必须处理写入结果，不能只处理日志行而遗漏统计行。

后续在 [S03](option-result-control-flow.md#lesson-s03) 比较显式上下文与错误转换，在 [S04](crates-modules-paths-visibility.md#lesson-s04) 划分库和 CLI。第一次返回给扫描层的写入错误立即终止扫描，返回WriteOutput；外层向标准错误报告，并约定退出码4表示输出错误。原有1读取错误、2用法错误、3解析错误不变；帮助文本与相应断言同步补充4。只改扫描正常输出，帮助本身的输出边界后续与库入口一起处理。

停止不是因为能证明所有后续写入必然失败，而是本次输出已不完整，程序没有承诺重试或继续处理。失败前写出的内容不会自动回滚；单次写入也可能在返回错误前已产生部分输出。成功写入目标不等同于所有外部接收者已处理完毕，缓冲与刷新边界后续按实际目标说明。

测试先覆盖原有四场景，并增加完整字节断言。故意失败的输出目标需要先学习Write实现的必要方法，下一步再介绍，不要求现在猜测实现。

## 7. 测试专用输出类型：可重复地制造写入错误

Vec<u8>适合验证正常输出；不要依赖磁盘写满或终端断开来验证错误路径。测试可以提供自定义Write实现，让写入按规则返回错误，扫描函数本身不需要增加测试分支。

首次语法：`struct FailingWriter;`声明一个没有字段的单元结构体，类型仍是用户定义的FailingWriter，不是单元类型()。创建值写`let mut output = FailingWriter;`，这里不需要new或括号。它不保存数据，只提供行为；放在现有cfg(test)模块中，不进入正常程序构建。

实现Write必须提供以下两个方法。下面仅列trait方法签名，不是完整实现：

```rust,ignore
fn write(&mut self, buf: &[u8]) -> std::io::Result<usize>;
fn flush(&mut self) -> std::io::Result<()>;
```

- write的buf是本次待写入的字节切片。Ok(n)表示成功接收n个字节，不表示行数；Err(error)表示本次write失败。一般实现允许部分写入；本练习的失败类型不接收字节。
- flush用于把内部缓冲的数据向下层输出。没有缓冲的测试类型可以返回Ok(())；这不代表磁盘持久化保证，也不表示可以省略必需方法。
- write_fmt等方法已有默认实现，当前无需重写。若尚不清楚为何可以只实现部分方法，先读[默认方法最小模型](traits-implementations-dispatch.md#default-methods)，不把它当作已知前提。writeln!使用格式化写入能力，默认路径最终调用write；一次writeln!不保证恰好对应一次write调用。
- impl Write for FailingWriter内的方法不加pub，签名服从trait约定；如果不使用buf，参数名可以改为_buf，含义是显式不使用。

使用`std::io::Error::other("simulated write failure")`可创建携带错误消息、类别为Other的I/O错误值；它本身不抛异常、不退出函数。方法返回时要用Err包装。other在Rust 1.74稳定，当前工具链可用。

当前指导练习只要求实现测试类型与两个场景：

1. 第一条匹配行写入失败：使用limit-parse-error-before-2.log、retry、Some(2)。应收到WriteOutput而不是后面非法行的ParseLine。
2. 统计输出失败：使用已存在的limit-0.log、retry、Some(0)。不解析日志行，但仍会尝试写零值统计，应收到WriteOutput。

两项都检查source仍包含测试错误消息。不用panic!制造失败，否则验证的是崩溃而不是Result传播。本轮不要求统计write调用次数，也不把这两项测试声称为全部中途写入/flush故障的覆盖。

## 8. 官方资料

- [std::io::Write](https://doc.rust-lang.org/std/io/trait.Write.html)
- [writeln!](https://doc.rust-lang.org/std/macro.writeln.html)
- [std::io::Result](https://doc.rust-lang.org/std/io/type.Result.html)
- [std::io::stdout](https://doc.rust-lang.org/std/io/fn.stdout.html)
- [std::io::Error::other](https://doc.rust-lang.org/std/io/struct.Error.html#method.other)
