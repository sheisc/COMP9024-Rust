use std::sync::atomic::{AtomicI64, Ordering};

use crate::bplus_tree_2_dot::bplus_tree_gen_one_image;

/*
    For non-root BPlusTree nodes, the range of the number of keys

        [MIN_NUM_OF_KEYS, MAX_NUM_OF_KEYS]
 */
#[allow(dead_code)]
pub const fn min_num_of_keys(md: i64) -> i64 {
    md - 1
}

pub const fn max_num_of_keys(md: i64) -> i64 {
    2 * md - 1
}

// md-way tree, except the root
#[allow(dead_code)]
pub const fn min_num_of_children(md: i64) -> i64 {
    md
}

pub const fn max_num_of_children(md: i64) -> i64 {
    2 * md
}

pub const UNUSED_SLOT_KEY_VALUE: i64 = -1;

pub const ENABLE_TEST_OUTPUT: bool = true;

pub const USE_KEY_VALUE_GAP_FOR_TESTING: bool = true;

pub const KEY_VALUE_GAP_FOR_TESTING: i64 = 9;

// for BPlusTree-related API, visible to users
pub type BPlusTreeKeyTy = i64;
pub type BPlusTreeValueTy = i64;

// Nodes are kept in an arena (a Vec) inside the tree and referred to by their index.
// This replaces the raw pointers (struct BPlusTreeNode *) of the C version,
// which are shared by parents and by the linked list of leaf nodes.
pub type NodeId = usize;

/*
    In C:

        union {
            struct BPlusTreeNode **pChildren;
            BPlusTreeKeyTy *values;
        }

    (1) For internal nodes, a slot holds a pointer to a child node.
    (2) For leaf nodes, a slot holds a value (i.e., a data pointer).

    In Rust, we use an enum for one slot. `Empty` is the zero-initialized slot (NULL in C).
 */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Empty,
    Child(NodeId),
    Value(BPlusTreeValueTy),
}

impl Slot {
    // the slot interpreted as a value (like the cast (long) pNode->pChildren[i] in C)
    pub fn as_value(self) -> BPlusTreeValueTy {
        match self {
            Slot::Empty => 0,
            Slot::Value(v) => v,
            Slot::Child(id) => id as BPlusTreeValueTy,
        }
    }

    pub fn as_child(self) -> NodeId {
        match self {
            Slot::Child(id) => id,
            _ => panic!("not a child slot"),
        }
    }
}

pub struct BPlusTreeNode {
    // MAX_NUM_OF_KEYS(md) + 1 keys: a leaf node has one more key (the extra slot)
    pub keys: Vec<BPlusTreeKeyTy>,
    /*
        (1) For internal nodes, 'slots' holds the children.
        (2) For leaf nodes, 'slots' holds the DataPointers (values).
     */
    pub slots: Vec<Slot>,
    /*
        md:  minimum degree.

             at least md-way tree

        For non-root nodes, md is the minimum number of children of a BPlusTree node.
     */
    pub md: i64,
    /*
        The number of keys stored in this node.

        md - 1 <= nk <= 2 * md - 1
     */
    pub nk: i64,
    // whether this node is the leaf node
    pub is_leaf: bool,
    // whether the node has been visited
    #[allow(dead_code)]
    pub visited: bool,
    // the next leaf node (linked list of leaf nodes)
    pub next: Option<NodeId>,
}

impl BPlusTreeNode {
    fn key(&self, i: i64) -> BPlusTreeKeyTy {
        self.keys[i as usize]
    }
    fn set_key(&mut self, i: i64, k: BPlusTreeKeyTy) {
        self.keys[i as usize] = k;
    }
    fn slot(&self, i: i64) -> Slot {
        self.slots[i as usize]
    }
    fn set_slot(&mut self, i: i64, s: Slot) {
        self.slots[i as usize] = s;
    }
    fn child(&self, i: i64) -> NodeId {
        self.slot(i).as_child()
    }
}

pub struct BPlusTree {
    // the arena of nodes; a freed node becomes None
    pub nodes: Vec<Option<BPlusTreeNode>>,
    /*
        The root node of a BPlusTree is treated differently from other nodes.
     */
    pub root: Option<NodeId>,
    /*
        For non-root nodes, min_degree is the minimum number of children of a BPlusTree node
     */
    pub min_degree: i64,
}

// static long imgCount in C (shared by all trees)
static IMG_COUNT: AtomicI64 = AtomicI64::new(0);

