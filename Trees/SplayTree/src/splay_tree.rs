//! Splay Tree

pub type TreeNodeKeyTy = i64;

const ILLEGAL_TREE_HEIGHT: i64 = -1;

pub struct SplayTreeNode {
    pub k: TreeNodeKeyTy,
    pub left: Option<Box<SplayTreeNode>>,
    pub right: Option<Box<SplayTreeNode>>,
    // for speeding up calculation of tree height during testing
    pub height: i64,
}

/// The equivalent of `SplayTreeNodePtr` in C; `&mut SplayTreeNodePtr` plays the role of `SplayTreeNodePtr *pNodePtr`.
pub type SplayTreeNodePtr = Option<Box<SplayTreeNode>>;

/////////////////////////////// SplayTree ///////////////////////////////////////////
#[derive(PartialEq, Eq, Clone, Copy)]
enum SplayTreeOperation {
    Search,
    Insert,
    Delete,
}

fn create_node(k: TreeNodeKeyTy) -> Box<SplayTreeNode> {
    Box::new(SplayTreeNode { k, left: None, right: None, height: ILLEGAL_TREE_HEIGHT })
}

pub fn create_splay_tree() -> SplayTreeNodePtr {
    None
}

fn update_height(node: &mut SplayTreeNode) {
    let mut max = 0;
    if let Some(l) = &node.left {
        if l.height > max {
            max = l.height;
        }
    }
    if let Some(r) = &node.right {
        if r.height > max {
            max = r.height;
        }
    }
    node.height = max + 1;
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
fn right_rotate(node_ptr: &mut SplayTreeNodePtr) {
    let mut c = node_ptr.take().unwrap();
    let mut a = c.left.take().unwrap();
    c.left = a.right.take();
    update_height(&mut c);
    a.right = Some(c);
    update_height(&mut a);
    // Let *pNodePtr point to NodeA
    *node_ptr = Some(a);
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
fn left_rotate(node_ptr: &mut SplayTreeNodePtr) {
    let mut a = node_ptr.take().unwrap();
    let mut c = a.right.take().unwrap();
    a.right = c.left.take();
    update_height(&mut a);
    c.left = Some(a);
    update_height(&mut c);
    // Let *pNodePtr point to NodeC
    *node_ptr = Some(c);
}

/*
    splay() acts like a standard BST search(),
    but performs insertions, deletions, and rotations during stack unwinding in recursion.
 */
fn splay(node_ptr: &mut SplayTreeNodePtr, k: TreeNodeKeyTy, operation: SplayTreeOperation) {
    let Some(root) = node_ptr.as_mut() else {
        if operation == SplayTreeOperation::Insert {
            *node_ptr = Some(create_node(k));
        }
        return;
    };
    //
    if root.k == k {
        // Found one
        if operation == SplayTreeOperation::Delete {
            let mut root = node_ptr.take().unwrap();
            if root.left.is_none() {
                // case 00 and case 01
                *node_ptr = root.right.take();
            } else {
                // case 10 and case 11
                /*
                    k is larger than any key in the subtree pointed to by root.left.
                    So after splay(&mut root.left, k), the updated subtree root.left
                    will have no right child tree.
                    Then we can delete the node and merge its two subtrees.
                */
                splay(&mut root.left, k, SplayTreeOperation::Delete);
                let mut l = root.left.take().unwrap();
                l.right = root.right.take();
                *node_ptr = Some(l);
            }
            // the old root is freed here
        }
    } else if root.k > k {
        if root.left.is_none() {
            if operation == SplayTreeOperation::Insert {
                root.left = Some(create_node(k));
            } else {
                return;
            }
        }
        splay(&mut root.left, k, operation);
        // when operation == Delete, root.left might be None after splay()
        if root.left.is_some() {
            right_rotate(node_ptr);
        }
    } else {
        if root.right.is_none() {
            if operation == SplayTreeOperation::Insert {
                root.right = Some(create_node(k));
            } else {
                return;
            }
        }
        splay(&mut root.right, k, operation);
        // when operation == Delete, root.right might be None after splay()
        if root.right.is_some() {
            left_rotate(node_ptr);
        }
    }
}

pub fn splay_tree_insert(node_ptr: &mut SplayTreeNodePtr, k: TreeNodeKeyTy) {
    splay(node_ptr, k, SplayTreeOperation::Insert);
}

pub fn splay_tree_search(node_ptr: &mut SplayTreeNodePtr, k: TreeNodeKeyTy) -> bool {
    splay(node_ptr, k, SplayTreeOperation::Search);
    matches!(node_ptr, Some(root) if root.k == k)
}

pub fn splay_tree_delete(node_ptr: &mut SplayTreeNodePtr, k: TreeNodeKeyTy) {
    splay(node_ptr, k, SplayTreeOperation::Delete);
}

pub fn splay_tree_print_in_order(root: &SplayTreeNodePtr) {
    if let Some(r) = root {
        splay_tree_print_in_order(&r.left);
        print!("{} ", r.k);
        splay_tree_print_in_order(&r.right);
    }
}

pub fn splay_tree_get_height(root: &mut SplayTreeNodePtr) -> i64 {
    match root {
        None => 0,
        Some(r) => {
            if r.height != ILLEGAL_TREE_HEIGHT {
                return r.height;
            }
            let left_depth = splay_tree_get_height(&mut r.left);
            let right_depth = splay_tree_get_height(&mut r.right);
            let max = left_depth.max(right_depth);
            r.height = max + 1;
            max + 1
        }
    }
}
