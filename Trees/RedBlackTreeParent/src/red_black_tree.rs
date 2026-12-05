//! Red-Black Tree (each node has a parent field).
//!
//! Nodes are stored in an arena (`Vec<RBTreeNode>`) and refer to each other by `NodeId`
//! (the C version uses raw `left`, `right` and `parent` pointers).

use std::sync::atomic::{AtomicI64, Ordering};

pub type NodeId = u32;
pub type TreeNodeKeyTy = i64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeColor {
    Red,
    Black,
}

pub struct RBTreeNode {
    pub k: TreeNodeKeyTy,
    pub color: NodeColor,
    pub left: Option<NodeId>,
    pub right: Option<NodeId>,
    pub parent: Option<NodeId>,
}

//////////////////////////////// RBTree  /////////////////////////////////////////////////////////

pub struct RBTree {
    nodes: Vec<RBTreeNode>,
    free_list: Vec<NodeId>,
    root: Option<NodeId>,
}

static LEFT_ROTATION_COUNT: AtomicI64 = AtomicI64::new(0);
static RIGHT_ROTATION_COUNT: AtomicI64 = AtomicI64::new(0);

pub fn get_left_rotation_count() -> i64 {
    LEFT_ROTATION_COUNT.load(Ordering::Relaxed)
}

pub fn get_right_rotation_count() -> i64 {
    RIGHT_ROTATION_COUNT.load(Ordering::Relaxed)
}

impl Default for RBTree {
    fn default() -> Self {
        Self::new()
    }
}

impl RBTree {
    pub fn new() -> Self {
        RBTree { nodes: Vec::new(), free_list: Vec::new(), root: None }
    }

    pub fn root(&self) -> Option<NodeId> {
        self.root
    }

    pub fn node(&self, id: NodeId) -> &RBTreeNode {
        &self.nodes[id as usize]
    }

    fn n(&mut self, id: NodeId) -> &mut RBTreeNode {
        &mut self.nodes[id as usize]
    }

    //////////////////////////////// RBTreeNode //////////////////////////////////////////////////////

    fn create_node(&mut self, k: TreeNodeKeyTy, c: NodeColor) -> NodeId {
        let node = RBTreeNode { k, color: c, left: None, right: None, parent: None };
        if let Some(id) = self.free_list.pop() {
            self.nodes[id as usize] = node;
            id
        } else {
            self.nodes.push(node);
            (self.nodes.len() - 1) as NodeId
        }
    }

    fn free_node(&mut self, id: NodeId) {
        self.free_list.push(id);
    }

    fn is_red(&self, id: Option<NodeId>) -> bool {
        matches!(id, Some(x) if self.node(x).color == NodeColor::Red)
    }

    fn has_red_child(&self, id: NodeId) -> bool {
        self.is_red(self.node(id).left) || self.is_red(self.node(id).right)
    }

    fn is_on_left(&self, id: NodeId) -> bool {
        let p = self.node(id).parent.expect("node has a parent");
        self.node(p).left == Some(id)
    }

    // FIXME: if the node has a value, both the key-value pair should be swapped.
    fn swap_keys(&mut self, a: NodeId, b: NodeId) {
        let tmp = self.node(a).k;
        self.n(a).k = self.node(b).k;
        self.n(b).k = tmp;
    }

    fn get_successor(&self, id: NodeId) -> NodeId {
        let mut cur = id;
        while let Some(l) = self.node(cur).left {
            cur = l;
        }
        cur
    }

    fn get_sibling(&self, id: NodeId) -> Option<NodeId> {
        let p = self.node(id).parent?;
        if self.is_on_left(id) {
            self.node(p).right
        } else {
            self.node(p).left
        }
    }

    fn get_uncle(&self, id: NodeId) -> Option<NodeId> {
        let p = self.node(id).parent?;
        let g = self.node(p).parent?;
        if self.is_on_left(p) {
            self.node(g).right
        } else {
            self.node(g).left
        }
    }