fn gen_image(tree: &BPlusTree) {
    if ENABLE_TEST_OUTPUT {
        let n = IMG_COUNT.fetch_add(1, Ordering::SeqCst);
        bplus_tree_gen_one_image(tree, "BPlusTree", "images/BPlusTree", n);
    }
}

fn print_kv(k: BPlusTreeKeyTy, v: BPlusTreeValueTy) {
    if ENABLE_TEST_OUTPUT {
        println!("{:9}  {:9} ", k, v);
    }
    if USE_KEY_VALUE_GAP_FOR_TESTING {
        assert!(v == k + KEY_VALUE_GAP_FOR_TESTING);
    }
}

impl BPlusTree {
    pub fn new(min_degree: i64) -> Self {
        assert!(min_degree > 0);
        BPlusTree { nodes: Vec::new(), root: None, min_degree }
    }

    pub fn node(&self, id: NodeId) -> &BPlusTreeNode {
        self.nodes[id].as_ref().expect("live node")
    }

    fn node_mut(&mut self, id: NodeId) -> &mut BPlusTreeNode {
        self.nodes[id].as_mut().expect("live node")
    }

    ///////////////////////////// BPlusTreeNode ///////////////////////////////////////////

    fn create_node(&mut self, min_degree: i64, is_leaf: bool) -> NodeId {
        // FIXME: B+ Tree
        // one more key
        let node = BPlusTreeNode {
            keys: vec![0; (max_num_of_keys(min_degree) + 1) as usize],
            slots: vec![Slot::Empty; max_num_of_children(min_degree) as usize],
            md: min_degree,
            nk: 0,
            is_leaf,
            visited: false,
            next: None,
        };
        self.nodes.push(Some(node));
        self.nodes.len() - 1
    }

    fn free_one_node(&mut self, id: NodeId) {
        self.nodes[id] = None;
    }

    fn get_value(&self, id: NodeId, i: i64) -> BPlusTreeValueTy {
        let node = self.node(id);
        if node.is_leaf {
            node.slot(i).as_value()
        } else {
            let mut cur = self.node(node.child(i));
            while !cur.is_leaf {
                cur = self.node(cur.child(cur.nk));
            }
            cur.slot(cur.nk).as_value()
        }
    }

    /*
        A leaf node contains an extra slot to store a key-value pair from one of its ancestor nodes.
        Update the extra slot with (node.keys[i], val).
     */
    fn update_extra_slot_in_leaf(&mut self, id: NodeId, i: i64, val: BPlusTreeValueTy) {
        let node = self.node(id);
        if !node.is_leaf {
            let k = node.key(i);
            let mut cur = node.child(i);
            while !self.node(cur).is_leaf {
                let c = self.node(cur);
                cur = c.child(c.nk);
            }
            let leaf = self.node_mut(cur);
            let nk = leaf.nk;
            leaf.set_key(nk, k);
            leaf.set_slot(nk, Slot::Value(val));
        }
    }

    /*
        Binary search.

        The array elements node.keys[0 .. node.nk - 1] are in ascending order.

        This function returns (true, index) when k is found.
        If there are more than one k in node.keys[], it returns the leftmost one.

        Otherwise it returns (false, index), with index being either node.nk or the index of
        the first element in node.keys[] which is larger than k.
     */
    fn find_key_in_cur_node(&self, id: NodeId, k: BPlusTreeKeyTy) -> (bool, i64) {
        let node = self.node(id);
        //[left, right)
        let mut left = 0;
        let mut right = node.nk;
        while left < right {
            let mid = left + (right - left) / 2;
            if node.key(mid) < k {
                left = mid + 1;
            } else {
                right = mid;
            }
        }
        (right < node.nk && node.key(right) == k, right)
    }

    fn is_full(&self, id: NodeId) -> bool {
        let node = self.node(id);
        node.nk == 2 * node.md - 1
    }

    fn node_traverse(&self, id: Option<NodeId>) {
        if let Some(id) = id {
            let node = self.node(id);
            let mut i = 0;
            while i < node.nk {
                if !node.is_leaf {
                    self.node_traverse(Some(node.child(i)));
                }
                let k = node.key(i);
                let v = self.get_value(id, i);
                print_kv(k, v);
                i += 1;
            }
            // right-most child
            if !node.is_leaf {
                self.node_traverse(Some(node.child(i)));
            }
        }
    }

