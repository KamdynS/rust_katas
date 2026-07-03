# Kata 05 — Solution walkthrough

## The refactor

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(u32);

pub struct Node {
    pub name: String,
    pub local_offset: (f32, f32),
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub mesh: Option<MeshId>,
}

pub struct Scene { nodes: Vec<Node> }

impl Scene {
    pub fn add_node(&mut self, name: &str, local_offset: (f32, f32)) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Node {
            name: name.into(), local_offset,
            parent: None, children: Vec::new(), mesh: None,
        });
        id
    }

    pub fn add_child(&mut self, parent: NodeId, child: NodeId) {
        self.nodes[child.0 as usize].parent = Some(parent);
        self.nodes[parent.0 as usize].children.push(child);
    }

    pub fn world_offset(&self, id: NodeId) -> (f32, f32) {
        let (mut x, mut y) = (0.0, 0.0);
        let mut current = Some(id);
        while let Some(id) = current {
            let node = &self.nodes[id.0 as usize];
            x += node.local_offset.0;
            y += node.local_offset.1;
            current = node.parent;
        }
        (x, y)
    }

    pub fn nudge_and_report(&mut self, id: NodeId, dx: f32, dy: f32) -> (f32, f32) {
        let node = &mut self.nodes[id.0 as usize];
        node.local_offset.0 += dx;
        node.local_offset.1 += dy;
        self.world_offset(id)   // &mut borrow above already ended. No drama.
    }
}
```

## Why the borrow checker stopped fighting you

The `Rc<RefCell<...>>` design had **distributed ownership**: every node
owned its children, plus hidden shared owners via cloned `Rc`s. Rust's
aliasing rules couldn't be checked statically across that web, so RefCell
deferred them to runtime — hence the panic.

The arena has **one owner**: `Scene` owns the `Vec`, period. A `NodeId` is
not a borrow — it's *data*, `Copy`, storable anywhere, no lifetime. Borrows
happen only briefly, inside methods, where the compiler can see them.
You've traded "references everywhere" for "one owner + IDs", and that
trade is the idiomatic Rust answer to graphs, trees-with-parent-pointers,
and most "I need a doubly-linked anything".

The trap literally can't be expressed anymore: `nudge_and_report` ends its
`&mut` before calling `world_offset`. If you tried to hold both, the
compiler — not production — says no.

## The typed-index payoff

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct MeshId(u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct MaterialId(u32);

impl Assets {
    pub fn add_mesh(&mut self, name: &str, tri_count: u32) -> MeshId { ... }
    pub fn mesh_tris(&self, id: MeshId) -> u32 { ... }
}
```

`mesh_tris(gold_material_id)` is now a type error. This is Kata 01's
newtype move applied to indices, and it's the load-bearing trick of typed
data-oriented design: **you flattened the representation to indices, but
you didn't give up the domain distinctions.** Bevy's `Entity`, `Handle<Mesh>`
vs `Handle<Material>` — same idea, industrialized. For extra credit, make
`Scene` `impl std::ops::Index<NodeId>` so even `[]` is typed, and the
`.0 as usize` escape hatch lives in exactly one line.

## The honest costs (know them, don't hide from them)

- **Stale IDs.** Remove node 3, and any stored `NodeId(3)` now points at
  nothing — or worse, if you `swap_remove`, at a *different node* (the ABA
  problem). Fixes, in escalating order: never remove (fine for many
  scenes); tombstone (`Vec<Option<Node>>`); **generational indices** —
  `NodeId { index: u32, generation: u32 }`, slot remembers its generation,
  lookup returns `Option`. That's what Bevy's `Entity` is. You've now
  derived why.
- **`get` returns garbage-adjacent things on bad input.** Decide your
  policy: panic (fine internally), or `Option` (at API boundaries).
- An arena is a *simple* allocator. Your C instincts apply: bulk free
  (drop the Vec), locality by construction order, no per-node free.

## Why it's faster (preview of Kata 06)

Nodes now live contiguously. Traversals touch memory the prefetcher can
predict, IDs are 4 bytes instead of 8-byte pointers + refcount traffic,
and there's one allocation instead of N. You made this change for
*ownership* reasons and got the *cache* benefits free — that's not a
coincidence; single-ownership designs and data-oriented layouts are the
same shape. Kata 06 pushes the layout one step further.
