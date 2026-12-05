//! 2-3-4 Tree:  a special case of a B-tree.
//! Used to show the correspondence between a red-black tree and a 2-3-4 tree.

use crate::red_black_tree::{NodeColor, NodeId, RBTree};

pub const NUM_OF_KEYS: usize = 3;
pub const NUM_OF_CHILDREN: usize = 4;

pub type TreeNodeKeyTy = i64;

pub struct BTreeNode {
    // one slot more than NUM_OF_KEYS
    pub keys: [TreeNodeKeyTy; NUM_OF_KEYS + 1],
    pub children: [Option<Box<BTreeNode>>; NUM_OF_CHILDREN],
    // the number of keys stored in this node
    pub nk: usize,
    // whether this node is the leaf node
    pub leaf: bool,
    pub visited: bool,
}

impl BTreeNode {
    pub fn new() -> Self {
        BTreeNode { keys: [0; NUM_OF_KEYS + 1], children: Default::default(), nk: 0, leaf: false, visited: false }
    }

    fn set_key_at_index(&mut self, key: TreeNodeKeyTy, i: usize) {
        assert!(i < NUM_OF_KEYS);
        self.keys[i] = key;
    }

    fn set_child_at_index(&mut self, child: Option<Box<BTreeNode>>, i: usize) {
        assert!(i < NUM_OF_CHILDREN);
        self.children[i] = child;
    }

    pub fn number_of_children(&self) -> usize {
        self.nk + 1
    }

    /// e.g., "10_20_30"
    pub fn node_name(&self) -> String {
        self.keys[..self.nk].iter().map(|k| k.to_string()).collect::<Vec<_>>().join("_")
    }
}

impl Default for BTreeNode {
    fn default() -> Self {
        Self::new()
    }
}

pub fn rb_tree_to_234_tree(tree: &RBTree, root: Option<NodeId>) -> Option<Box<BTreeNode>> {
    let root = root?;
    let r = tree.node(root);
    assert!(r.color == NodeColor::Black);
    let mut p = Box::new(BTreeNode::new());
    let conv = |id: Option<NodeId>| rb_tree_to_234_tree(tree, id);
    if tree.has_red_left(root) && tree.has_red_right(root) {
        /*
                   root (Black)
                   /   \                         (red1,  root,  red2)
                  /     \                        /     |       |    \
                red1    red2        ---->       /      |       |     \
               / \      / \                    /       |       |      \
              /   \    /   \                  r1L     r1R      r2L    r2R
            r1L   r1R r2L   r2R
         */
        let (red1, red2) = (tree.node(r.left.unwrap()), tree.node(r.right.unwrap()));
        let c = [conv(red1.left), conv(red1.right), conv(red2.left), conv(red2.right)];
        p.set_key_at_index(red1.value.num_val, 0);
        p.set_key_at_index(r.value.num_val, 1);
        p.set_key_at_index(red2.value.num_val, 2);
        p.nk = 3;
        p.leaf = c.iter().all(|x| x.is_none());
        for (i, ch) in c.into_iter().enumerate() {
            p.set_child_at_index(ch, i);
        }
    } else if tree.has_red_left(root) {
        /*
                   root (Black)
                   /   \                           (red1, root)
                  /     \                          /     |     \
                red1    black2       ---->        /      |      \
                / \                              /       |       \
               /   \                           r1L      r1R      black2
             r1L   r1R
         */
        let red1 = tree.node(r.left.unwrap());
        let c = [conv(red1.left), conv(red1.right), conv(r.right)];
        p.set_key_at_index(red1.value.num_val, 0);
        p.set_key_at_index(r.value.num_val, 1);
        p.nk = 2;
        p.leaf = c.iter().all(|x| x.is_none());
        for (i, ch) in c.into_iter().enumerate() {
            p.set_child_at_index(ch, i);
        }
    } else if tree.has_red_right(root) {
        /*
                   root (Black)
                   /   \                             (root, red2)
                  /     \                            /     |     \
               black1    red2         ---->         /      |      \
                         / \                       /       |       \
                        /   \                    black1    r2L      r2R
                      r2L   r2R
         */
        let red2 = tree.node(r.right.unwrap());
        let c = [conv(r.left), conv(red2.left), conv(red2.right)];
        p.set_key_at_index(r.value.num_val, 0);
        p.set_key_at_index(red2.value.num_val, 1);
        p.nk = 2;
        p.leaf = c.iter().all(|x| x.is_none());
        for (i, ch) in c.into_iter().enumerate() {
            p.set_child_at_index(ch, i);
        }
    } else {
        /*
                   root (Black)                    (root)
                   /   \             ---->         /    \
                  /     \                         /      \
               black1    black2                 black1    black2
         */
        let c = [conv(r.left), conv(r.right)];
        p.set_key_at_index(r.value.num_val, 0);
        p.nk = 1;
        p.leaf = c.iter().all(|x| x.is_none());
        for (i, ch) in c.into_iter().enumerate() {
            p.set_child_at_index(ch, i);
        }
    }
    Some(p)
}