    fn node_search(&self, id: Option<NodeId>, k: BPlusTreeKeyTy, p_val: Option<&mut BPlusTreeValueTy>) -> Option<NodeId> {
        let id = id?;
        let (found, i) = self.find_key_in_cur_node(id, k);
        if found {
            if let Some(pv) = p_val {
                *pv = self.get_value(id, i);
            }
            Some(id)
        } else {
            // not found:  recursively search the child
            let node = self.node(id);
            if !node.is_leaf {
                self.node_search(Some(node.child(i)), k, p_val)
            } else {
                None
            }
        }
    }

    /////////////////////////////////////// Insert() //////////////////////////////////////////////////

    /*
        Split the keys in a full child node into three parts.
        (1) the first (md - 1) keys are kept in the child
        (2) the middle key is moved to its parent
        (3) create a right sibling for saving the last (md - 1) keys.
     */
    fn split_full_child(&mut self, parent: NodeId, i: i64, child: NodeId) {
        let md = self.node(child).md;
        assert!(self.node(child).nk == 2 * md - 1);
        let child_is_leaf = self.node(child).is_leaf;
        let sibling = self.create_node(md, child_is_leaf);
        // set the number of keys in the sibling to be (md - 1)
        self.node_mut(sibling).nk = md - 1;

        // Copy md slots from the child to the sibling.
        for j in 0..=(md - 1) {
            let (k, s) = {
                let c = self.node(child);
                (c.key(j + md), c.slot(j + md))
            };
            let sib = self.node_mut(sibling);
            sib.set_key(j, k);
            sib.set_slot(j, s);
        }

        let mid_key = self.node(child).key(md - 1);
        {
            let p = self.node_mut(parent);
            // create space for the sibling in parent.slots[]
            let mut j = p.nk;
            while j >= i + 1 {
                let s = p.slot(j);
                p.set_slot(j + 1, s);
                j -= 1;
            }
            // insert the sibling at index (i+1)
            p.set_slot(i + 1, Slot::Child(sibling));

            // create space for child.keys[md - 1] in parent.keys[]
            let mut j = p.nk - 1;
            while j >= i {
                let k = p.key(j);
                p.set_key(j + 1, k);
                j -= 1;
            }
            // insert child.keys[md-1] at index i
            p.set_key(i, mid_key);

            // one more key in the parent node
            p.nk += 1;
        }
        // only (md - 1) left in the child node
        self.node_mut(child).nk = md - 1;

        // If it is leaf, update the linked list of leaf nodes.
        if child_is_leaf {
            let next = self.node(child).next;
            self.node_mut(sibling).next = next;
            self.node_mut(child).next = Some(sibling);
        }
        gen_image(self);
    }

    fn insert_non_full(&mut self, id: NodeId, k: BPlusTreeKeyTy, v: BPlusTreeValueTy) {
        let (found, mut i) = self.find_key_in_cur_node(id, k);
        if found {
            return;
        }
        {
            let node = self.node(id);
            assert!(i >= node.nk || node.key(i) > k);
        }
        if self.node(id).is_leaf {
            let node = self.node_mut(id);
            // create space when needed
            let mut j = node.nk;
            while j >= i {
                let (kk, s) = (node.key(j), node.slot(j));
                node.set_key(j + 1, kk);
                node.set_slot(j + 1, s);
                j -= 1;
            }
            node.set_key(i, k);
            node.set_slot(i, Slot::Value(v));
            node.nk += 1;
        } else {
            let child = self.node(id).child(i);
            if self.is_full(child) {
                self.split_full_child(id, i, child);
                /*
                    After split, node.keys[i] has been changed.
                 */
                let ki = self.node(id).key(i);
                if ki == k {
                    return;
                }
                // See which child to follow.
                if ki < k {
                    i += 1;
                }
            }
            let child = self.node(id).child(i);
            self.insert_non_full(child, k, v);
        }
    }

    ////////////////////// delete() ///////////////////////////////////////////////////////////////////////

    /*
        Delete node.keys[i] in a leaf node.

        (1) If it has a parent node, to make sure there are more than (md - 1) keys left,

            fill() is called when necessary while traversing a B+ tree from the root to the leaf.

        (2) If it is the root node,
            no constraint on the number of keys in the root node.
     */
    fn delete_from_leaf_node(&mut self, id: NodeId, i: i64) {
        let node = self.node_mut(id);
        assert!(node.is_leaf);
        // FIXME: B+ Tree
        for j in (i + 1)..=node.nk {
            let (k, s) = (node.key(j), node.slot(j));
            node.set_key(j - 1, k);
            node.set_slot(j - 1, s);
        }
        node.nk -= 1;
    }