    /*
        -----------------------------------------------------------------------
          Before rotation                After left rotation
        -----------------------------------------------------------------------
                  .                             .
                  .                             .
                  .                             .
                  V                             V
                NodeA                         NodeC
                    \                         /   \
                   NodeC                  NodeA   Node0
                   /   \                      \
               NodeB   Node0                  NodeB
             (or NULL)                        (or NULL)
        -----------------------------------------------------------------------
     */
    fn left_rotate(&mut self, a: NodeId) {
        let c = self.node(a).right.unwrap();
        let b = self.node(c).left;
        // root
        if Some(a) == self.root {
            self.root = Some(c);
        }
        // NodeC
        let ap = self.node(a).parent;
        self.n(c).parent = ap;
        self.n(c).left = Some(a);
        if let Some(ap) = ap {
            if self.node(ap).left == Some(a) {
                self.n(ap).left = Some(c);
            } else {
                self.n(ap).right = Some(c);
            }
        }
        // NodeA
        self.n(a).parent = Some(c);
        self.n(a).right = b;
        // NodeB, if it is not NULL
        if let Some(b) = b {
            self.n(b).parent = Some(a);
        }
        LEFT_ROTATION_COUNT.fetch_add(1, Ordering::Relaxed);
    }

    /*
        ------------------------------------------------------------------------
          Before rotation                           After right rotation
        ------------------------------------------------------------------------
                  .                                        .
                  .                                        .
                  .                                        .
                  V                                        V
                NodeC                                    NodeA
               /                                         /    \
            NodeA                                     Node0   NodeC
            /   \                                             /
         Node0   NodeB (or NULL)                            NodeB (or NULL)
        ------------------------------------------------------------------------
     */
    fn right_rotate(&mut self, c: NodeId) {
        let a = self.node(c).left.unwrap();
        let b = self.node(a).right;
        // root
        if Some(c) == self.root {
            self.root = Some(a);
        }
        // NodeA
        let cp = self.node(c).parent;
        self.n(a).parent = cp;
        if let Some(cp) = cp {
            if self.node(cp).left == Some(c) {
                self.n(cp).left = Some(a);
            } else {
                self.n(cp).right = Some(a);
            }
        }
        self.n(a).right = Some(c);
        // NodeC
        self.n(c).parent = Some(a);
        self.n(c).left = b;
        // NodeB
        if let Some(b) = b {
            self.n(b).parent = Some(c);
        }
        RIGHT_ROTATION_COUNT.fetch_add(1, Ordering::Relaxed);
    }

    /*
        node is either the newly-inserted red node or a grandparent converted from black to red
        in fixing its grandchild's red-uncle red-red violation.
     */
    fn fix_red_red(&mut self, node: NodeId) {
        use NodeColor::*;
        if Some(node) == self.root {
            self.n(node).color = Black;
            return;
        }
        let parent = self.node(node).parent.unwrap();

        if self.node(parent).color == Red {
            let grand_parent = self.node(parent).parent.unwrap();
            let uncle = self.get_uncle(node);
            if self.is_red(uncle) {
                // red uncle
                self.n(parent).color = Black;
                self.n(uncle.unwrap()).color = Black;
                self.n(grand_parent).color = Red;
                self.fix_red_red(grand_parent);
            } else {
                // black uncle (null is treated as black)
                if self.is_on_left(parent) {
                    if self.is_on_left(node) {
                        /*
                            Left-Left
                            ------------------------------------------------------------------------
                              Before fixing                 After fixing (one rotation + recoloring)
                            ------------------------------------------------------------------------
                                 grandParent (black)                         parent(black)
                                   /                                         /    \
                                parent (red)                       pNode (red)  grandParent(red)
                                /
                             pNode (red)
                            ------------------------------------------------------------------------
                         */
                        self.right_rotate(grand_parent);
                        self.n(parent).color = Black;
                        self.n(grand_parent).color = Red;
                    } else {
                        /*
                            Left-Right
                            ------------------------------------------------------------------------
                              Before fixing                  After fixing (two rotations + recoloring)
                            ------------------------------------------------------------------------
                                 grandParent (black)                       pNode (black)
                                   /                                         /    \
                                parent (red)                       parent(red)    grandParent(red)
                                   \
                                   pNode (red)
                            ------------------------------------------------------------------------
                         */
                        self.left_rotate(parent);
                        self.right_rotate(grand_parent);
                        self.n(node).color = Black;
                        self.n(grand_parent).color = Red;
                    }
                } else if self.is_on_left(node) {
                    /*
                        Right-Left
                        ------------------------------------------------------------------------
                          Before fixing                  After fixing (two rotations + recoloring)
                        ------------------------------------------------------------------------
                             grandParent (black)                        pNode (black)
                                   \                                         /    \
                                 parent (red)                   grandParent(red)   parent(red)
                                  /
                               pNode (red)
                        ------------------------------------------------------------------------
                     */
                    self.right_rotate(parent);
                    self.left_rotate(grand_parent);
                    self.n(node).color = Black;
                    self.n(grand_parent).color = Red;
                } else {
                    /*
                        Right-Right
                        ------------------------------------------------------------------------
                          Before fixing                 After fixing (one rotation + recoloring)
                        ------------------------------------------------------------------------
                             grandParent (black)                         parent(black)
                                   \                                         /    \
                                  parent (red)                 grandParent(red)   pNode (red)
                                     \
                                    pNode (red)
                        ------------------------------------------------------------------------
                     */
                    self.left_rotate(grand_parent);
                    self.n(parent).color = Black;
                    self.n(grand_parent).color = Red;
                }
            }
        }
    }

