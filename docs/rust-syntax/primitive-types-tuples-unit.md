# Rust 基础类型、元组与单元类型

> **后续定点教学** · [S07 从数字写法恢复值与类型](#lesson-s07)

> **自学导航**：先备——能读 let 与类型标注。<br>
> **首读与速查**：按 §1～5 阅读；Copy 先认识，之后结合所有权复习。<br>
> **可观察目标**：区分数值类型、元组、单元值并验证溢出处理。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#numbers) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1 周；第 5 周补充元组类型标注。  
> 解决的问题：读懂 LogLens 中的布尔值、计数、时间戳、退出结果和组合值。

## 1. `bool`

```rust
let ignore_case: bool = true;
```

`bool` 只有 `true` 和 `false`。它实现了 `Copy`，按值传参会复制这个很小的值，不会让原变量失效：

```rust
fn enabled(value: bool) -> bool {
    value
}
```

`bool::default()` 是 `false`，所以 `Option<bool>::unwrap_or_default()` 在 `None` 时得到 `false`。需要默认 `true` 时应明确写 `unwrap_or(true)`。

## 2. 整数类型与 `usize`

```rust
let timestamp: u64 = 1_700_000_000;
let line_number: usize = index + 1;
```

- `u64`：固定 64 位无符号整数；当前 LogLens 用它表示非负 Unix 秒。
- `usize`：无符号整数，位宽与当前平台指针宽度相同；常用于长度、索引和集合容量。

它们是 Rust 内建类型，不是宏。基础整数类型通常实现 `Copy`。

数字字面量可以用后缀指定类型，用下划线提高可读性：

```rust
let timestamp = 1_700_000_000_u64;
```

### 2.1 数字类型后缀：7_usize

`7_usize` 是数值为 7、类型为 usize 的整数字面量，不是变量名，也不是运行时转换。后缀前的下划线可省略：`7usize` 与 `7_usize` 等价。其他例子有 `7_u64`、`7_i32`。

```rust
let array = [7_usize, 12, 20];
// 也可以把类型约束放在整个绑定上：
let array: [usize; 3] = [7, 12, 20];
```

数组的元素类型必须一致，所以第一种写法中，12 和 20 也会被推断为 usize。没有后缀的整数仍可由上下文确定类型，并非一定是 i32；没有其他约束时才使用默认整数类型。

参考：[Rust Reference：整数字面量](https://doc.rust-lang.org/reference/expressions/literal-expr.html#integer-literal-expressions)。

### 2.2 整数家族与运算边界

有符号整数为 `i8/i16/i32/i64/i128/isize`，无符号整数为 `u8/u16/u32/u64/u128/usize`。`i32` 可表示负数，`u32` 不可以。`isize/usize` 随目标平台指针位宽变化，不宜作为固定宽度文件格式的默认选择。

整数 `/` 向零截断，例如 `5 / 2 == 2`、`-5 / 2 == -2`。不同整数类型通常不能直接相加，先明确转换和范围要求。普通整数运算溢出在默认开发构建中会 panic，默认 release 通常回绕，但检查配置可改变行为，编译期确定的溢出还可能直接报错。不要依赖构建模式决定业务正确性。

```rust
let maximum = u8::MAX; // 255
assert_eq!(maximum.checked_add(1), None); // 无法表示，由调用者处理
assert_eq!(maximum.saturating_add(1), 255); // 钳制到边界
assert_eq!(maximum.wrapping_add(1), 0); // 明确要求回绕
assert_eq!(5_i32 / 2, 2);
```

整数除以零会 panic，不能按“release 自动回绕”理解。输入转换可用 `TryFrom`，见[转换页](method-resolution-and-conversions.md)。

### 2.3 浮点数与字符

`f32`、`f64` 表示浮点数，无其他约束的浮点字面量默认是 `f64`；整数默认是 `i32`。二进制浮点数不能精确表示所有十进制小数，不能假定任意计算后都能用精确相等验证结果。

```rust
let ratio: f64 = 5.0 / 2.0;
assert_eq!(ratio, 2.5); // 这个值恰能精确表示
let delta = (0.1_f64 + 0.2 - 0.3).abs();
assert!(delta < 1e-12); // 此例的容差，不能照搬到所有业务
let ch: char = '中';
assert_eq!(ch.len_utf8(), 3);
```

`char` 占 4 字节，表示一个 Unicode 标量值；它的 UTF-8 编码长度可以是 1～4 字节。`'中'` 与 `"中"` 的类型不同，详见[字符串页](strings-chars-bytes.md)。

## 3. 元组

元组把固定数量、类型可以不同的值组合起来：

```rust
let pair: (u64, &str) = (1_700_000_000, "INFO retry");
```

通过模式解构：

```rust
let (timestamp, remainder) = pair;
```

或通过位置访问：

```rust
let timestamp = pair.0;
let remainder = pair.1;
```

`Option<(&str, &str)>` 不是 Option 的特殊简写，而是：

```text
Option<一个二元组类型>
```

它可以是 `Some((first, second))` 或 `None`。单元素元组需要尾逗号：`(42,)` 是元组，`(42)` 只是带括号的整数表达式。

## 4. 单元类型 `()`

`()` 是一个真实类型，只有一个值，也写作 `()`：

```rust
let unit: () = ();
```

它表达“没有有意义的返回数据”，类似其他语言中的 `void`，但 Rust 仍把它作为类型和值处理：

```rust
fn print_help() -> () {
    println!("help");
}
```

通常省略 `-> ()`。

先用完整函数观察“成功但不返回业务数据”，不依赖项目 AppError：

<!-- standalone-example: unit-result -->

```rust
fn require_nonempty(text: &str) -> Result<(), &'static str> {
    if text.is_empty() {
        return Err("empty");
    }
    Ok(())
}
fn main() {
    assert_eq!(require_nonempty("Ada"), Ok(()));
    assert_eq!(require_nonempty(""), Err("empty"));
}
```

外层 Ok 表示成功，内层 () 是成功分支携带的单元值；它不表示没有执行函数。Result 尚未读过时先只认识这个形状，后续错误处理专题再展开；项目中的 Result<(), AppError> 只是更换错误类型。

对应到 LogLens，成功但没有要返回的数据时常见：

```rust
fn run() -> Result<(), AppError> {
    // ...
    Ok(())
}
```

`Ok(())` 表示成功分支携带单元值。

## 5. 类型标注与推断

```rust
let count = 0;              // 由上下文推断整数类型
let timestamp: u64 = 42;    // 显式标注
let parsed = "42".parse::<u64>();
```

类型标注约束值必须是什么类型，不负责执行转换。字符串转整数仍需调用 `parse`。

## 6. Copy 判断

在 IDE 中可以：

- 跳转到类型定义，查看是否存在 `impl Copy` 或 `#[derive(Copy, Clone)]`；
- 查看函数签名和 rust-analyzer 的类型提示；
- 写一个最小实验：按值赋给新绑定后再使用原绑定，由编译器验证。

常见 Copy 类型包括整数、浮点数、`bool`、`char`、共享引用 `&T`。元素全部为 Copy 的元组、数组由语言和标准库提供 Copy 支持；自定义 struct/enum 则还需显式实现或派生 Copy。`String`、`Vec<T>` 和 `&mut T` 不实现 Copy。

## 7. 官方资料

- [Rust Reference：Types](https://doc.rust-lang.org/reference/types.html)
- [Rust 标准库：Primitive types](https://doc.rust-lang.org/std/#primitives)
- [Rust 标准库：`usize`](https://doc.rust-lang.org/std/primitive.usize.html)

<a id="lesson-s07"></a>

## S07　从数字写法恢复值与类型

> 前期补课 · 原属第 1 周基础类型与文本 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s07)
> 先备与顺序 · 整数后缀 → 进制与字节字面量 → 闭区间索引。验收时，从字节和文本各取一个范围，解释长度与边界。

前缀决定进制，后缀提示类型，数字间下划线便于分组。先把四个整数写成十进制，找出不同的值。

<!-- standalone-example: plan-numbers-radix -->
```rust
fn main() {
    let mask = 0b1111_0000u8;
    assert_eq!(mask, 0xF0);
    assert_eq!(0o360, 240);
    let rate = 1.5e-3_f32;
    assert!((rate - 0.0015).abs() < 1e-6);
}
```

四个整数都表示 240。指数是十的幂，f32 是精度后缀。将权限值 `0o755` 写成十进制，说明为什么它和 755 不相等。

[官方参考](https://doc.rust-lang.org/reference/tokens.html)。

同课配套阅读 · [一个字节和一段字节](strings-chars-bytes.md#lesson-s07)、[终点是否属于切片](sequential-collections.md#lesson-s07)