    /*
        Delete node.keys[i] when the node is not a leaf.

        (1) Replace node.keys[i] with its predecessor in traversal if node.children[i] has at least md keys.

        (2) Replace node.keys[i] with its successor in traversal if node.children[i+1] has at least md keys.

        (3) If both (1) and (2) fail, merge node.children[i] and node.children[i + 1].
            Then recursively delete the key from node.children[i].
     */
    fn delete_from_non_leaf_node(&mut self, id: NodeId, i: i64) {
        assert!(!self.node(id).is_leaf);

        let k = self.node(id).key(i);
        let md = self.node(id).md;
        let left = self.node(id).child(i);
        let right = self.node(id).child(i + 1);

        if self.node(left).nk >= md {
            let pred = self.get_predecessor(id, i);
            let (pred_key, pred_val) = {
                let p = self.node(pred);
                (p.key(p.nk - 1), p.slot(p.nk - 1).as_value())
            };
            self.node_mut(id).set_key(i, pred_key);
            self.update_extra_slot_in_leaf(id, i, pred_val);
            self.node_delete(left, pred_key);
        } else if self.node(right).nk >= md {
            let succ = self.get_successor(id, i);
            let (succ_key, succ_val) = {
                let s = self.node(succ);
                (s.key(0), s.slot(0).as_value())
            };
            self.node_mut(id).set_key(i, succ_key);
            self.update_extra_slot_in_leaf(id, i, succ_val);
            self.node_delete(right, succ_key);
        } else {
            // Merge node.children[i], node.keys[i], and node.children[i+1]
            self.merge(id, i);
            // the key k is now in node.children[i]
            let c = self.node(id).child(i);
            self.node_delete(c, k);
        }
    }

    fn node_delete(&mut self, id: NodeId, k: BPlusTreeKeyTy) {
        let (found, i) = self.find_key_in_cur_node(id, k);
        if found {
            // k is at node.keys[i]
            if self.node(id).is_leaf {
                self.delete_from_leaf_node(id, i);
            } else {
                self.delete_from_non_leaf_node(id, i);
            }
        } else {
            // k is not in the current node's keys[]
            if self.node(id).is_leaf {
                return;
            }
            let md = self.node(id).md;
            let last = i == self.node(id).nk;
            let c = self.node(id).child(i);
            if self.node(c).nk < md {
                self.fill(id, i);
            }
            // After fill(), node.nk (the number of keys in the node) might change.
            // When merging two children, one key node in the parent node is also pulled down.
            if last && i > self.node(id).nk {
                let c = self.node(id).child(i - 1);
                self.node_delete(c, k);
            } else {
                let c = self.node(id).child(i);
                self.node_delete(c, k);
            }
        }
    }

    /*
        Return the predecessor of node.keys[i] in a BPlusTree
     */
    fn get_predecessor(&self, id: NodeId, i: i64) -> NodeId {
        let mut cur = self.node(id).child(i);
        while !self.node(cur).is_leaf {
            // move to the right-most child
            let c = self.node(cur);
            cur = c.child(c.nk);
        }
        cur
    }

    /*
        Return the successor of node.keys[i] in a BPlusTree
     */
    fn get_successor(&self, id: NodeId, i: i64) -> NodeId {
        let mut cur = self.node(id).child(i + 1);
        while !self.node(cur).is_leaf {
            // move to the left-most child
            cur = self.node(cur).child(0);
        }
        cur
    }

    /*
        Borrow one key from node.children[index - 1] to node.children[index].

        node:
                            keys[index - 1]              keys[index]
            children[index-1]             children[index]
              (sibling)                     (child)
     */
    fn borrow_from_previous(&mut self, id: NodeId, index: i64) {
        let child = self.node(id).child(index);
        let sibling = self.node(id).child(index - 1);
        assert!(self.node(child).is_leaf == self.node(sibling).is_leaf);

        let parent_key = self.node(id).key(index - 1);
        let (sib_last_slot, sib_last_key) = {
            let s = self.node(sibling);
            (s.slot(s.nk), s.key(s.nk - 1))
        };
        {
            let c = self.node_mut(child);
            // Shift all elements one position to the right
            let mut i = c.nk;
            while i >= 0 {
                let (k, s) = (c.key(i), c.slot(i));
                c.set_key(i + 1, k);
                c.set_slot(i + 1, s);
                i -= 1;
            }
            // insert node.keys[index - 1] in child.keys[0]
            c.set_key(0, parent_key);
            // insert sibling.children[sibling.nk] in child.children[0]
            c.set_slot(0, sib_last_slot);
            c.nk += 1;
        }
        // move sibling.keys[sibling.nk - 1] to node.keys[index - 1]
        self.node_mut(id).set_key(index - 1, sib_last_key);
        self.node_mut(sibling).nk -= 1;
    }

