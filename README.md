# ![SmallVec](assets/smallvec-rounded.png) SmallVec

[Release notes](https://github.com/smallvec/smallvec/releases)

[Migration Guide](https://smallvec.rs/blog/Migration-Guide)

Small vectors in various sizes. These store a certain number of elements
inline, and fall back to the heap for larger allocations.  This can be a
useful optimization for improving cache locality and reducing allocator
traffic for workloads that fit within the inline buffer.

## Example

```rust
use smallvec::SmallVec;

// This SmallVec can hold up to 4 items on the stack:
let mut v: SmallVec<i32, 4> = SmallVec::from([1, 2, 3, 4]);

// It will automatically move its contents to the heap if
// contains more than four items:
v.push(5);

// SmallVec points to a slice, so you can use normal slice
// indexing and other methods to access its contents:
v[0] = v[1] + v[2];
v.sort();
```

## Use Cases

`SmallVec` should not be used everywhere just because. It shines in
workloads where the amount of data is usually low but fundamentally
unbounded, and a lot of vector-like structures need to be created. In
those situations, SmallVec uses its inline capacity to store the elements,
saves up many allocations, and improves cache locality.

It can also be useful in resource-constrained environments.

Example of potentially inappropriate usage:

```rust
use smallvec::SmallVec;

fn collect_these_numbers(characters: &[char]) -> SmallVec<char, 10> {
    SmallVec::from(characters)
    // if the median of the input distribution is 10 or less: use SmallVec
    // KEY: median. not average

    // faster with the distribution: 0 0 1 1 2 99. median: 1, average: 17
    // slower with the distribution: 0 0 12 12 12. median: 12, average: 7
    // ** smallvec slower/faster on the average case
  
    // if length were always bounded by 10: use ArrayVec
    // if it were unpredictable or unknown: use Vec or sample a good input dataset

    // rule of thumb: smallvec becomes slower than vec when you make it allocate,
    // as it loses its main advantage over vec, as it not only allocates but loses
    // the cache locality benefit, not to mention increased internal branching
}
```

Example of appropriate usage:

```rust
use smallvec::SmallVec;

type NodeId = usize;

struct Graph {
    // Each node has a small number of outgoing edges.
    edges: Vec<SmallVec<NodeId, 4>>,
}

impl Graph {
    fn new(nodes: usize) -> Self {
        Self {
            edges: vec![SmallVec::new(); nodes],
        }
    }

    fn add_edge(&mut self, from: NodeId, to: NodeId) {
        self.edges[from].push(to);
    }

    fn neighbors(&self, node: NodeId) -> &[NodeId] {
        &self.edges[node]
    }

    fn print(&self) {
        for (node, neighbors) in self.edges.iter().enumerate() {
            println!("{node} -> {neighbors:?}");
        }
    }
}

fn main() {
    let mut graph = Graph::new(6);

    graph.add_edge(0, 1);
    graph.add_edge(0, 2);

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);

    graph.add_edge(2, 3);
    graph.add_edge(2, 4);

    graph.add_edge(3, 4);

    graph.add_edge(4, 5);

    graph.print();
}
```

> [!NOTE]
>
> SmallVec may improve performance when your input consists of a small
> amount of elements usually, but is fundamentally unbounded. However,
> improvements are best shown in cases such as above, where it potentially
> reduces the amount of allocations from scaling with
> `Ω(log2(n) + log2(m))` to simply `Ω(log2(n))`. The extra cost it incurrs
> is a fixed `O(1)` overhead in common operations.
>
> Note that you can't increase the inline capacity of SmallVec arbitrarily
> without paying other costs. For most targets, we do not recommend creating
> SmallVec's of 128-512KB+ of inline capacity. Possible side effects include,
> but are not limited to: unexpected program slowdowns, loss of cache
> locality, expensive memmoves, increased compilation times, stack overflow.
> Use with discretion.
>
> In short:
>
> - if you use bare `SmallVec<T, N>`: benchmark your code to test if it
>   is faster than `Vec`. You may need to use callgrind benchmarking to observe
>   instruction counts and estimated CPU cycles instead of usual time-based
>   benchmarking.
> - if you use `Vec<SmallVec<T, N>>`, `SmallVec<SmallVec<T, N>, M>`,
>   `HashSet<SmallVec<T, N>>`, `HashMap<SmallVec<T, N>, U>`,
>   `[SmallVec<T, N>; M]`, or similar: smallvec is usually faster than plain
>   `Vec`.

## Feature List

- `arbitrary`: implements `Arbitrary` for any `SmallVec` storing elements
  that implement `Arbitrary`
- `borsh`: implements `BorshSerialize`, `BorshDeserialize` and `BorshSchema`
- `bytemuck`: implements `bytemuck::Zeroable` for `SmallVec` with the `Global` allocator
- `bytes`: implements `BufMut` for SmallVec
- `defmt`: implements `defmt::Format` for SmallVec
- `encase`: implements encasing as a runtime-sized array
- `equivalent`: implements `equivalent::Equivalent` for `SmallVec`
- `heapless`: implements conversions and comparisons between `SmallVec` and
  `heapless`'s `Vec` and `Deque`
- `internals`: exports through the public API `LocatedLength` and `RawSmallVec`
- `malloc-size-of`: implements `MallocSizeOf` and `MallocShallowSizeOf`
- `nightly`: enabled `may_dangle` dropping and `DerefPure for SmallVec`
- `proptest`: implements `proptest::arbitrary::Arbitrary` for `SmallVec` with
  elements implementing `Arbitrary` and `Debug`
- `rayon`: implements parallel iteration
- `rkyv`: implements `Archive` and `Serialize` for `SmallVec`, with
  deserialization support
  for the `Global` allocator
- `schemars`: implements `schemars::JsonSchema` for `SmallVec` when elements
  implement `JsonSchema`
- `serde`: implements serde's serialization and deserialization
- `stable-deref`: implements `StableDeref` for `SmallVec<Item, 0, Heap>`, the
  ones without inline capacity
- `std`: implements the `std::io::Write` type for `SmallVec<u8, INLINE>`
- `tinyvec`: implements conversions and comparisons between `SmallVec` and
  `tinyvec`'s `TinyVec` and `ArrayVec`
- `zeroize`: implements `zeroize::Zeroize`, erasing elements and storage

> [!NOTE]
>
> - SmallVec without any features enabled does not make use of the standard library.
> - The `rayon`, `proptest` and `schemars` features implicitly require `std`.
> - The `nightly` feature requires a nightly compiler.

## Sponsors

<!-- markdownlint-disable MD033 -->
<table>
  <tr>
    <td align="center" width="50%">
      <a href="https://servo.org/">
        <img src="assets/servo.png" width="128" height="128" alt="Servo logo">
      </a><br>
      <a href="https://servo.org/"><strong>Servo</strong></a>
    </td>
    <td align="center" width="50%">
      <a href="https://github.com/seferino-fernandez/">
        <img src="assets/seferino.jpeg" width="128" height="128" alt="Seferino Fernández">
      </a><br>
      <a href="https://github.com/seferino-fernandez/"><strong>Seferino Fernández</strong></a>
    </td>
  </tr>
</table>
<!-- markdownlint-enable MD033 -->
