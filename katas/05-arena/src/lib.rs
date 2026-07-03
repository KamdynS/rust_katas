//! Kata 05 — From Pointer Graph to Arena
//!
//! A scene graph, the way you'd write it in a GC'd language: nodes are
//! reference-counted, mutation goes through RefCell, parents are Weak
//! pointers to avoid cycles. It works! It also fights the borrow checker
//! at runtime instead of compile time, chases pointers all over the heap,
//! and — see the traps — has an untyped-index disease on the side.
//!
//! This is the kata where "model the domain richly" meets
//! "lay the data out sanely". You've done arenas in C; this is that,
//! plus the type safety C couldn't give you.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub type NodeRef = Rc<RefCell<Node>>;

pub struct Node {
    pub name: String,
    /// Translation relative to parent.
    pub local_offset: (f32, f32),
    pub parent: Weak<RefCell<Node>>,
    pub children: Vec<NodeRef>,
    /// Index into `Assets::meshes`. Or is it `materials`? It's a usize.
    /// Nothing knows. Nothing checks.
    pub mesh: Option<usize>,
}

pub fn new_node(name: &str, local_offset: (f32, f32)) -> NodeRef {
    Rc::new(RefCell::new(Node {
        name: name.to_string(),
        local_offset,
        parent: Weak::new(),
        children: Vec::new(),
        mesh: None,
    }))
}

pub fn add_child(parent: &NodeRef, child: NodeRef) {
    child.borrow_mut().parent = Rc::downgrade(parent);
    parent.borrow_mut().children.push(child);
}

/// Walk up the parent chain summing offsets.
pub fn world_offset(node: &NodeRef) -> (f32, f32) {
    let n = node.borrow();
    let (mut x, mut y) = n.local_offset;
    let mut current = n.parent.upgrade();
    drop(n);
    while let Some(p) = current {
        let pb = p.borrow();
        x += pb.local_offset.0;
        y += pb.local_offset.1;
        current = pb.parent.upgrade();
    }
    (x, y)
}

pub fn count_descendants(node: &NodeRef) -> usize {
    let n = node.borrow();
    n.children.len() + n.children.iter().map(count_descendants).sum::<usize>()
}

/// Mutate a node and, while holding the mutable borrow, ask a question
/// about it. Looks innocent. See the trap test.
pub fn nudge_and_report(node: &NodeRef, dx: f32, dy: f32) -> (f32, f32) {
    let mut n = node.borrow_mut();
    n.local_offset.0 += dx;
    n.local_offset.1 += dy;
    // BUG: world_offset() re-borrows `node`, which we're holding mutably.
    // The borrow checker can't see it (RefCell = runtime checking), so
    // this compiles and panics.
    world_offset(node)
}

// ---------- The untyped-index side quest ----------

pub struct Mesh {
    pub name: String,
    pub tri_count: u32,
}

pub struct Material {
    pub name: String,
}

#[derive(Default)]
pub struct Assets {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
}

impl Assets {
    /// Returns the index of the new mesh. As a usize. Good luck.
    pub fn add_mesh(&mut self, name: &str, tri_count: u32) -> usize {
        self.meshes.push(Mesh { name: name.to_string(), tri_count });
        self.meshes.len() - 1
    }
    pub fn add_material(&mut self, name: &str) -> usize {
        self.materials.push(Material { name: name.to_string() });
        self.materials.len() - 1
    }
}

pub fn mesh_tris(assets: &Assets, mesh_index: usize) -> u32 {
    assets.meshes[mesh_index].tri_count
}

#[cfg(test)]
mod tests {
    use super::*;

    /// root ── body ── arm ; offsets accumulate down the chain.
    fn build_arm() -> (NodeRef, NodeRef, NodeRef) {
        let root = new_node("root", (10.0, 0.0));
        let body = new_node("body", (0.0, 5.0));
        let arm = new_node("arm", (1.0, 1.0));
        add_child(&root, body.clone());
        add_child(&body, arm.clone());
        (root, body, arm)
    }

    #[test]
    fn world_offsets_accumulate() {
        let (_root, _body, arm) = build_arm();
        assert_eq!(world_offset(&arm), (11.0, 6.0));
    }

    #[test]
    fn descendants_are_counted() {
        let (root, _body, _arm) = build_arm();
        assert_eq!(count_descendants(&root), 2);
    }

    /// TRAP 1: the borrow checker went home; RefCell stands guard alone,
    /// and its weapon is panicking in production. After your arena
    /// refactor, aliasing questions become plain-old index reads and this
    /// entire failure mode ceases to exist.
    #[test]
    #[should_panic(expected = "already mutably borrowed")]
    fn refcell_panics_at_runtime() {
        let (_root, _body, arm) = build_arm();
        let _ = nudge_and_report(&arm, 1.0, 1.0);
    }

    /// TRAP 2: a material index walks into a mesh lookup. usize is usize.
    /// Compiles fine; returns garbage (or panics, depending on the day).
    /// After your refactor, `MeshId` and `MaterialId` should be distinct
    /// types and this should not compile.
    #[test]
    fn wrong_arena_wrong_data() {
        let mut assets = Assets::default();
        let _cube = assets.add_mesh("cube", 12);
        let _sphere = assets.add_mesh("sphere", 960);
        let gold = assets.add_material("gold");

        // Meant to look up the gold material's... wait, this is mesh_tris.
        // `gold` is 0, so we get the cube's triangle count. Silently.
        assert_eq!(mesh_tris(&assets, gold), 12); // "passes" 🙃
    }
}