    /*
        node is a node marked as double black indicating where the imbalance occurs.
        It can either be the node to be deleted or its ancestor when the imbalance propagated
        from bottom to up.
     */
    fn fix_double_black(&mut self, node: NodeId) {
        use NodeColor::*;
        if Some(node) == self.root {
            return;
        }
        let sibling = self.get_sibling(node).expect("sibling != NULL");
        let parent = self.node(node).parent.unwrap();

        assert!(self.node(node).color == Black);
        if self.node(sibling).color == Red {
            /*
                Since pNode is black and sibling is red, we have the following constraints.

                1 sibling must have two black nephews (not NULL)
                2 parent is BLACK
             */
            assert!(self.node(parent).color == Black);
            assert!(matches!(self.node(sibling).left, Some(x) if self.node(x).color == Black));
            assert!(matches!(self.node(sibling).right, Some(x) if self.node(x).color == Black));
            if self.is_on_left(sibling) {
                /*
                    ------------------------------------------------------------------------
                      Before fixing                 After fixing (one rotation + recoloring)
                    ------------------------------------------------------------------------
                           parent (B)                              sibling (B)
                            /    \                                 /    \
                     sibling (R)  pNode (B)                           parent (R)
                           \                                             /    \
                        nephew (B)                                 nephew (B)   pNode (B)
                    ------------------------------------------------------------------------
                 */
                self.right_rotate(parent);
            } else {
                /*
                    ------------------------------------------------------------------------
                      Before fixing                 After fixing (one rotation + recoloring)
                    ------------------------------------------------------------------------
                          parent (B)                                  sibling (B)
                           /    \                                     /
                     pNode (B)    sibling (R)                   parent (R)
                                 /                                 /  \
                              nephew (B)                   pNode (B)   nephew (B)
                    ------------------------------------------------------------------------
                 */
                self.left_rotate(parent);
            }
            self.n(parent).color = Red;
            self.n(sibling).color = Black;
            /*
                After left/right rotation,
                the red-sibling problem has been converted to the black-sibling and red-parent problem.
             */
            self.fix_double_black(node);
        } else if self.has_red_child(sibling) {
            // the imbalance of black height can be fixed locally
            if self.is_red(self.node(sibling).left) {
                let nephew = self.node(sibling).left.unwrap();
                // one red nephew is on the sibling's left (one or two red nephews)
                if self.is_on_left(sibling) {
                    /*
                        ------------------------------------------------------------------------
                          Before fixing                 After fixing (one rotation + recoloring)
                        ------------------------------------------------------------------------
                                   parent                            sibling
                                /         \                        /         \
                          sibling (B)     pNode (B)          nephew (B)       parent (B)
                              /                                                 \
                          nephew (R)                                          pNode(B)
                        ------------------------------------------------------------------------
                     */
                    self.right_rotate(parent);
                    self.n(nephew).color = Black;
                    self.n(sibling).color = self.node(parent).color;
                    self.n(parent).color = Black;
                } else {
                    /*
                        ------------------------------------------------------------------------
                          Before fixing                 After fixing (two rotation + recoloring)
                        ------------------------------------------------------------------------
                                   parent                            nephew
                                /         \                        /         \
                          pNode (B)     sibling (B)           parent (B)     sibling (B)
                                        /                       /
                                     nephew (R)             pNode(B)
                        ------------------------------------------------------------------------
                     */
                    self.right_rotate(sibling);
                    self.left_rotate(parent);
                    self.n(nephew).color = self.node(parent).color;
                    self.n(parent).color = Black;
                }
            } else {
                let nephew = self.node(sibling).right.unwrap();
                // the only red nephew is on the sibling's right
                if self.is_on_left(sibling) {
                    /*
                        ------------------------------------------------------------------------
                          Before fixing                 After fixing (two rotations + recoloring)
                        ------------------------------------------------------------------------
                                   parent                            nephew
                                /         \                        /         \
                          sibling (B)    pNode (B)           sibling (B)     parent (B)
                                \                                               \
                                nephew (R)                                     pNode (B)
                        ------------------------------------------------------------------------
                     */
                    self.left_rotate(sibling);
                    self.right_rotate(parent);
                    self.n(nephew).color = self.node(parent).color;
                    self.n(parent).color = Black;
                } else {
                    /*
                        ------------------------------------------------------------------------
                          Before fixing                 After fixing (one rotation + recoloring)
                        ------------------------------------------------------------------------
                                   parent                            sibling
                                /         \                        /         \
                          pNode (B)     sibling (B)           parent (B)     nephew (B)
                                            \                    /
                                          nephew (R)          pNode(B)
                        ------------------------------------------------------------------------
                     */
                    self.left_rotate(parent);
                    self.n(nephew).color = Black;
                    self.n(sibling).color = self.node(parent).color;
                    self.n(parent).color = Black;
                }
            }
        } else {
            // no red nephew
            self.n(sibling).color = Red;
            if self.node(parent).color == Black {
                self.fix_double_black(parent);
            } else {
                // compensate the loss of black height in its children
                self.n(parent).color = Black;
            }
        }
    }

