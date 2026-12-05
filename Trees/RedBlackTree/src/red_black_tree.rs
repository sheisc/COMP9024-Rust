//! Red-Black Tree (without a parent field in each node).
//!
//! The C version manipulates `RBTreeNodePtr *pNodePtr` (a pointer to the link which
//! points to a sub-tree) so that rotations can update the parent's link in place.
//! In this Rust port the nodes live in an arena (`Vec<RBTreeNode>`) and are addressed by
//! `NodeId`; a `Link` names the slot (the root pointer, or the left/right field of a node)
//! that plays the role of `pNodePtr`.

use crate::rb_tree2dot::rb_tree_gen_one_image;

pub type NodeId = u32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeColor {
    Red,   // 0
    Black, // 1
}

// Node value
#[derive(Clone, Copy, Debug)]
pub struct NodeValue {
    // value of an integer, e.g., 2024
    pub num_val: i64,
}

pub struct RBTreeNode {
    // left subtree
    pub left: Option<NodeId>,
    // right subtree
    pub right: Option<NodeId>,
    // The value of a binary tree node
    pub value: NodeValue,
    // For testing and algorithm visualization
    // Speed up check_rb_tree()
    pub black_height: i32,
    // red or black
    pub color: NodeColor,
    // whether this node has been visited
    pub visited: bool,
}

