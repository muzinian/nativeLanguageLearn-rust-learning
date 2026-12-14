# 异步函数与 Future

先学闭包、Result、关联类型、对象约束与线程所有权。先读 S16，完成 41 的状态机课后再读 S17。

[语法索引](README.md) · [首读路线](getting-started.md)

<a id="lesson-s16"></a>

## S16　从创建到等待

> 后续新课 · 原属 9.1 异步，前置读码 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s16)
> 先完成 S03 与 S15。依次读异步函数、块、捕获、等待与传播。验收时，指出执行开始点和错误出口，比较两种异步回调。

Future 表示将来可能给出结果的计算。调用异步函数先产生 Future，轮询才推进函数体。`.await` 等到本层完成，未就绪时可以把控制交还给外层。`async move` 按值捕获所用环境。先猜只创建再丢弃时会不会触发断言。

<!-- standalone-example: plan-future-not-run -->
```rust
async fn read(n: u8) -> Result<u8, &'static str> {
    assert!(n > 0);
    Ok(n)
}
fn main() {
    let name = String::from("x");
    let f = async move {
        let n = read(0).await?;
        Ok::<_, &'static str>((name, n))
    };
    drop(f);
}
```

示例正常退出，name 已在创建时移进 Future。块里先得到 Result，再由 `?` 从当前异步块传播错误。`Ok::<_, E>` 给错误类型提供推断依据。[原 41](#lesson-41) 将用一次实际轮询比较成功与错误。再把失败路径改成 panic，判断是否还会得到 Err。`spawn` 交给执行环境独立调度，不能把顺序的两次 await 读成并行。

Rust 1.85 起支持异步闭包。`async |x| …` 的调用产生可借用捕获环境的 Future，`|x| async move { … }` 是普通闭包返回按值捕获的异步块。调用约束会受捕获影响。这里仅核对两者都能产生待执行的计算。

<!-- standalone-example: plan-async-closure-shapes -->
```rust
fn main() {
    let a = async |n: u8| n + 1;
    let b = |n: u8| async move { n + 1 };
    drop(a(1));
    drop(b(1));
}
```

为日志请求标注等待时仍需保留的状态。进入取消课再区分丢弃当前 Future、放弃等待已生成的任务和停止阻塞工作。参见[闭包类型](https://doc.rust-lang.org/reference/types/closure.html)。

[官方参考](https://doc.rust-lang.org/reference/expressions/await-expr.html)。

<a id="lesson-41"></a>

## 41　从状态机到一次轮询

先把 Future 理解为可以分步推进的值。执行环境调用一次 `poll`，得到 `Ready(output)` 就完成了。如果返回 `Pending`，要由唤醒机制通知执行环境何时值得再试。暂停期间仍要用到的数据会保存在 Future 中。这也是检查借用和跨线程移动时要找的状态。

先讨论为什么有的 Future 一旦开始执行就不能任意搬动。指向自身内部数据的引用可能依赖原有地址。`Pin` 对被指向值提供与移动相关的约束，`Unpin` 的类型可在此约束下安全移动。读 `poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>` 时，先找显式接收者和关联输出，再分辨提供唤醒信息的上下文、待唤醒的 Pending 与携带结果的 Ready。此处只要能读签名。

下面只选第一次轮询就能结束的输入。`Box::pin` 提供固定位置的拥有型包装，`as_mut()` 给出轮询需要的接收者。`Waker::noop()` 不做唤醒工作，在这里仅用于构造上下文。预测两次轮询的外层变体和里面的 Result。

<!-- standalone-example: plan-ready-error-path -->
```rust
use std::future::Future;
use std::task::{Context, Poll, Waker};

async fn checked(n: u8) -> Result<u8, &'static str> {
    if n == 0 { Err("zero") } else { Ok(n) }
}
async fn half(n: u8) -> Result<u8, &'static str> {
    let value = checked(n).await?;
    Ok(value / 2)
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut good = Box::pin(half(8));
    let mut bad = Box::pin(half(0));
    assert_eq!(good.as_mut().poll(&mut cx), Poll::Ready(Ok(4)));
    assert_eq!(bad.as_mut().poll(&mut cx), Poll::Ready(Err("zero")));
}
```

两个不同的计算各推进一次。第二个也已完成，问号把错误从 `half` 返回。不要把这个小实验改成不断空转的轮询循环，实际等待 I/O 应使用执行环境提供的唤醒机制。参考 [Waker](https://doc.rust-lang.org/std/task/struct.Waker.html) 和 [Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)。

<a id="lesson-s17"></a>

## S17　接收者和异步契约

> 后续新课 · 原属 9.1～9.3 接口，框架前置 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s17)
> 先备与顺序 · 41 讲 Pin 最小模型 → 接收者、异步 trait、属性宏。验收时，沿入口追到处理器，标出生成接口与真实函数体。

**S17 的接口对照。** `self: Box<Self>` 按值取得 Box。先判断哪次调用消费对象。

<!-- standalone-example: plan-boxed-receiver-async -->
```rust
struct Job(u8);
impl Job {
    fn finish(self: Box<Self>) -> u8 { self.0 }
}
trait Query { async fn count(&self) -> u8; }
impl Query for Job {
    async fn count(&self) -> u8 { self.0 }
}
fn main() {
    let job = Box::new(Job(3));
    let future = job.count();
    drop(future);
    assert_eq!(job.finish(), 3);
}
```

`count` 借用，`finish` 消费。含可调用异步方法的这一 trait 不能直接用作 `dyn Query`。练习标出处理器参数解构的位置、生成 Future 的位置和实际等待的位置。后续高阶 B 才实现轮询。

[官方参考](https://doc.rust-lang.org/std/future/trait.Future.html)。

同课配套阅读 · [路径宏与属性宏](macros-attributes-testing.md#lesson-s17)