    /*
        node is the node to be deleted.
     */
    fn delete_node(&mut self, node: NodeId) {
        let parent = self.node(node).parent;
        let (l, r) = (self.node(node).left, self.node(node).right);

        match (l, r) {
            (None, None) => {
                // node has no child
                if Some(node) == self.root {
                    self.root = None;
                } else {
                    if self.node(node).color == NodeColor::Black {
                        // Need to fix double black when deleting a black node
                        self.fix_double_black(node);
                    }
                    // detach from its parent
                    let parent = self.node(node).parent.unwrap();
                    if self.is_on_left(node) {
                        self.n(parent).left = None;
                    } else {
                        self.n(parent).right = None;
                    }
                }
                self.free_node(node);
            }
            (Some(_), Some(r)) => {
                // node has two children
                /*
                    replacement is node's in-order successor, the left-most node in node's right subtree.
                    So, replacement has no more than one child.
                    After swapping, a two-child problem is converted into one-child or zero-child problem.
                 */
                let replacement = self.get_successor(r);
                self.swap_keys(replacement, node);
                assert!(!(self.node(replacement).left.is_some() && self.node(replacement).right.is_some()));
                self.delete_node(replacement);
            }
            (Some(rep), None) | (None, Some(rep)) => {
                // node has only one child.
                /*
                    According to the red-black tree's properties, it means that

                    1 node's color must be black.
                    2 Its child's color must be RED when node has only one child.
                    3 There are only two nodes in the subtree pointed to by node.
                 */
                assert!(self.node(node).color == NodeColor::Black);
                assert!(self.node(rep).color == NodeColor::Red);

                if Some(node) == self.root {
                    // After deletion, there will be only one node.
                    self.n(node).k = self.node(rep).k;
                    self.n(node).left = None;
                    self.n(node).right = None;
                    self.free_node(rep);
                } else {
                    /*
                        node is not root.
                        So its parent is not NULL.
                        Replace node with replacement
                     */
                    let parent = parent.unwrap();
                    if self.is_on_left(node) {
                        self.n(parent).left = Some(rep);
                    } else {
                        self.n(parent).right = Some(rep);
                    }
                    self.free_node(node);
                    self.n(rep).parent = Some(parent);
                    self.n(rep).color = NodeColor::Black;
                }
            }
        }
    }

