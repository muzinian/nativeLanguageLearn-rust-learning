# 读懂 unsafe 和 FFI 的边界

先学引用、Drop、Send 与 Sync。按 S23、S24 顺序识读调用点，底层实现保留给高阶 D 与 E。

[语法索引](README.md) · [首读路线](getting-started.md)

<a id="lesson-s23"></a>

## S23　从裸指针到安全契约

> 后续新课 · 原属 15.4 依赖审核，前置读码 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s23)
> 先备与顺序 · S05、S15 → 原始指针、unsafe 块与实现契约。验收时，在受控示例标出责任主体，识别需要另查的不变量。

`*const T` 和 `*mut T` 是裸指针类型。`&raw const place` 与 `&raw mut place` 形成裸指针，形成指针本身不能证明以后可以解引用。先标出下面哪些语句需要 unsafe。

<!-- standalone-example: plan-raw-address -->
```rust
fn main() {
    let mut n = 7_u32;
    let read: *const u32 = &raw const n;
    let write: *mut u32 = &raw mut n;
    assert_eq!(read, write as *const u32);
    // SAFETY: n 仍在作用域内，地址对齐、值已初始化，此处没有并发写入或冲突借用。
    let copy = unsafe { *read };
    assert_eq!(copy, 7);
}
```

只有读取裸指针处需要 unsafe。`unsafe fn` 给调用者额外前提，函数体内具体不安全操作仍应写显式 unsafe 块。`unsafe trait` 要求实现者履行额外契约，`unsafe impl` 声明实现者承担该责任。安全包装仍需对外保证调用者遵守安全 API 即可。

在 `union` 中字段共享存储，读取前必须确认目标解释有效。`static mut` 是可变的静态项，跨调用别名和同步必须另证。练习只在现有依赖上指出哪些条件由调用方保证、哪些由实现方维护。不要为消除诊断自行声明 Send 或 Sync。

[官方参考](https://doc.rust-lang.org/reference/unsafe-keyword.html)。

<a id="lesson-s24"></a>

## S24　外部符号、布局与 C 字符串

> 后续新课 · 原属 15.4 跨语言边界，前置读码 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s24)
> 先备与顺序 · S07、S23 → 布局、外部块、导出与 C 字符串。验收时，区分导入和导出，列明 ABI、有效期及所有权证据。

ABI 是调用双方约定的二进制接口。2024 版的 `unsafe extern "C" { … }` 引入外部声明，`extern "C" fn` 指定函数调用约定，`#[unsafe(no_mangle)]` 或 `#[unsafe(export_name = "…")]` 涉及符号命名与冲突责任。先找实际定义，再判断是导入还是提供实现。

<!-- standalone-example: plan-abi-read -->
```rust
#[repr(transparent)]
struct Code(u32);
extern "C" fn status() -> u32 { 7 }
fn main() {
    let f: extern "C" fn() -> u32 = status;
    let code = Code(f());
    assert_eq!(code.0, 7);
    let name = c"ok";
    assert_eq!(name.to_bytes_with_nul(), b"ok\0");
    assert_eq!(cr"\n".to_bytes(), br"\n");
}
```

该例只在 Rust 内调用，没有链接外部库。`c"…"` 和 `cr"…"` 是带末尾零字节的 C 字符串字面量，后者保留反斜杠。`repr(transparent)` 在满足字段限制时委托布局和 ABI 给核心字段，`repr(C)` 选择 C 表示，`repr(u8)` 可约束枚举判别值的表示。它们都不能单独证明传入数据、所有权和释放协议正确。练习只核对一组已有声明与文档的约定，深入封装留给高阶 E。参见[类型布局](https://doc.rust-lang.org/reference/type-layout.html)与[字面量](https://doc.rust-lang.org/reference/expressions/literal-expr.html)。

[官方参考](https://doc.rust-lang.org/reference/items/external-blocks.html)。