    /*
        Borrow one key from node.children[index + 1] to node.children[index].

        node:
                            keys[index]              keys[index + 1]
            children[index]             children[index + 1]
              (child)                     (sibling)
     */
    fn borrow_from_next(&mut self, id: NodeId, index: i64) {
        let child = self.node(id).child(index);
        let sibling = self.node(id).child(index + 1);
        // they are both internal or both leaf nodes
        assert!(self.node(child).is_leaf == self.node(sibling).is_leaf);

        let parent_key = self.node(id).key(index);
        let (sib_key0, sib_slot0) = {
            let s = self.node(sibling);
            (s.key(0), s.slot(0))
        };
        {
            let c = self.node_mut(child);
            let nk = c.nk;
            // insert node.keys[index] at the end of child.keys[]
            c.set_key(nk, parent_key);
            /*
                If the child is leaf,
                    save its ancestor's key and value.

                If it is internal, only sibling.children[0] needs to be saved,
                    but the copy of sibling.keys[0] is redundant.
             */
            c.set_key(nk + 1, sib_key0);
            c.set_slot(nk + 1, sib_slot0);
        }
        // move sibling.keys[0] to node.keys[index]
        self.node_mut(id).set_key(index, sib_key0);

        {
            // remove slot 0 in its sibling
            let s = self.node_mut(sibling);
            for i in 1..=s.nk {
                let (k, sl) = (s.key(i), s.slot(i));
                s.set_slot(i - 1, sl);
                s.set_key(i - 1, k);
            }
            s.nk -= 1;
        }
        self.node_mut(child).nk += 1;
    }

    /*
        Merge node.children[index], node.keys[index], and node.children[index + 1]
        into node.children[index].

        node:
                            keys[index]              keys[index + 1]
            children[index]             children[index + 1]
              (child)                     (sibling)
     */
    fn merge(&mut self, id: NodeId, index: i64) {
        let child = self.node(id).child(index);
        let sibling = self.node(id).child(index + 1);
        let md = self.node(child).md;
        assert!(self.node(child).is_leaf == self.node(sibling).is_leaf);
        assert!(self.node(child).nk == md - 1);

        let parent_key = self.node(id).key(index);
        let (sib_keys, sib_slots, sib_nk, sib_is_leaf, sib_next) = {
            let s = self.node(sibling);
            (s.keys.clone(), s.slots.clone(), s.nk, s.is_leaf, s.next)
        };
        {
            let c = self.node_mut(child);
            // Insert node.keys[index] at the end of child.keys[]
            c.set_key(md - 1, parent_key);
            // Add sibling.keys[] at the end of child.keys[]
            for i in 0..=sib_nk {
                c.set_key(i + md, sib_keys[i as usize]);
                c.set_slot(i + md, sib_slots[i as usize]);
            }
            // all the keys from the sibling + one key from the node
            c.nk += sib_nk + 1;
            // update the linked list of leaf nodes
            if sib_is_leaf {
                c.next = sib_next;
            }
        }
        {
            let p = self.node_mut(id);
            // delete node.keys[index]
            for i in (index + 1)..=p.nk {
                let k = p.key(i);
                p.set_key(i - 1, k);
            }
            // delete node.children[index + 1]
            for i in (index + 2)..=p.nk {
                let s = p.slot(i);
                p.set_slot(i - 1, s);
            }
            p.nk -= 1;
        }
        // Only free one node
        self.free_one_node(sibling);
    }