    fn inorder_traverse(&self, p: Option<NodeId>, out: &mut String) {
        if let Some(id) = p {
            self.inorder_traverse(self.node(id).left, out);
            out.push_str(&format!("{} ", self.node(id).k));
            self.inorder_traverse(self.node(id).right, out);
        }
    }

    /*
        If k is found
            return the node which contains k (e.g., see delete()).
        else
            return the last node while traversing (e.g., see insert()).
     */
    pub fn search(&self, k: TreeNodeKeyTy) -> Option<NodeId> {
        let mut cur = self.root?;
        loop {
            let n = self.node(cur);
            if k < n.k {
                match n.left {
                    Some(l) => cur = l,
                    None => break,
                }
            } else if k == n.k {
                break;
            } else {
                match n.right {
                    Some(r) => cur = r,
                    None => break,
                }
            }
        }
        Some(cur)
    }

    pub fn insert(&mut self, k: TreeNodeKeyTy) {
        match self.search(k) {
            None => {
                let id = self.create_node(k, NodeColor::Black);
                self.root = Some(id);
            }
            Some(p) => {
                if self.node(p).k == k {
                    return;
                }
                // create new_node and insert it into p
                let new_node = self.create_node(k, NodeColor::Red);
                self.n(new_node).parent = Some(p);
                if k < self.node(p).k {
                    self.n(p).left = Some(new_node);
                } else {
                    self.n(p).right = Some(new_node);
                }
                // Fix violations
                self.fix_red_red(new_node);
            }
        }
    }

    pub fn delete(&mut self, k: TreeNodeKeyTy) {
        let Some(p) = self.search(k) else {
            return;
        };
        if self.node(p).k != k {
            return;
        }
        self.delete_node(p);
    }

    pub fn print_in_order(&self) {
        let mut s = String::new();
        self.inorder_traverse(self.root, &mut s);
        println!("{}", s);
    }

    ///////////////////////////////////////////// is_rb_tree() //////////////////////////////////

    pub fn black_height(&self, p: Option<NodeId>) -> i64 {
        if let Some(id) = p {
            let left_len = self.black_height(self.node(id).left);
            let right_len = self.black_height(self.node(id).right);
            assert_eq!(left_len, right_len);
            if self.node(id).color == NodeColor::Black {
                1 + left_len
            } else {
                left_len
            }
        } else {
            0
        }
    }

    fn check_rb_tree(&self, p: Option<NodeId>) -> bool {
        if let Some(id) = p {
            // Property 2: a node is either BLACK or RED (guaranteed by the NodeColor enum)

            if self.node(id).color == NodeColor::Red {
                // Property 3: a red node shouldn't have any red child.
                if self.has_red_child(id) {
                    return false;
                }
            }
            let (l, r) = (self.node(id).left, self.node(id).right);
            // Property 4: The left and right subtrees have the same black height.
            if self.black_height(l) != self.black_height(r) {
                return false;
            }

            // Property 5: All null nodes are black.

            // Recursively check left and right subtrees
            if !self.check_rb_tree(l) || !self.check_rb_tree(r) {
                return false;
            }
        }
        true
    }

    /*
        This function returns true when root is a legal RB tree.

        This function can be improved by using a table black_height[].
     */
    pub fn is_rb_tree(&self) -> bool {
        if let Some(r) = self.root {
            // Property 1: the root is black.
            if self.node(r).color != NodeColor::Black {
                return false;
            }
            // Check other properties
            self.check_rb_tree(Some(r))
        } else {
            true
        }
    }
}
