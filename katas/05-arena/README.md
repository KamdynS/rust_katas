# Kata 05 — From Pointer Graph to Arena

**~2 hrs. The pivot point of the whole workspace: domain modeling meets
data-oriented design.**

## The smell(s)

1. `Rc<RefCell<Node>>` + `Weak` parent pointers: every node is its own
   heap allocation, traversal is pointer-chasing, aliasing rules are
   checked at *runtime* (see the panic trap), and `.borrow()` noise
   infects every function.
2. `mesh: Option<usize>` and `add_mesh -> usize`: indices with no idea
   what they index. The wrong-arena trap test "passes" while returning
   garbage.

## Your mission

Rebuild the scene graph as an **arena**: one `Vec` owns all nodes; nodes
refer to each other by **typed index**.

1. ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub struct NodeId(u32);

   pub struct Scene { nodes: Vec<Node> }
   ```
   `Node` stores `parent: Option<NodeId>` and `children: Vec<NodeId>`.
   No `Rc`, no `RefCell`, no `Weak` anywhere in the file when you're done.
2. Port the operations as methods on `Scene`:
   `add_node`, `add_child`, `world_offset(NodeId)`, `count_descendants(NodeId)`,
   `nudge_and_report(NodeId, dx, dy)` — and note that the RefCell panic
   trap simply *cannot happen* anymore. Write the test that proves
   nudge-then-report just works.
3. Give `Assets` the same treatment: `MeshId(u32)`, `MaterialId(u32)`,
   `add_mesh -> MeshId`, `mesh_tris(MeshId)`. The wrong-arena trap should
   stop compiling. (Convert it to a `compile_fail` doc-test.)
4. `Node.mesh` becomes `Option<MeshId>` — notice you're reusing Kata 01's
   newtype move on *indices* now. Same trick, new terrain.

## Think about (SOLUTION.md discusses)

- Why does the borrow checker suddenly stop fighting you? (Who owns what?)
- What happens to a `NodeId` if you remove a node? (The ABA problem —
  and what generational indices do about it.)
- Why is this layout faster *even before* you optimize anything?

## Hints

<details><summary>Hint 1 — allocation</summary>

```rust
impl Scene {
    pub fn add_node(&mut self, name: &str, offset: (f32, f32)) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Node { /* ... */ });
        id
    }
    fn get(&self, id: NodeId) -> &Node { &self.nodes[id.0 as usize] }
}
```
Keep the `.0 as usize` conversion in ONE place (a private indexing helper
or `impl Index<NodeId> for Scene`), so the rest of the code speaks only
`NodeId`.
</details>

<details><summary>Hint 2 — world_offset without borrows</summary>
It's just a loop: `let mut current = Some(id); while let Some(id) = current
{ let node = self.get(id); ...; current = node.parent; }`. The `&self`
borrow covers the whole scene; there's nothing to re-borrow, nothing to
panic.
</details>

<details><summary>Hint 3 — add_child needs two nodes mutably?</summary>
It doesn't — you never need both *at once*. Set the child's parent, then
push onto the parent's children, as two sequential `&mut` accesses.
When you genuinely need two disjoint `&mut` elements from one Vec,
`split_at_mut` is the tool — good to know, not needed here.
</details>
