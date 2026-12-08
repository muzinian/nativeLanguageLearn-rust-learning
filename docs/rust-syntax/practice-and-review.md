# Rust 基础复习：先预测，再验证

配套[阅读路线](getting-started.md)。每个主题先独立回答两问，再打开解析；代码块相互独立，正常片段可放进练习工程的 `main`，完整程序则直接使用。这里只使用独立小例子，不填写 LogLens 当前核心练习。

建议每次选 2～3 个薄弱主题。记录日期、预测、实验结果及修正理由；隔几天换一个输入或业务情境再测。日期间隔是复习建议，不是个人掌握证据。

<a id="values"></a>
## 1. 绑定、类型与表达式

1. 先预测：字符串绑定被新的整数绑定遮蔽后，旧变量自身改变类型了吗？
2. 块尾表达式与加分号的表达式，对块结果类型有何影响？

<details>
<summary>解析、预测对照与变式</summary>

```rust
let x = "7";
let x: i32 = x.parse().unwrap();
let y = { let n = x * 2; n + 1 };
let unit = { x + 1; };
assert_eq!(x, 7);
assert_eq!(y, 15);
assert_eq!(unit, ());
```

新 `let` 遮蔽旧绑定，旧变量没有变类型。`y` 是 15，`unit` 是 `()`；给 `n + 1` 加分号后 `y` 为 `()`，无法与整数 15 比较。`unwrap` 在这里依赖已知合法字面量，不能直接套到用户输入。

变式：把第二个 `let` 改成 `x = 7`，说明不可变绑定与类型不匹配是两件事。复习[绑定与表达式](bindings-expressions-control-flow.md)。

</details>

<a id="numbers"></a>
## 2. 数字、元组与边界

1. `5 / 2`、`5.0 / 2.0`、`(5,)` 的结果或类型有什么不同？
2. 为什么不能用 `as u8` 验证 300 是否能放入一个字节？

<details>
<summary>解析与实验</summary>

整数除法向零截断，浮点除法保留可表示的小数；`(5,)` 是单元素元组。窄化 `as` 转换会丢弃高位，不报告范围错误；`try_from` 才能表达这里的失败。

```rust
assert_eq!(5 / 2, 2);
assert_eq!(5.0 / 2.0, 2.5);
let single: (i32,) = (5,);
assert_eq!(single.0, 5);
assert_eq!(300_u16 as u8, 44);
assert!(u8::try_from(300_u16).is_err());
assert_eq!(u8::MAX.checked_add(1), None);
```

变式：为允许负温度的整数数据选类型，再解释为什么 `usize` 不适合。复习[基础类型](primitive-types-tuples-unit.md)。

</details>

<a id="flow"></a>
## 3. 循环与返回边界

1. 遍历 1..=5，跳过 2、遇到 5 就退出，其余相加，结果为多少？范围包含 5 吗？
2. `break` 与 `return` 分别结束什么范围？

<details>
<summary>解析、实验与变式</summary>

```rust
fn total_before_five() -> i32 {
    let mut total = 0;
    for n in 1..=5 {
        if n == 2 { continue; }
        if n == 5 { break; }
        total += n;
    }
    total
}
assert_eq!(total_before_five(), 8);
```

范围包含 5，但遇到 5 时先退出，没有累加它。结果为 `1 + 3 + 4 = 8`。`return total;` 结束整个函数；裸 `return;` 与返回类型 `i32` 不符。

变式：用 `loop` 配合 `break value` 实现“找到首个符合条件的数后返回循环结果”，再解释为什么不能把该带值 break 直接放进 for。复习[控制流](bindings-expressions-control-flow.md)。

</details>

<a id="ownership"></a>
## 4. 移动、借用与 NLL

1. 下例为何不能编译？预留更大容量能否改变借用规则？
2. 不克隆文本，怎样调整使用顺序使它合法？

```rust,compile_fail,E0502
let mut text = String::with_capacity(100);
text.push_str("cat");
let view = &text;
text.push_str("s");
println!("{view}");
```

<details>
<summary>解析与成功对照</summary>

`push_str` 需要可变借用，`view` 的共享借用还要用于后面的打印。容量不是该方法的借用契约。先完成最后一次共享读取，再修改即可：

```rust
let mut text = String::from("cat");
let view = &text;
assert_eq!(view, "cat");
text.push_str("s");
assert_eq!(text, "cats");
```

变式：将 String 换成 Vec，保留元素引用后追加数据，再解释结果。复习[所有权](../rust-ownership-borrowing-lesson.md) §4～6。