/// The equivalent of `RBTreeNodePtr *pNodePtr` in the C code.
#[derive(Clone, Copy)]
pub enum Link {
    Root,
    Left(NodeId),
    Right(NodeId),
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum DoubleBlackState {
    // no violation in deletion or fixed
    NoDoubleBlack,
    // violation in deletion propagated from its left child
    DoubleBlackFromLeft,
    // violation in deletion propagated from its right child
    DoubleBlackFromRight,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum TraversalDirection {
    // the node being visited is a left node
    TurnLeft,
    // the node being visited is a right node
    TurnRight,
}

const ILLEGAL_TREE_HEIGHT: i32 = -1;

const GRAPH_NAME: &str = "RBTree";
const INSERT_FILE_NAME: &str = "images/RBTree1Insert";
const DELETE_FILE_NAME: &str = "images/RBTree2Delete";

/*
    The cases in fix_violations_in_insertion():

    e.g., RedParentRedUncle_RXXX represents

                Grandparent
                 /     \
                /       \
        Red Parent     Red Uncle
            /
           /
        Red Child (inserted)
 */
#[allow(non_camel_case_types)]
#[derive(PartialEq, Eq, Clone, Copy)]
enum RBTreeNodeState {
    // R + R
    RedParentRedUncle_RXXX, // red parent, red uncle, left red child
    RedParentRedUncle_XRXX, // red parent, red uncle, right red child
    RedUncleRedParent_XXRX, // red uncle, red parent, left red child
    RedUncleRedParent_XXXR, // red uncle, red parent, right red child
    // R + B
    RedParentBlackUncle_RXXX, // red parent, black uncle, left red child
    RedParentBlackUncle_XRXX, // red parent, black uncle, right red child
    BlackUncleRedParent_XXRX, // black uncle, red parent, left red child
    BlackUncleRedParent_XXXR, // black uncle, red parent, right red child
    // other: e.g., B + B
    OtherRBState,
}

pub struct RBTree {
    nodes: Vec<RBTreeNode>,
    free_list: Vec<NodeId>,
    pub root: Option<NodeId>,
    // whether to generate intermediate images in inserting or deleting nodes
    has_intermediate_images: bool,
}

impl Default for RBTree {
    fn default() -> Self {
        Self::new()
    }
}

impl RBTree {
    /// CreateRBTree(): an empty tree
    pub fn new() -> Self {
        RBTree { nodes: Vec::new(), free_list: Vec::new(), root: None, has_intermediate_images: false }
    }

    // for debugging
    pub fn set_intermediate_images(&mut self, enable: bool) {
        self.has_intermediate_images = enable;
    }

    pub fn node(&self, id: NodeId) -> &RBTreeNode {
        &self.nodes[id as usize]
    }

    fn node_mut(&mut self, id: NodeId) -> &mut RBTreeNode {
        &mut self.nodes[id as usize]
    }

    fn get(&self, link: Link) -> Option<NodeId> {
        match link {
            Link::Root => self.root,
            Link::Left(p) => self.node(p).left,
            Link::Right(p) => self.node(p).right,
        }
    }

    fn set(&mut self, link: Link, v: Option<NodeId>) {
        match link {
            Link::Root => self.root = v,
            Link::Left(p) => self.node_mut(p).left = v,
            Link::Right(p) => self.node_mut(p).right = v,
        }
    }

    fn create_node(&mut self, num_val: i64) -> NodeId {
        let node = RBTreeNode {
            left: None,
            right: None,
            value: NodeValue { num_val },
            black_height: ILLEGAL_TREE_HEIGHT,
            color: NodeColor::Red,
            visited: false,
        };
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

    fn set_color(&mut self, id: NodeId, color: NodeColor) {
        self.node_mut(id).color = color;
    }

    // GEN_ONE_IMAGE(comment, nodeKey)
    fn gen_one_image(&self, file_name: &str, cnt: &mut i64, comment: &str, node_key: i64) {
        if self.has_intermediate_images {
            *cnt += 1;
            rb_tree_gen_one_image(self, GRAPH_NAME, file_name, *cnt, comment, node_key);
        }
    }

    pub fn has_red_left(&self, id: NodeId) -> bool {
        matches!(self.node(id).left, Some(l) if self.node(l).color == NodeColor::Red)
    }

    pub fn has_black_left(&self, id: NodeId) -> bool {
        match self.node(id).left {
            None => true,
            Some(l) => self.node(l).color == NodeColor::Black,
        }
    }

    pub fn has_red_right(&self, id: NodeId) -> bool {
        matches!(self.node(id).right, Some(r) if self.node(r).color == NodeColor::Red)
    }

    pub fn has_black_right(&self, id: NodeId) -> bool {
        match self.node(id).right {
            None => true,
            Some(r) => self.node(r).color == NodeColor::Black,
        }
    }

    fn get_node_state(&self, p: NodeId) -> RBTreeNodeState {
        use RBTreeNodeState::*;
        let n = self.node(p);
        if self.has_red_left(p) && self.has_red_right(p) {
            let (l, r) = (n.left.unwrap(), n.right.unwrap());
            if self.has_red_left(l) {
                return RedParentRedUncle_RXXX;
            } else if self.has_red_right(l) {
                return RedParentRedUncle_XRXX;
            } else if self.has_red_left(r) {
                return RedUncleRedParent_XXRX;
            } else if self.has_red_right(r) {
                return RedUncleRedParent_XXXR;
            }
        } else if self.has_red_left(p) && self.has_black_right(p) {
            let l = n.left.unwrap();
            if self.has_red_left(l) {
                return RedParentBlackUncle_RXXX;
            } else if self.has_red_right(l) {
                return RedParentBlackUncle_XRXX;
            }
        } else if self.has_black_left(p) && self.has_red_right(p) {
            let r = n.right.unwrap();
            if self.has_red_left(r) {
                return BlackUncleRedParent_XXRX;
            } else if self.has_red_right(r) {
                return BlackUncleRedParent_XXXR;
            }
        }
        OtherRBState
    }

    /////////////////////////////////// Red-Black Tree ///////////////////////////////////////////

    fn reset_black_height(&mut self, p: Option<NodeId>) {
        if let Some(id) = p {
            self.node_mut(id).black_height = ILLEGAL_TREE_HEIGHT;
            let (l, r) = (self.node(id).left, self.node(id).right);
            self.reset_black_height(l);
            self.reset_black_height(r);
        }
    }

    pub fn black_height(&mut self, p: Option<NodeId>) -> i64 {
        if let Some(id) = p {
            if self.node(id).black_height != ILLEGAL_TREE_HEIGHT {
                return self.node(id).black_height as i64;
            }
            let (l, r) = (self.node(id).left, self.node(id).right);
            let left_len = self.black_height(l);
            let right_len = self.black_height(r);
            assert_eq!(left_len, right_len);
            let h = if self.node(id).color == NodeColor::Black { 1 + left_len } else { left_len };
            self.node_mut(id).black_height = h as i32;
            h
        } else {
            0
        }
    }

    // Ignore node color
    pub fn real_height(&self, p: Option<NodeId>) -> i64 {
        if let Some(id) = p {
            let left_len = self.real_height(self.node(id).left);
            let right_len = self.real_height(self.node(id).right);
            left_len.max(right_len) + 1
        } else {
            0
        }
    }

    pub fn in_order_traversal(&self, p: Option<NodeId>, visit: &mut dyn FnMut(&RBTreeNode)) {
        if let Some(id) = p {
            self.in_order_traversal(self.node(id).left, visit);
            visit(self.node(id));
            self.in_order_traversal(self.node(id).right, visit);
        }
    }

    /*
        ------------------------------------------------------------------------
          Before rotation                           After right rotation
        ------------------------------------------------------------------------
              *pNodePtr                                *pNodePtr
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
    fn right_rotate(&mut self, link: Link) {
        let c = self.get(link).unwrap();
        let a = self.node(c).left.unwrap();
        let b = self.node(a).right;
        self.node_mut(a).right = Some(c);
        self.node_mut(c).left = b;
        self.set(link, Some(a));
    }

    /*
        -----------------------------------------------------------------------
          Before rotation                After left rotation
        -----------------------------------------------------------------------
              *pNodePtr                     *pNodePtr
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
    fn left_rotate(&mut self, link: Link) {
        let a = self.get(link).unwrap();
        let c = self.node(a).right.unwrap();
        let b = self.node(c).left;
        self.node_mut(c).left = Some(a);
        self.node_mut(a).right = b;
        self.set(link, Some(c));
    }

    //////////////////////////////////////////  insert() //////////////////////////////////////////////

    /*
        The unbalance might be propagated upward.
     */
    fn fix_violations_in_insertion(&mut self, link: Link, cnt: &mut i64) {
        use NodeColor::*;
        use RBTreeNodeState::*;
        let fname = INSERT_FILE_NAME;
        let p = self.get(link).unwrap();
        let state = self.get_node_state(p);
        if state == OtherRBState {
            return;
        }
        let key = self.node(p).value.num_val;
        match state {
            RedParentRedUncle_RXXX | RedParentRedUncle_XRXX | RedUncleRedParent_XXRX | RedUncleRedParent_XXXR => {
                self.gen_one_image(
                    fname,
                    cnt,
                    "red uncle + black grandparent:\nafter coloring, propagate it upwards to",
                    key,
                );
                /*
                    RedParentRedUncle_RXXX:
                    (Other three cases omitted)

                    -----------------------------------------------------------------------
                            Initial                        After recoloring
                    -----------------------------------------------------------------------

                         (*pNodePtr)                         (*pNodePtr)
                             |                                   |
                             |                                   |
                             V                                   V
                            Node (B)                         Node (R)
                          /      \                            /      \
                         /        \                          /        \
                     Red Parent    Red Uncle         Red Parent (B)    Red Uncle (B)
                       /                                   /
                      /                                   /
                    Red Child (inserted)            Red Child

                    -----------------------------------------------------------------------
                 */
                self.set_color(p, Red);
                let (l, r) = (self.node(p).left.unwrap(), self.node(p).right.unwrap());
                self.set_color(l, Black);
                self.set_color(r, Black);
            }
            RedParentBlackUncle_RXXX => {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black right uncle + black grandparent:\nright rotation and coloring, to fix the red-red violation at the RXXX grandchild of",
                    key,
                );
                /*
                    -----------------------------------------------------------------------
                          Initial                   After right rotation and recoloring
                    -----------------------------------------------------------------------

                         (*pNodePtr)                         (*pNodePtr)
                             |                                   |
                             |                                   |
                             V                                   V
                           Node (B)                          Red Parent (B)
                          /      \                            /      \
                         /        \                          /        \
                    Red Parent   Black Uncle         Red Child      Node (R)
                       /         (null)                                  \
                      /                                                   \
                    Red Child                                        Black Uncle (null)
                    (inserted)
                    -----------------------------------------------------------------------
                 */
                self.right_rotate(link);
                let top = self.get(link).unwrap();
                self.set_color(top, Black);
                let r = self.node(top).right.unwrap();
                self.set_color(r, Red);
            }
            RedParentBlackUncle_XRXX => {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black right uncle + black grandparent:\nLR rotations and coloring, to fix the red-red violation at the XRXX grandchild of",
                    key,
                );
                /*
                    ------------------------------------------------------------------------------------------------------
                          Initial                      After left rotation         After right rotation and recoloring
                    ------------------------------------------------------------------------------------------------------

                         (*pNodePtr)                        (*pNodePtr)                      (*pNodePtr)
                             |                                  |                                |
                             |                                  |                                |
                             V                                  V                                V
                           Node (B)                           Node (B)                       Red Child (B)
                          /      \                           /      \                         /      \
                         /        \                         /        \                       /        \
                    Red Parent   Black Uncle           Red Child   Black Uncle      Red Parent      Node (R)
                         \       (null)                   /         (null)                               \
                          \                              /                                                \
                          Red Child                 Red Parent                                     Black Uncle (null)
                          (inserted)
                    ------------------------------------------------------------------------------------------------------
                 */
                self.left_rotate(Link::Left(p));
                let lk = self.node(self.node(p).left.unwrap()).value.num_val;
                self.gen_one_image(fname, cnt, "After left rotation", lk);

                self.right_rotate(link);
                let top = self.get(link).unwrap();
                self.set_color(top, Black);
                let r = self.node(top).right.unwrap();
                self.set_color(r, Red);
            }
            BlackUncleRedParent_XXRX => {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black left uncle + black grandparent:\nRL rotations and coloring, to fix the red-red violation at the XXRX grandchild of",
                    key,
                );
                /*
                    ------------------------------------------------------------------------------------------------------
                          Initial                       After right rotation          After left rotation and recoloring
                    ------------------------------------------------------------------------------------------------------

                         (*pNodePtr)                        (*pNodePtr)                      (*pNodePtr)
                             |                                  |                                |
                             |                                  |                                |
                             V                                  V                                V
                            Node (B)                           Node (B)                        Red Child (B)
                          /      \                           /      \                          /      \
                         /        \                         /        \                        /        \
                    Black Uncle   Red Parent           Black Uncle   Red Child             Node (R)    Red Parent
                     (null)       /                      (null)        \                    /
                                 /                                      \                  /
                             Red Child                                Red Parent      Black Uncle
                             (inserted)                                                  (null)
                    ------------------------------------------------------------------------------------------------------
                 */
                self.right_rotate(Link::Right(p));
                let rk = self.node(self.node(p).right.unwrap()).value.num_val;
                self.gen_one_image(fname, cnt, "After right rotation", rk);

                self.left_rotate(link);
                let top = self.get(link).unwrap();
                self.set_color(top, Black);
                let l = self.node(top).left.unwrap();
                self.set_color(l, Red);
            }
            BlackUncleRedParent_XXXR => {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black left uncle + black grandparent:\nleft rotation and coloring, to fix the red-red violation at the XXXR grandchild of",
                    key,
                );
                /*
                    -----------------------------------------------------------------------
                          Initial                    After left rotation and recoloring
                    -----------------------------------------------------------------------

                         (*pNodePtr)                         (*pNodePtr)
                             |                                   |
                             |                                   |
                             V                                   V
                           Node (B)                          Red Parent (B)
                          /      \                            /      \
                         /        \                          /        \
                    Black Uncle   Red Parent           Node (R)      Red Child
                      (null)         \                      /
                                      \                    /
                                   Red Child         Black Uncle (null)
                                   (inserted)
                    -----------------------------------------------------------------------
                 */
                self.left_rotate(link);
                let top = self.get(link).unwrap();
                self.set_color(top, Black);
                let l = self.node(top).left.unwrap();
                self.set_color(l, Red);
            }
            OtherRBState => {}
        }
        self.gen_one_image(fname, cnt, "After fixing the red-red violation at the grandchild of", key);
    }

    fn recursive_insert(&mut self, link: Link, num_val: i64, cnt: &mut i64) {
        match self.get(link) {
            None => {
                let id = self.create_node(num_val);
                self.set(link, Some(id));
            }
            Some(p) => {
                // on stack
                self.node_mut(p).visited = true;
                let v = self.node(p).value.num_val;
                if num_val < v {
                    self.recursive_insert(Link::Left(p), num_val, cnt);
                } else if num_val > v {
                    self.recursive_insert(Link::Right(p), num_val, cnt);
                } else {
                    // If num_val is already in the binary search tree, do nothing.
                    // off stack
                    self.node_mut(p).visited = false;
                    return;
                }
                // The inserted node is RED node.
                self.fix_violations_in_insertion(link, cnt);
                // off stack
                self.node_mut(p).visited = false;
            }
        }
    }

    pub fn insert(&mut self, num_val: i64, cnt: &mut i64) {
        self.recursive_insert(Link::Root, num_val, cnt);
        let r = self.root.unwrap();
        self.set_color(r, NodeColor::Black);
    }

    //////////////////////////////////////////  delete() //////////////////////////////////////////////

    fn max_value_node(&self, root: Option<NodeId>) -> Option<NodeId> {
        let mut cur = root;
        // Get the right-most node
        while let Some(c) = cur {
            match self.node(c).right {
                Some(r) => cur = Some(r),
                None => break,
            }
        }
        cur
    }

    /*
        The unbalance can be fixed in this function.
     */
    fn fix_red_right_sibling_in_deletion(&mut self, link: Link, cnt: &mut i64) -> bool {
        let fname = DELETE_FILE_NAME;
        let p = self.get(link).unwrap();
        let key = self.node(p).value.num_val;
        self.gen_one_image(
            fname,
            cnt,
            "red right sibling + black parent:\nleft rotation and coloring, to convert it into a black-sibling-red-parent violation",
            key,
        );
        // sibling will become a black grandparent
        let r = self.node(p).right.unwrap();
        self.set_color(r, NodeColor::Black);
        self.set_color(p, NodeColor::Red);
        /*
            -----------------------------------------------------------------------
                      Initial                      After left rotation + coloring
            -----------------------------------------------------------------------

                      (*pNodePtr)                              (*pNodePtr)
                          |                                        |
                          |                                        |
                          V                                        V
                      Node (B)                                Sibling (B)
                      /      \                                 /        \
                     /        \                               /          \
            Deleted (B)     Sibling (R)                  Node (R)      Black2
                             /      \                    /     \
                            /        \                  /       \
                        Black1       Black2       Deleted (B)    Black1

            =======================================================================
            Black1 and Black2 may have 0, 1, or 2 red children.

            The red-black tree needs to be rebalanced later.
            -----------------------------------------------------------------------
         */
        self.left_rotate(link);
        self.gen_one_image(
            fname,
            cnt,
            "After left rotation and coloring,\na black-sibling-red-parent violation at the left child of",
            key,
        );
        let top = self.get(link).unwrap();
        self.fix_black_right_sibling_in_deletion(Link::Left(top), cnt)
    }

    /*
        The unbalance can be fixed in this function.
     */
    fn fix_red_left_sibling_in_deletion(&mut self, link: Link, cnt: &mut i64) -> bool {
        let fname = DELETE_FILE_NAME;
        let p = self.get(link).unwrap();
        let key = self.node(p).value.num_val;
        self.gen_one_image(
            fname,
            cnt,
            "red left sibling + black parent:\nright rotation and coloring, to convert it into a black-sibling-red-parent violation",
            key,
        );
        // sibling will become a black grandparent
        let l = self.node(p).left.unwrap();
        self.set_color(l, NodeColor::Black);
        self.set_color(p, NodeColor::Red);
        /*
            -----------------------------------------------------------------------
                         Initial               After right rotation and recoloring
            -----------------------------------------------------------------------

                         (*pNodePtr)                         (*pNodePtr)
                             |                                   |
                             |                                   |
                             V                                   V
                          Node (B)                           Sibling (B)
                          /      \                           /     \
                         /        \                         /       \
                 Sibling (R)     Deleted (B)             Black1    Node (R)
                    /      \                                       /   \
                   /        \                                     /     \
               Black1       Black2                            Black2     Deleted (B)

            =======================================================================
            Black1 and Black2 may have 0, 1, or 2 red children.

            The red-black tree needs to be rebalanced later.
            -----------------------------------------------------------------------
         */
        self.right_rotate(link);
        self.gen_one_image(
            fname,
            cnt,
            "After right rotation and coloring,\na black-sibling-red-parent violation at the right child of",
            key,
        );
        let top = self.get(link).unwrap();
        self.fix_black_left_sibling_in_deletion(Link::Right(top), cnt)
    }

    /*
        The unbalance might be propagated upward.
     */
    fn fix_black_right_sibling_in_deletion(&mut self, link: Link, cnt: &mut i64) -> bool {
        use NodeColor::*;
        let fname = DELETE_FILE_NAME;
        let p = self.get(link).unwrap();
        let key = self.node(p).value.num_val;
        let sib = self.node(p).right.unwrap();

        if self.has_black_left(sib) && self.has_black_right(sib) {
            if self.node(p).color == Red {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black right sibling + two black nephews + red parent:\ncoloring, to fix double black at the left child of ",
                    key,
                );
            } else {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black right sibling + two black nephews + black parent:\nafter coloring, propagate the double black upwards from the left child of",
                    key,
                );
            }
            /*
                Case 1:  black right sibling + two black nephews

                -----------------------------------------------------------------------
                        Initial                         After recoloring
                -----------------------------------------------------------------------

                       (*pNodePtr)                       (*pNodePtr)
                           |                                 |
                           |                                 |
                           v                                 v
                          Node                             Node (B)
                        /      \                          /      \
                       /        \                        /        \
                Deleted (B)    Sibling (B)        Deleted (B)    Sibling (R)
                                /  \                              /  \
                               /    \                            /    \
                             null    null                      null    null
                -----------------------------------------------------------------------

                We propagate the 'double black' (i.e., Deleted (B)) upwards if 'Node' was BLACK before recoloring.
                But if 'Node' was RED, then the red-black tree is balanced after recoloring.
             */
            let fixed = self.node(p).color == Red;
            self.set_color(sib, Red);
            self.set_color(p, Black);
            return fixed;
        } else if self.has_red_right(sib) {
            self.gen_one_image(
                fname,
                cnt,
                "black right sibling + red right nephew:\nleft rotation and coloring, to fix the double black at the left child of",
                key,
            );
            let root_color = self.node(p).color;
            /*
                Case 2: black right sibling + red right nephew (Red2)

                -----------------------------------------------------------------------
                         Initial                After left rotation and recoloring
                -----------------------------------------------------------------------

                       (*pNodePtr)                       (*pNodePtr)
                           |                                 |
                           |                                 |
                           v                                 v
                        Node (rootColor)                   Sibling (rootColor)
                        /      \                          /      \
                       /        \                        /        \
                Deleted (B)    Sibling (B)           Node (B)    Red2 (B)
                                   \                   /
                                    \                 /
                                    Red2           Deleted (B)
                -----------------------------------------------------------------------
             */
            self.left_rotate(link);
            self.set_color(p, Black);
            let top = self.get(link).unwrap();
            let r = self.node(top).right.unwrap();
            self.set_color(r, Black);
            self.set_color(top, root_color);
        } else if self.has_red_left(sib) {
            self.gen_one_image(
                fname,
                cnt,
                "black right sibling + red left nephew:\nRL rotations and coloring, to fix the double black at the left child of",
                key,
            );
            let root_color = self.node(p).color;
            /*
                Case 3: black right sibling + red left nephew (Red1), but no red right nephew (Red2)

                ---------------------------------------------------------------------------------------------------------------
                         Initial                     After right rotation              After left rotation and  recoloring
                ---------------------------------------------------------------------------------------------------------------

                       (*pNodePtr)                       (*pNodePtr)                          (*pNodePtr)
                           |                                 |                                    |
                           |                                 |                                    |
                           v                                 v                                    v
                        Node (rootColor)                   Node (rootColor)                     Red1 (rootColor)
                        /      \                          /      \                             /      \
                       /        \                        /        \                           /        \
                Deleted (B)    Sibling (B)         Deleted (B)    Red1                  Node (B)    Sibling (B)
                                /  \                                 \                      /
                               /    \                                 \                    /
                             Red1   null                             Sibling (B)      Deleted (B)
                ---------------------------------------------------------------------------------------------------------------
             */
            self.right_rotate(Link::Right(p));
            let rk = self.node(self.node(p).right.unwrap()).value.num_val;
            self.gen_one_image(fname, cnt, "After right rotation", rk);

            self.left_rotate(link);
            self.set_color(p, Black);
            let top = self.get(link).unwrap();
            self.set_color(top, root_color);
        }
        true
    }

    /*
        The unbalance might be propagated upward.
     */
    fn fix_black_left_sibling_in_deletion(&mut self, link: Link, cnt: &mut i64) -> bool {
        use NodeColor::*;
        let fname = DELETE_FILE_NAME;
        let p = self.get(link).unwrap();
        let key = self.node(p).value.num_val;
        let root_color = self.node(p).color;
        let sib = self.node(p).left.unwrap();

        if self.has_black_left(sib) && self.has_black_right(sib) {
            if self.node(p).color == Red {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black left sibling + two black nephews + red parent:\n coloring, to fix the double black at the right child of",
                    key,
                );
            } else {
                self.gen_one_image(
                    fname,
                    cnt,
                    "black left sibling + two black nephews + black parent:\nafter coloring, propagate the double black upwards from the right child of",
                    key,
                );
            }
            /*
                Case 1:  black left sibling + two black nephews

                -----------------------------------------------------------------------
                          Initial                        After recoloring
                -----------------------------------------------------------------------

                       (*pNodePtr)                         (*pNodePtr)
                           |                                   |
                           |                                   |
                           v                                   v
                          Node                                Node (B)
                        /      \                            /      \
                       /        \                          /        \
                Sibling (B)    Deleted (B)          Sibling (R)    Deleted (B)
                    /  \                                /  \
                   /    \                              /    \
                 null    null                        null    null
                -----------------------------------------------------------------------

                We propagate the 'double black' (i.e., Deleted (B)) upwards if 'Node' was BLACK before recoloring.
                But if 'Node' was RED, then the red-black tree is balanced after recoloring.
             */
            let fixed = self.node(p).color == Red;
            self.set_color(sib, Red);
            self.set_color(p, Black);
            return fixed;
        } else if self.has_red_right(sib) {
            self.gen_one_image(
                fname,
                cnt,
                "black left sibling + red right nephew:\nLR rotations and coloring, to fix the double black at the right child of",
                key,
            );
            /*
                Case 2: black left sibling + red right nephew (Red2)

                ---------------------------------------------------------------------------------------------------------------
                          Initial                       After left rotation              After right rotation and  recoloring
                ---------------------------------------------------------------------------------------------------------------

                       (*pNodePtr)                        (*pNodePtr)                      (*pNodePtr)
                           |                                  |                                |
                           |                                  |                                |
                           v                                  v                                v
                      Node (rootColor)                    Node (rootColor)                   Red2 (rootColor)
                        /      \                           /      \                         /      \
                       /        \                         /        \                       /        \
                Sibling (B)    Deleted (B)             Red2       Deleted (B)        Sibling (B)    Node (B)
                    /  \                               /                                               \
                   /    \                             /                                                 \
                        Red2                   Sibling (B)                                              Deleted (B)
                ---------------------------------------------------------------------------------------------------------------
             */
            self.left_rotate(Link::Left(p));
            let lk = self.node(self.node(p).left.unwrap()).value.num_val;
            self.gen_one_image(fname, cnt, "After left rotation", lk);

            self.right_rotate(link);
            self.set_color(p, Black);
            let top = self.get(link).unwrap();
            self.set_color(top, root_color);
        } else if self.has_red_left(sib) {
            self.gen_one_image(
                fname,
                cnt,
                "black left sibling + red left nephew:\nright rotation and coloring, to fix the double black at the right child of",
                key,
            );
            /*
                Case 3: black left sibling + red left nephew (Red1), but no red right nephew (Red2)

                -----------------------------------------------------------------------
                          Initial                 After right rotation and recoloring
                -----------------------------------------------------------------------

                       (*pNodePtr)                         (*pNodePtr)
                           |                                   |
                           |                                   |
                           v                                   v
                         Node (rootColor)                  Sibling (rootColor)
                        /      \                            /      \
                       /        \                          /        \
                Sibling (B)    Deleted (B)            Red1 (B)    Node (B)
                    /  \                                              \
                   /    \                                              \
                Red1    null                                          Deleted (B)
                -----------------------------------------------------------------------
             */
            self.right_rotate(link);
            let top = self.get(link).unwrap();
            let l = self.node(top).left.unwrap();
            self.set_color(l, Black);
            self.set_color(p, Black);
            self.set_color(top, root_color);
        }
        true
    }

    // In this recursive function, `link` might point to a sub-tree in the BST.
    fn recursive_delete(&mut self, link: Link, num_val: i64, cnt: &mut i64, direction: TraversalDirection) -> DoubleBlackState {
        use DoubleBlackState::*;
        let fname = DELETE_FILE_NAME;
        let mut db_state = NoDoubleBlack;

        let Some(mut p) = self.get(link) else {
            return db_state;
        };
        // It is on stack
        self.node_mut(p).visited = true;

        let v = self.node(p).value.num_val;
        if num_val < v {
            db_state = self.recursive_delete(Link::Left(p), num_val, cnt, TraversalDirection::TurnLeft);
        } else if num_val > v {
            db_state = self.recursive_delete(Link::Right(p), num_val, cnt, TraversalDirection::TurnRight);
        } else {
            let (l, r) = (self.node(p).left, self.node(p).right);
            match (l, r) {
                (None, None) => {
                    //// case 00: no child
                    if self.node(p).color == NodeColor::Black {
                        db_state = if direction == TraversalDirection::TurnLeft {
                            DoubleBlackFromLeft
                        } else {
                            DoubleBlackFromRight
                        };
                    }
                    self.free_node(p);
                    self.set(link, None);
                    self.gen_one_image(fname, cnt, "After deleting", num_val);
                    return db_state;
                }
                (None, Some(tmp)) | (Some(tmp), None) => {
                    // case 01: only right / case 10: only left
                    assert!(self.node(p).color == NodeColor::Black && self.node(tmp).color == NodeColor::Red);
                    self.set_color(tmp, NodeColor::Black);
                    self.free_node(p);
                    self.set(link, Some(tmp));
                    p = tmp;
                }
                (Some(l), Some(_)) => {
                    // case 11:  with two children
                    // Get pNode's in-order predecessor, which is right-most node in its left sub-tree.
                    let pred = self.max_value_node(Some(l)).unwrap();

                    // (Swapping is done for clearer debugging output)
                    // Swap the values of the node and its in-order predecessor
                    let val = self.node(p).value;
                    self.node_mut(p).value = self.node(pred).value;
                    self.node_mut(pred).value = val;

                    let pk = self.node(pred).value.num_val;
                    self.gen_one_image(fname, cnt, "After swapping, recursively delete", pk);

                    // Now, num_val is in left sub-tree. Let us recursively delete it.
                    // Temporarily, the whole binary search tree is at an inconsistent state.
                    // It will become consistent when the deletion is really done.
                    db_state = self.recursive_delete(Link::Left(p), pk, cnt, TraversalDirection::TurnLeft);
                }
            }
        }
        // The deleted node has been replaced with a non-null node.
        // If no double black or already fixed in lower tree nodes, return NoDoubleBlack
        if db_state == NoDoubleBlack {
            self.node_mut(p).visited = false;
            return NoDoubleBlack;
        }
        // Try to fix the double black propagated from downwards
        let mut fixed = false;
        if db_state == DoubleBlackFromLeft {
            // from its left child
            /*
                      (*pNodePtr)
                          |
                          |
                          v
                         Node
                        /      \
                       /        \
                Deleted (B)    Sibling (R or B)
             */
            if self.has_red_right(p) {
                fixed = self.fix_red_right_sibling_in_deletion(link, cnt);
            } else if self.has_black_right(p) && self.node(p).right.is_some() {
                fixed = self.fix_black_right_sibling_in_deletion(link, cnt);
            }
        } else if db_state == DoubleBlackFromRight {
            // from its right child
            /*
                          (*pNodePtr)
                              |
                              |
                              v
                             Node
                            /      \
                           /        \
                Sibling (R or B)    Deleted (B)
             */
            if self.has_red_left(p) {
                fixed = self.fix_red_left_sibling_in_deletion(link, cnt);
            } else if self.has_black_left(p) && self.node(p).left.is_some() {
                fixed = self.fix_black_left_sibling_in_deletion(link, cnt);
            }
        }
        // If fixed, reset the state to be NoDoubleBlack
        if fixed {
            db_state = NoDoubleBlack;
        }
        // For algorithm visualization
        let key = self.node(p).value.num_val;
        if db_state != NoDoubleBlack {
            // double black's view point
            self.gen_one_image(fname, cnt, "Propagate the double black upwards to", key);
        } else {
            self.gen_one_image(fname, cnt, "After fixing the double black at the child of ", key);
        }
        // The violation cannot be fixed, propagate it upwards.
        if !fixed {
            db_state = if direction == TraversalDirection::TurnLeft {
                DoubleBlackFromLeft
            } else {
                DoubleBlackFromRight
            };
        }
        // It is not on stack
        self.node_mut(p).visited = false;
        db_state
    }

    pub fn delete(&mut self, num_val: i64, cnt: &mut i64) {
        self.recursive_delete(Link::Root, num_val, cnt, TraversalDirection::TurnLeft);
        if let Some(r) = self.root {
            self.set_color(r, NodeColor::Black);
        }
    }

    //////////////////////////////////////////  is_rb_tree() //////////////////////////////////////////////

    fn check_rb_tree(&mut self, p: Option<NodeId>) -> bool {
        if let Some(id) = p {
            // Property 2: a node is either BLACK or RED (guaranteed by the NodeColor enum in Rust)

            if self.node(id).color == NodeColor::Red {
                // Property 3: a red node shouldn't have any red child.
                if self.has_red_left(id) || self.has_red_right(id) {
                    return false;
                }
            }
            let (l, r) = (self.node(id).left, self.node(id).right);
            // Property 4: The left and right subtrees have the same black height.
            if self.black_height(l) != self.black_height(r) {
                return false;
            }

            // Property 5: All null nodes are black.  See has_black_left() and has_black_right()

            // Recursively check left and right subtrees
            if !self.check_rb_tree(l) {
                return false;
            }
            if !self.check_rb_tree(r) {
                return false;
            }
        }
        true
    }

    /*
        This function returns true when root is a legal RB tree.
     */
    pub fn is_rb_tree(&mut self) -> bool {
        if let Some(r) = self.root {
            // Property 1: the root is black.
            if self.node(r).color != NodeColor::Black {
                return false;
            }
            self.reset_black_height(Some(r));
            // Check other properties
            self.check_rb_tree(Some(r))
        } else {
            true
        }
    }
}