    /*
        One key in the subtree node.children[i] will be deleted.
        But node.children[i] has only (md - 1) keys.
        Try one of the follow three ways to add more keys in node.children[i].

        (1) Borrow from its previous sibling node.children[i - 1] when i > 0
        (2) Borrow from its next sibling node.children[i + 1] when i < node.nk
        (3) If both (1) and (2) fail,
            merge node.children[i] and node.children[i + 1] when i < node.nk
            or
            merge node.children[i - 1] and node.children[i] when i == node.nk
     */
    fn fill(&mut self, id: NodeId, i: i64) {
        let md = self.node(id).md;
        let nk = self.node(id).nk;
        if i > 0 && self.node(self.node(id).child(i - 1)).nk >= md {
            // node.children[i - 1] has more than md - 1 keys
            self.borrow_from_previous(id, i);
        } else if i < nk && self.node(self.node(id).child(i + 1)).nk >= md {
            // node.children[i + 1] has more than md - 1 keys
            self.borrow_from_next(id, i);
        } else if i < nk {
            // merge node.children[i] and node.children[i + 1]
            self.merge(id, i);
        } else {
            // merge node.children[i-1] and node.children[i]
            self.merge(id, i - 1);
        }
    }

    ///////////////////////////////////// BPlusTree /////////////////////////////////////////////////////////////

    /*
        A new key k is always inserted at the leaf node in a BPlusTree.
     */
    pub fn insert(&mut self, k: BPlusTreeKeyTy, v: BPlusTreeValueTy) {
        match self.root {
            None => {
                let r = self.create_node(self.min_degree, true);
                self.root = Some(r);
                let node = self.node_mut(r);
                node.set_key(0, k);
                node.set_slot(0, Slot::Value(v));
                //
                node.set_key(1, UNUSED_SLOT_KEY_VALUE);
                node.set_slot(1, Slot::Value(UNUSED_SLOT_KEY_VALUE));
                node.nk += 1;
            }
            Some(root) => {
                if self.is_full(root) {
                    let new_root = self.create_node(self.min_degree, false);
                    self.node_mut(new_root).set_slot(0, Slot::Child(root));

                    self.root = Some(new_root);

                    gen_image(self);

                    self.split_full_child(new_root, 0, root);
                    let mut i = 0;
                    let k0 = self.node(new_root).key(0);
                    if k0 == k {
                        return;
                    }
                    // After split, see which child to follow
                    if k0 < k {
                        i += 1;
                    }
                    let c = self.node(new_root).child(i);
                    self.insert_non_full(c, k, v);
                } else {
                    self.insert_non_full(root, k, v);
                }
            }
        }
        gen_image(self);
    }

    pub fn traverse(&self) {
        self.node_traverse(self.root);
        if ENABLE_TEST_OUTPUT {
            println!();
        }
    }

    #[allow(dead_code)]
    pub fn search(&self, k: BPlusTreeKeyTy, p_val: Option<&mut BPlusTreeValueTy>) -> Option<NodeId> {
        self.node_search(self.root, k, p_val)
    }

    pub fn delete(&mut self, k: BPlusTreeKeyTy) {
        let Some(root) = self.root else {
            return;
        };
        self.node_delete(root, k);

        if self.node(root).nk == 0 {
            gen_image(self);
            if self.node(root).is_leaf {
                self.root = None;
            } else {
                self.root = Some(self.node(root).child(0));
            }
            // Only free one node
            self.free_one_node(root);
        }
        gen_image(self);
    }

    /*
        Visit the linked list of leaf nodes.
        Output the key-value pairs where the keys are in [start_key, end_key]
     */
    pub fn range_query(&self, start_key: BPlusTreeKeyTy, end_key: BPlusTreeKeyTy) {
        let Some(mut cur) = self.root else {
            return;
        };
        // find the leaf node which contains a key larger than or equal to start_key.
        while !self.node(cur).is_leaf {
            let node = self.node(cur);
            let mut i = 0;
            while i < node.nk && node.key(i) < start_key {
                i += 1;
            }
            cur = node.child(i);
        }

        let mut cur_node = Some(cur);
        'outer: while let Some(id) = cur_node {
            let node = self.node(id);
            assert!(node.is_leaf);
            // the last leaf node does not have the extra slot
            let last_index = if node.next.is_some() { node.nk } else { node.nk - 1 };
            for i in 0..=last_index {
                let k = node.key(i);
                if k > end_key {
                    break 'outer;
                }
                if k >= start_key && k <= end_key {
                    let v = self.get_value(id, i);
                    print_kv(k, v);
                }
            }
            cur_node = node.next;
        }
        if ENABLE_TEST_OUTPUT {
            println!();
        }
    }
}

// The whole tree (the arena of nodes) is released when the BPlusTree is dropped.