</details>

<a id="strings"></a>
## 5. 文本、字符与字节

1. `"中a"` 的字节数与 Unicode 标量值数分别是多少？
2. `get(0..1)`、`&text[0..1]`、`text[0]` 失败的阶段相同吗？

<details>
<summary>解析与实验</summary>

分别为 4 和 2。`get` 返回 None，范围索引可能在运行时 panic，整数索引则不满足字符串索引规则、无法编译。

```rust
let text = "中a";
assert_eq!(text.len(), 4);
assert_eq!(text.chars().count(), 2);
assert_eq!(text.get(0..1), None);
assert_eq!(text.get(0..3), Some("中"));
```

```rust,compile_fail,E0277
let text = "中a";
let first = text[0];
```

变式：用组合重音文本解释为什么标量值数量仍不一定是视觉字符数量。复习[字符串](strings-chars-bytes.md)。

</details>

<a id="models"></a>
## 6. 结构体、枚举、方法与派生

1. 区分 `new`、`name`、`rename`、`into_name` 的接收者及调用方式。
2. `match &action` 中的 `person` 是什么类型？派生 Debug 是否让 Person 变成 Copy？

```rust
#[derive(Debug, PartialEq)]
struct Person { name: String }
impl Person {
    fn new(name: String) -> Self { Self { name } }
    fn name(&self) -> &str { &self.name }
    fn rename(&mut self, name: String) { self.name = name; }
    fn into_name(self) -> String { self.name }
}
enum Action { Show(Person), Quit }

let mut person = Person::new(String::from("Ada"));
assert_eq!(person.name(), "Ada");
person.rename(String::from("Lin"));
let action = Action::Show(person);
match &action {
    Action::Show(person) => assert_eq!(person.name(), "Lin"),
    Action::Quit => {}
}
if let Action::Show(person) = action {
    assert_eq!(person.into_name(), "Lin");
}
let _quit = Action::Quit;
```

<details>
<summary>解析与变式</summary>

`new` 没有接收者，用 `Person::new`；另三个依次共享借用、可变借用、按值消费。`match &action` 得到 `&Person`；最后按值匹配取得 Person。`Debug` 只提供调试格式化，不生成 Copy；String 字段也不允许 Person 派生 Copy。

变式：为拥有 `Vec<i32>` 的类型设计查询、追加、取走全部数据三个签名。复习[结构体](structs-enums-impl.md)、[函数](functions-methods-closures.md)、[派生 trait](common-derived-traits.md)。

</details>

<a id="patterns"></a>
## 7. 模式与作用域

1. `Some(text)` 在表达式和模式中各做什么？
2. 下例 `whole` 与 `text` 的类型分别是什么，原值何时仍可用？

```rust
let value = Some(String::from("ready"));
if let Some(text) = &value {
    assert_eq!(text, "ready");
}
match value {
    whole @ Some(_) => assert_eq!(whole.as_deref(), Some("ready")),
    None => {}
}
```

3. item为`&Option<String>`时，`match item`的`Some(text)`中text是什么类型？换成`match *item`、模式不变，会有什么差别？分支返回bool与text为引用是否矛盾？
4. `let view = &text;`和`let ref view = text;`对普通String变量的效果有什么区别？分别指出哪部分是模式、类型或表达式；`let`初始化与后续重新赋值有何区别？
5. 对`&Result<(String, usize), ()>`使用`Ok(a)`时，a是什么类型？外面已有同名a且类型为`(&String, &usize)`，会改变答案吗？
6. filter的判断闭包能否移走String字段？为什么外层for却可以取得拥有所有权的元素？

<details>
<summary>解析与变式</summary>

表达式构造 Some 值；模式检查变体并绑定字段。`text: &String`，只是借用；`whole: Option<String>`，取得完整拥有值。第二段会移动该值，之后不能继续使用 value。`as_deref()` 在此把借用的 String 内容作为 `Option<&str>` 供比较，不克隆文本。

第3题：直接匹配共享引用时text为&String；显式解引用后用原模式会尝试移动String，产生E0507。绑定变量类型与分支返回类型是两件事，分支可以产生bool。星号本身并不必然移动，决定因素还包括模式怎样绑定字段。

第4题：对普通局部变量，两者都共享借用同一String。`ref view`是借用绑定模式，`&text`是借用表达式，`&String`才是引用类型；let声明新绑定，重新赋值修改已有绑定的值。ref并非只能用于match分支。

