# 键值、去重、有序与优先级集合

> **后续定点教学** · [52 借看文本与借用查键](#lesson-52)

> **自学导航**：先备——Option、引用、泛型类型形状与 Vec 的 get。<br>
> **首读与速查**：先读 HashMap/entry；再比较 Set、BTree 与 Heap；自定义 Ord 包装放到最后。<br>
> **可观察目标**：区分覆盖/累计/去重，按顺序与优先级选容器。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#collections) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

## 当前目标与先备知识

对应第 6 周第 3 课／槽位 28。先建立按键保存和查询值的模型，再实现统计；本页随课程推进维护，不提前要求所有容器或迭代器协议。

先备：泛型类型参数、mut、Option、引用，以及 Vec 的 get 借看语义。预期产物先是对插入返回值、覆盖与缺失查询的预测，之后再做独立统计练习。当前不改造生产扫描器。

## 最小模型与类型

`HashMap<K, V>` 保存键到值的映射；这里 K 是键的类型、V 是值的类型，不是两个元素的位置。一个键对应一个当前值。键需要满足 Hash 与 Eq：分别支持哈希定位及相等判断；当前字符串键已经具备这些能力，自定义键的实现后续再讲。

```rust
use std::collections::HashMap;
let mut counts: HashMap<&str, usize> = HashMap::new();
```

use 导入标准库类型，无需第三方依赖。键是日志等级文本，值是计数。这里的示例只使用字符串字面量作为键，不要求创建 String；HashMap 保存这些引用值，不是复制字面量文本。mut 允许后续插入和覆盖。

## 插入与查询

| 操作 | 本例效果 | 返回类型 |
| --- | --- | --- |
| `counts.insert("INFO", 1)` | 设置该键的值；首次加入返回 None，覆盖已有值返回 Some(旧值) | `Option<usize>` |
| `counts.get("INFO")` | 借看当前值；缺失时 None，不自动插入 | `Option<&usize>` |
| `counts.len()` | 当前键值对数，不是各计数值之和 | `usize` |

insert 的 None 不表示插入失败，而表示此前没有旧值。重复 insert 是替换，不是累加。get 的字符串参数本身已经是 &str，不需要为了本例再写一个 &。

## 带上下文的预测

```rust
use std::collections::HashMap;

let mut counts: HashMap<&str, usize> = HashMap::new();
let first = counts.insert("INFO", 1);
let previous = counts.insert("INFO", 3);
let current = counts.get("INFO");
let missing = counts.get("WARN");
```

先预测 first、previous、current、missing 的完整值；再判断 counts.len()。回答后再用断言验证。本轮不把答案预写进学习者代码。

常见误区：get 没找到不是 Some(&0)；insert 两次同一个键不增加为两个键值对；查询返回引用，不是取走所存值。HashMap 不保证按插入顺序或键排序遍历，不能依靠打印顺序验收。

## 按键累计：entry 与 or_insert

目标：遇到某个等级时，已有计数加一；不存在时先建立零值再加一。先说明 API，再迁移到循环，不直接替学习者完成统计练习。

`counts.entry(key)` 可变借用 HashMap，返回表示该键“已占用或空缺”的 Entry 枚举值，不是 Option，也不是直接取出计数。本阶段用其方法处理这两种状态，不要求手写匹配 Entry 的变体。

`entry.or_insert(0)`：若有值就保留原值；若无值就插入0。无论哪个分支，都返回该键当前值的可变引用。本例返回 `&mut usize`，不是 `Option<&mut usize>`，因为返回时值一定存在。

```rust
let count = counts.entry("INFO").or_insert(0);
*count += 1;
```

- 链式调用中，entry 属于 HashMap，or_insert 属于 entry 返回的 Entry。
- `*count` 解引用到 HashMap 内部的计数位置；`+= 1` 修改那里存储的值，不是修改独立副本。
- `let count` 不需要写 mut：没有重新给绑定赋值，而是通过 `&mut usize` 修改其指向的数据；counts 本身需要 mut，以允许取得可变借用。
- 已有值不会被 or_insert(0) 重置；它不是每次都 insert(key, 0)。
- count 的借用仍需有效时，不要通过 counts 做冲突访问；本段最后一次使用是 `*count += 1`，之后即可查询 counts。

预测题：若 INFO 原本不存在，执行这两行后 get("INFO") 返回什么？若 INFO 原本为3，结果是什么？均写出完整 Option 值。

下一步指导练习：对 INFO、WARN、INFO、ERROR、WARN、INFO 的字符串字面量序列逐项累计，使用同一个 HashMap。验收按键查询各等级计数、缺失等级返回None、键值对数量正确；不依赖遍历输出顺序。先预测再由学习者填写循环与断言，不要求改变生产代码。

## 为什么声明具体 HashMap，而不是 Map trait？

Rust 标准库没有一个类似 Java Map 接口、统一覆盖 HashMap 与 BTreeMap 的通用 Map trait。这是标准库接口组织的事实，不是 Rust 无法抽象映射容器。

区分局部存储与接口边界：局部变量直接使用 HashMap 能清楚表达当前存储选择；需要多个实现可替换的函数或模块接口，才有必要按所需能力建立抽象。无需为了“面向接口”而给每个局部变量引入 trait object。

沿用已经学过的 Filter 模型：自定义小 trait 后，可通过泛型约束／impl Trait 使用静态分发，或在确有运行时异构需求且满足 dyn 兼容规则时使用 dyn Trait。trait 本身不能直接作为普通拥有型局部变量的具体类型；后两种方式不是 Java 接口变量语法的逐字替换。

HashMap 的键要求哈希与相等能力，BTreeMap 的键要求排序能力，二者提供的顺序与范围操作也不同。差异使公共抽象需要取舍，但不意味着公共 trait 不可能存在；这里只解释设计权衡，不臆测标准库未提供 Map trait 的唯一历史原因。

若业务只需要“查询等级计数”“记录一次等级”，也可在私有 HashMap 外提供领域接口，隐藏存储，而不设计覆盖全部 Map 操作的大 trait。当前练习仍直接使用 HashMap；抽象边界在既定领域集合课实践。

补充预测结论：对 INFO、WARN、INFO 依次 insert(level, 1)，INFO 的最终查询结果是 Some(&1)，不是累计次数2；get 返回借用，即使计数元素本身实现 Copy，也不会自动返回拥有值。

## 只记录是否出现：HashSet

同属槽位28，HashMap实操之后比较集合选型，不另建项目。HashMap<K, V>保存键到值的映射，适合等级到次数；HashSet<T>只保存不重复元素，适合“出现过哪些等级”，不会保留出现次数。

```rust
use std::collections::HashSet;

let mut seen: HashSet<&str> = HashSet::new();
let first = seen.insert("INFO");
let repeated = seen.insert("INFO");
let another = seen.insert("WARN");
let has_error = seen.contains("ERROR");
let unique_count = seen.len();
```

- HashSet<&str>的元素类型是&str；这里仍使用字符串字面量，不引入新的所有权要求。
- insert(value)接收一个元素，返回bool：首次加入返回true，已有相等元素返回false，已有元素不被替换。false不是操作异常。
- contains(value)判断是否存在相等元素，返回bool；不同于str::contains的子串匹配。
- len()是不同元素的数量；重复插入不会增加它。HashSet不保证遍历顺序，不用输出顺序验收。
- HashSet与HashMap一样使用Hash与Eq；相等元素必须得到相同哈希，但哈希相同不代表元素相等。

先预测first/repeated/another以及has_error/unique_count，再说明统计次数与去重的选型区别。本阶段只要求小预测与选型，不重复实现第二套统计项目。

## 需要按顺序遍历：BTreeMap 与 BTreeSet

仍属槽位28的选型比较，不另建项目、不要求实现树。这里的有序指按类型定义的比较规则排序，不是保留插入顺序。

| 类型 | 保存的数据 | 普通正向遍历顺序 |
| --- | --- | --- |
| HashMap<K, V> | 键与值 | 不保证顺序 |
| HashSet<T> | 不重复元素 | 不保证顺序 |
| BTreeMap<K, V> | 键与值 | 按键升序，不按值排序 |
| BTreeSet<T> | 不重复元素 | 按元素升序 |

Hash集合的查找基于Hash与Eq，BTree集合基于Ord的比较顺序。Ord是一个trait，规定全序：任意两个值都可以判定小于、等于或大于，并满足一致的排序规则。整数已有实现，无需为当前实验手写trait。

```rust
use std::collections::{BTreeMap, BTreeSet};

let counts: BTreeMap<u64, usize> = BTreeMap::new();
let seen: BTreeSet<u64> = BTreeSet::new();
```

这两行只展示类型形式；若要插入，需要let mut。BTreeMap仍用两个类型参数，BTreeSet使用一个元素类型参数。按数字比较时100排在200之前；字符串按字典序比较，不会自动理解日志严重程度。因此有序不等于自定义业务顺序，也不等于按加入先后排列。

仅最终展示一次时，哈希集合再排序也可以是合理设计；若要求每次直接遍历已有集合就得到排序结果，BTree集合更直接。不要从有序推断它在所有工作负载中性能更好。

指导设计题：接收以u64表示的Unix秒，依次为200、100、200、150；每次展示时重复时间只显示一次，直接遍历得到从早到晚的结果，不在展示前另行排序。请设计数据表示，给出Rust类型与预期展示结果，并说明选择理由。此题是新模型后的指导练习，不标记独立迁移。

### 自定义排序规则放在哪里？

标准BTreeMap/BTreeSet可以使用自定义顺序，但不是给每个集合实例传入Comparator或比较闭包。BTreeMap使用键类型K的Ord，BTreeSet使用元素类型T的Ord；不是按Map的值排序。

仅反转已有顺序可以使用std::cmp::Reverse<T>：它是一个包装结构体，保存原值并反转比较规则，不改变数值本身。Reverse(100)构造包装值，Reverse<u64>是包装类型。

```rust
use std::cmp::Reverse;
use std::collections::BTreeSet;

let mut times: BTreeSet<Reverse<u64>> = BTreeSet::new();
times.insert(Reverse(100));
times.insert(Reverse(200));
times.insert(Reverse(150));
```

普通正向遍历得到的包装值依次对应200、150、100。Map同理可用BTreeMap<Reverse<u64>, V>反转键顺序。若只需临时倒序遍历，另有迭代器方式，留到既定迭代课讲解，不要求现在更换存储类型。

复杂业务顺序由自己的类型实现Ord提供，核心方法是cmp(&self, other: &Self) -> std::cmp::Ordering；Ordering是Less、Equal、Greater三个变体组成的枚举。还需满足PartialEq/Eq/PartialOrd并与Ord一致，当前只说明机制，不要求提前实现整套比较trait。

排序相等也决定有序集合中的元素/键是否相同。如果只比较时间戳，两条不同记录但时间相同会被当作同一个元素/键；若需共存，应在同一时间下继续比较能区分记录的字段，并保持相等性定义一致。不同业务排序通常用不同包装类型，不能给同一个具体类型同时实现两套Ord；不要在存储期间修改决定排序的内容。

## 每次取当前最大值：BinaryHeap

BinaryHeap<T>是二叉堆实现的优先队列，默认最大堆；使用Ord判断大小。对整数，数值大的先被pop。若业务优先级用整数表达，必须明确“数值越大优先级越高”的约定，容器不会自行理解业务含义。这里的堆是数据结构名称，不等同于堆内存的概念。

| 操作 | 行为 | 返回类型 |
| --- | --- | --- |
| push(value) | 加入元素，维护堆结构 | () |
| peek() | 借看当前最大元素，不移除 | Option<&T> |
| pop() | 移除并返回当前最大元素 | Option<T> |
| len() | 当前元素数量，重复值也计入 | usize |

空堆的peek/pop返回None。BinaryHeap不去重，不保证相同优先级元素的先进先出顺序。普通遍历不保证排序；在中间不插入新元素时，反复pop得到从大到小的序列。不要把堆当成始终排好全部元素的数组。

```rust
use std::collections::BinaryHeap;

let mut pending: BinaryHeap<usize> = BinaryHeap::new();
pending.push(3);
pending.push(9);
pending.push(5);

let first = pending.pop();
let next = pending.peek();
let remaining = pending.len();
```

先预测first、next、remaining，完整写出Option形式；再说明借看与移除的区别。当前只比较优先处理与有序展示，不要求手写堆、自定义Ord或引入最小堆包装。

### 任务身份相等与处理优先级可以分开吗？

可以分开业务语义，但同一个具体类型的Ord与PartialEq/Eq必须一致：cmp(a,b)==Ordering::Equal当且仅当a==b。不能把Ord当成任意一个与该类型相等定义无关的临时排序函数。

若Task的相等只看id，而Ord只看priority：不同id相同priority会出现cmp相等但==不相等；同id不同priority又会出现==相等但cmp不相等。编译器通常不会证明这些方法的一致性，编译成功不代表契约成立。

“先priority再id”不是对Eq只按id的通用修复：同id不同priority时仍不一致。这种排序必须配套按(priority,id)定义相等。UUID无需业务上的大小意义就能作为机械的次级顺序，但业务并不一定需要这样的顺序，不能强制把它加进领域对象。

两种分离方式：

1. 一次性排序使用sort_by比较闭包。若tasks是Vec<Task>，且priority是整数，`tasks.sort_by(|a, b| b.priority.cmp(&a.priority));`按priority降序。闭包参数借用两个任务，返回Ordering；这个局部比较规则不修改Task的==含义，也不要求Task实现Ord。比较规则自身仍必须一致。
2. 使用标准BinaryHeap时，将任务装入单独的PriorityEntry结构，保留Task按id的身份相等；PriorityEntry的PartialEq/Eq/PartialOrd/Ord全部只看priority。BinaryHeap<PriorityEntry>按优先级处理，两个条目比较相等仅表示处理优先级相同，不表示任务身份相同。BinaryHeap不会去重，所以同优先级任务都保留，不保证同级FIFO。

这种包装不是为绕过规则，而是把“领域身份”与“调度视图”赋予不同类型。若改用BTreeSet<PriorityEntry>，同优先级条目会被去重，因此不能不看容器契约就复用该表示。

## 官方资料

底层布局与性能答疑另见[内存有序集合的布局与性能取舍](../rust-collections-performance-notes.md)。这是参考材料，不增加树实现任务或课时。

- [HashMap::insert](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.insert)
- [HashMap::get](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get)
- [Entry::or_insert](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.or_insert)
- [Rust Book：HashMap](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
- [标准集合与选型](https://doc.rust-lang.org/std/collections/index.html)
- [HashSet：insert、contains、len](https://doc.rust-lang.org/std/collections/struct.HashSet.html)
- [BTreeMap：按键排序与Ord](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)
- [BTreeSet：有序去重](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html)
- [BinaryHeap：最大堆、peek与pop](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html)
- [Reverse：反转比较顺序](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)
- [Ord：自定义全序与一致性](https://doc.rust-lang.org/std/cmp/trait.Ord.html)
- [sort_by：独立比较函数](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.sort_by)

<a id="lesson-52"></a>

## 52　借看文本与借用查键

> 后续新课 · 原属 11.2 索引 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-52)
> 先备与顺序 · S14、51 → 键的相等和哈希语义。验收时，判断查询契约并测命中和缺失。

在 52 先看 `?Sized` 与 `Eq + Hash`。`AsRef<str>` 表达便宜地得到一个文本视图。`Borrow<str>` 用于键查找时，还要求拥有键与借用键的相等和哈希语义一致。

<!-- standalone-example: plan-asref-lookup -->
```rust
use std::collections::HashMap;
fn length<T: AsRef<str>>(item: T) -> usize { item.as_ref().len() }
fn main() {
    let table = HashMap::from([(String::from("warn"), 2)]);
    assert_eq!(length("warn"), 4);
    assert_eq!(length(String::from("warn")), 4);
    assert_eq!(table.get("warn"), Some(&2));
    assert_eq!(table.get("info"), None);
}
```

查找直接借用 str。若自定义键忽略大小写而普通 str 不忽略，不能据此实现相应 Borrow。解释什么时候只接收 `&str` 就够用。

[官方参考](https://doc.rust-lang.org/std/borrow/trait.Borrow.html)。