第5题：对引用直接匹配时，内层a为`&(String, usize)`，不是`(&String, &usize)`。它是新绑定，会遮蔽外层同名变量；不会给外层a赋值，也不会因外层类型改变匹配方式。

第6题：谓词只得到&Item，不能移走非Copy字段；filter保留原元素并按判断决定交给后续消费者或丢弃。外层for接收的是拥有值的Item。详细示例见[模式页§7.1～7.4](patterns-and-bindings.md#71-直接match引用绑定变量是引用不代表分支返回引用)。

变式：需要失败后继续尝试另一种格式时，比较 `if let` 与 `let ... else { return ...; }`。复习[模式](patterns-and-bindings.md)。

</details>

<a id="errors"></a>
## 8. Option、Result 与问号

1. 以下函数中 `?` 在失败时结束哪个调用？会自动 panic 吗？
2. 对 None 与非法数字都使用 `.ok()`，会丢失什么？

```rust
fn parse_count(input: Option<&str>) -> Result<u32, &'static str> {
    let text = input.ok_or("missing")?;
    let count = text.parse::<u32>().map_err(|_| "invalid")?;
    Ok(count)
}
assert_eq!(parse_count(Some("12")), Ok(12));
assert_eq!(parse_count(None), Err("missing"));
assert_eq!(parse_count(Some("bad")), Err("invalid"));
```

<details>
<summary>解析与变式</summary>

`?` 在 Err 时从当前 `parse_count` 返回错误，不自动 panic，不直接终止整个程序。`map_err` 显式统一错误类型；如果把错误转换为 None，就无法保留缺失与非法输入的区别。

变式：设计“缺失时使用默认数量，但非法输入仍报错”的控制流，不可把两种失败混成同一个默认值。复习[Option/Result](option-result-control-flow.md) §1～10、§12～13。

</details>

<a id="closures"></a>
## 9. 闭包与转换方法

1. `map` 的闭包也返回 Result 时，外层类型是什么？
2. 默认值函数放在 `unwrap_or` 与 `unwrap_or_else` 中，调用时机相同吗？
3. String被move捕获后，闭包体分别为`text.clone()`和`text`，两次调用的编译结果与所有权路径是什么？
4. `F: FnMut()`与`f: &mut F`分别说明什么？为什么Iterator::map的参数只写`f: F`仍能保存该闭包并供以后调用？
5. `trait Child: Parent`是否自动生成Parent实现？闭包同时实现三个调用trait是否意味着三个闭包对象？

<details>
<summary>解析与实验</summary>

`map` 再包一层；`and_then` 连接下一步 Result，要求错误类型兼容。普通参数先求值；闭包体仅在对应分支执行。

第3题：clone借用闭包保存的String，分别返回新String，可重复调用；直接返回捕获String会移出它，第一次调用消费该闭包，第二次报移动后使用。move只规定捕获方式，不决定调用次数。

第4题：FnMut是类型必须提供的调用能力，需要可变访问闭包；&mut F是当前实际持有的引用权限。map构造时只移动f到Map字段，不调用它；next通过&mut self取得&mut self.f。mut f: F则是拥有闭包的绑定允许可变借用，不能与f: &mut F混为同一个语法。

第5题：supertrait是约束，不自动生成实现；满足约束的实现可手写或由适用机制提供。闭包调用trait由编译器自动提供，不意味着多个闭包对象，也不保证多份独立机器码。详见[闭包调用接口](functions-methods-closures.md#64-fnfnmutfnonce捕获方式与调用能力是两件事)和[supertrait](traits-implementations-dispatch.md#21-supertrait要求已有能力不是自动生成实现)。

```rust
fn positive(n: i32) -> Result<i32, &'static str> {
    if n > 0 { Ok(n) } else { Err("non-positive") }
}
let value: Result<i32, &str> = Ok(0);
assert_eq!(value.map(positive), Ok(Err("non-positive")));
assert_eq!(value.and_then(positive), Err("non-positive"));

let present = Some(7);
let mut calls = 0;
let eager = present.unwrap_or({ calls += 1; 0 });
let lazy = present.unwrap_or_else(|| { calls += 1; 0 });
assert_eq!((eager, lazy, calls), (7, 7, 1));
```

变式：把闭包捕获的计数器换成一个引用，解释 `move` 移动引用不等于拥有被引用数据。复习[闭包](functions-methods-closures.md)、[错误转换](option-result-control-flow.md) §11。

</details>

<a id="collections"></a>
## 10. 集合与访问结果

1. 预留容量等于已有长度吗？查询和移除返回的是同一种值吗？
2. 重复插入键会累加吗？有序、去重、最高优先级分别选什么结构？

<details>
<summary>解析、实验与选型</summary>

```rust
use std::collections::{HashMap, VecDeque, BTreeSet, BinaryHeap};
let mut values = Vec::<i32>::with_capacity(8);
assert_eq!(values.len(), 0);
assert!(values.capacity() >= 8);
values.push(9);
assert_eq!(values.get(1), None);
assert_eq!(values.first(), Some(&9));
assert_eq!(values.pop(), Some(9));

let mut map = HashMap::new();
assert_eq!(map.insert("cat", 2), None);
assert_eq!(map.insert("cat", 4), Some(2));
assert_eq!(map.get("cat"), Some(&4));
assert_eq!(map.len(), 1);

let mut queue = VecDeque::from([4, 2]);
assert_eq!(queue.pop_front(), Some(4));
let ordered = BTreeSet::from([4, 2, 4]);
assert_eq!(ordered.len(), 2);
assert_eq!(ordered.first(), Some(&2));
let mut heap = BinaryHeap::from([4, 2, 4]);
assert_eq!(heap.pop(), Some(4));
assert_eq!(heap.pop(), Some(4));
```

容量不初始化元素；get/first 返回引用，pop 返回拥有的元素。Map insert 替换旧值，不自动累加。FIFO 用 VecDeque；无序去重可用 HashSet；按元素排序且去重用 BTreeSet；按键排序的映射用 BTreeMap；重复元素也要保留且每次取最大值用 BinaryHeap。HashMap/HashSet 不保证遍历顺序，BinaryHeap 的普通遍历也不保证有序。

变式：设计“书名到库存数”与“待处理任务按优先级取出”两种数据表示，说明相同优先级是否应该去重。复习[顺序集合](sequential-collections.md)、[键值集合](keyed-collections.md)。

</details>

<a id="iteration"></a>
## 11. 迭代与所有权

1. 下例三种遍历的元素类型是什么？
2. `count` 消费了集合，还是迭代器？为什么第一次结果是 1？

```rust
let mut words = vec![String::from("a"), String::from("b")];
let mut cursor = words.iter();
assert_eq!(cursor.next().map(|word| word.as_str()), Some("a"));
assert_eq!(cursor.count(), 1);
assert_eq!(words.len(), 2);
for word in &mut words { word.push('!'); }
assert_eq!(words[0], "a!");
for word in words { let owned: String = word; assert!(owned.ends_with('!')); }
```

<details>
<summary>解析与变式</summary>

共享遍历产出 `&String`，可变遍历产出 `&mut String`，按值遍历产出 String。先 next 取走一次迭代进度，count 只统计剩余 1 项；它消费 cursor，不删除 words 的元素。最后一个 for 移动 words，之后不能继续使用该绑定。

变式：解释 `IntoIterator<Item = String>` 为什么不能直接接收 `&Vec<String>`。不要仅根据方法名推断是否移走底层集合。复习[迭代](iteration-loops-shadowing.md)。

</details>

<a id="lifetimes"></a>
## 12. 生命周期契约

1. 如果函数始终返回左输入，是否需要把两个输入标成相同 `'a`？
2. 加上 `'static` 能否让函数返回局部 String 的引用？

```rust
fn left<'a>(left: &'a str, _right: &str) -> &'a str { left }
let long = String::from("long");
let result;
{
    let short = String::from("short");
    result = left(&long, &short);
}
assert_eq!(result, "long");
```

```rust,compile_fail,E0515
fn invalid() -> &'static str {
    let local = String::from("temporary");
    local.as_str()
}
```

<details>
<summary>解析与变式</summary>

输出只关联左输入就足够，右输入可以更早销毁。标注描述保证，不创造存活数据；局部 String 不能靠 `'static` 延命。`&'static str` 与某个拥有型值满足 `'static` 约束也不是同一个概念。

变式：函数可能返回任一输入时，写共同生命周期签名，并用短输入已销毁的调用验证限制。复习[生命周期](../rust-lifetimes-lesson.md)。

</details>

<a id="traits"></a>
## 13. Trait、泛型与方法解析

1. `&impl Label` 与 `&dyn Label` 的分发方式有何不同？传引用是否必然堆分配？
2. 有同名固有方法是否就实现了 trait？

```rust
trait Label { fn label(&self) -> &str; }
struct Item(String);
impl Label for Item { fn label(&self) -> &str { &self.0 } }
fn generic<T: Label>(item: &T) -> &str { item.label() }
fn dynamic(item: &dyn Label) -> &str { item.label() }
let item = Item(String::from("book"));
assert_eq!(generic::<Item>(&item), "book");
assert_eq!(dynamic(&item), "book");
```

<details>
<summary>解析与变式</summary>

泛型调用按具体类型静态分发，trait object 调用通过动态分发；创建 `&dyn Label` 本身不要求堆分配。Item 里的 String 另有自己的存储，不能把它的分配归因于 trait object。同名固有方法不足以满足 trait，需适用的实现。`::<Item>` 提供类型实参，不是运行时转换。

变式：让函数返回 `impl Label`，两个分支各返回不同具体类型，解释失败原因；再说明 dyn 兼容的限制。复习[trait](traits-implementations-dispatch.md)、[泛型](generic-arguments-and-inference.md)、[方法解析](method-resolution-and-conversions.md)。

</details>

<a id="modules"></a>
## 14. 模块、命名、宏与工具

1. 新建 `helper.rs` 为什么不一定参与编译？`mod` 与 `use` 分别做什么？
2. `cargo test cli` 与 `cargo test --test cli` 的筛选对象相同吗？

<details>
<summary>解析与独立模块例子</summary>

`mod` 建立模块树，`use` 引入已有路径的短名称；文件要被目标或模块声明接入。前一个命令按测试名称子串过滤，后一个选择名为 cli 的集成测试目标。测试文件名不会自动加到每个测试函数名中。

```rust
mod helper {
    pub(crate) fn double(value: i32) -> i32 { value * 2 }
}
use crate::helper::double;
fn main() {
    assert_eq!(double(4), 8);
}
```

`pub(crate)` 允许本 crate 使用，不等于对外公开。命名惯例是函数/变量 snake_case、类型 UpperCamelCase。`_value` 是真实绑定，`_` 不创建可访问变量。`println!` 是宏调用，`#[test]` 是属性，两者不是一回事。

变式：把函数拆到 `src/helper.rs`，写好 `mod helper;`，添加一个 `#[test]`，运行并确认实际执行了 1 个测试。不能仅凭 `0 tests` 且退出成功认为测试已验证。复习[模块](crates-modules-paths-visibility.md)、[宏与测试](macros-attributes-testing.md)、[命名](identifiers-and-naming.md)、[符号速查](operators-and-punctuation.md)、[Cargo](cargo-build-system.md)。

</details>

<a id="time"></a>
## 15. 可选专题：时间与性能

1. 测量耗时该用 Instant 还是 SystemTime？`Duration::from_secs(3)` 会等待吗？
2. `BTreeMap` 的布局说明能证明它在你的负载中一定比其他结构更快吗？

<details>
<summary>解析与确定性实验</summary>

耗时通常用 Instant；SystemTime 表示系统日期时间，可能受校时影响。构造 Duration 只创建时长值，不等待。布局与复杂度是机制分析，实际性能仍需固定输入、操作与环境的 benchmark/profile。

```rust
use std::time::Duration;
let small = Duration::from_millis(100);
let large = Duration::from_millis(300);
assert_eq!(small.checked_sub(large), None);
assert_eq!(small.saturating_sub(large), Duration::ZERO);
assert_eq!((large - small).as_millis(), 200);
```

变式：设计两次累计采样，说明它们的差包含哪些操作，不把一次 sleep 的实测数值当固定答案。复习[时间](../rust-time-lesson.md)、[集合性能参考](../rust-collections-performance-notes.md)。

</details>

## 16. 独立迁移与验收

不看上面的实现，写一个“库存快照”小程序：保存若干拥有型书名及数量；只读查询不存在的书名时返回 Option；由文本更新数量时区分缺失与非法数字；以共享借用遍历展示全部记录，遍历后原集合仍可查询。

本任务不要求复杂 CLI、文件 I/O 或自定义迭代器。自行选择结构体与容器，至少验证空集合、存在/不存在、合法/非法数字、重复更新，并解释字段为什么拥有或借用数据。输出顺序若没有约定，不要在测试中依赖哈希遍历顺序。

验收需同时给出机制解释、独立实现和运行证据。仅做题或查看解析不能证明迁移；需要提示时如实记为“指导下完成”。不提供该综合任务的完整实现，避免将参考代码误计为独立能力。

维护验证命令见[入门页](getting-started.md#6-可重复验证与资料)。题目与解析中每个 Rust 代码块都独立；编译失败例同时指定预期错误编号。
