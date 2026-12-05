//! Binary trees and binary search trees (insert, search, delete).
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};

use crate::queue::Queue;

// Max length of an identifier (e.g., the name for a tree node)
const MAX_ID_LEN: usize = 127;

// node value
#[derive(Clone, Debug, Default)]
pub struct NodeValue {
    // e.g, "9000", "Node A", "Node B"
    pub name: String,
    // value of an integer, e.g., 2024
    pub num_val: i64,
}

/*
    During the depth-first traversal of a binary tree,
    there are three times we arrive at a binary tree node:

    (1) from its parent
    (2) from its left child
    (3) from its right child

    We can use the following node states to represent different stages
    when we walk through a binary tree node in a non-recursive algorithm.

                 |
                 |  NS_FROM_UP
                 |
                 v
          ----------------
          |              |
          | BiTree Node  |
          ----------------
                ^  ^
               /    \
              /      \
             /        \
    NS_FROM_LEFT        NS_FROM_RIGHT

    It is a simple finite-state machine, with the following state transition:

     NS_FROM_UP  --->  NS_FROM_LEFT  ---> NS_FROM_RIGHT

    For a non-recursive pre-order traversal,
      we need to visit the top node on the stack when it is at state NS_FROM_UP.
    For a non-recursive in-order traversal,
      we need to visit the top node on the stack when it is at state NS_FROM_LEFT.
    For a non-recursive post-order traversal,
      we need to visit the top node on the stack when it is at state NS_FROM_RIGHT.
 */
#[allow(non_camel_case_types, clippy::upper_case_acronyms, dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeState {
    NS_FROM_UP,    // 0
    NS_FROM_LEFT,  // 1
    NS_FROM_RIGHT, // 2
}

pub struct BiTreeNode {
    /*
     The value of a binary tree node:
     1. an integer for representing the node's value (e.g., 300),
     2. a string for representing its node name
     */
    pub value: NodeValue,
    // left subtree
    pub left_child: BiTreeLink,
    // right subtree
    pub right_child: BiTreeLink,
    // the current state when this node is pushed on the data stack (in non-recursive traversals)
    #[allow(dead_code)]
    pub state: NodeState,
    // whether this node has been visited
    pub visited: bool,
}

// A (possibly empty) owned binary tree: the Rust counterpart of a BiTreeNodePtr that may be NULL.
pub type BiTreeLink = Option<Box<BiTreeNode>>;

pub type NodeVisitor = fn(&mut BiTreeNode);

// Create a binary tree node.
pub fn create_binary_tree_node(
    num_val: i64,
    node_name: Option<&str>,
    left: BiTreeLink,
    right: BiTreeLink,
) -> Box<BiTreeNode> {
    // If node_name is not specified, we use the string representation of num_val as its node name.
    let name = match node_name {
        None => num_val.to_string(),
        Some(s) => s.chars().take(MAX_ID_LEN - 1).collect(),
    };
    Box::new(BiTreeNode {
        value: NodeValue { name, num_val },
        left_child: left,
        right_child: right,
        state: NodeState::NS_FROM_UP,
        visited: false,
    })
}

// The tree is released automatically when its owner (the root link) is dropped.

#[allow(dead_code)]
pub fn pre_order_traversal(root: &mut BiTreeLink, visit: NodeVisitor) {
    if let Some(r) = root {
        visit(r);
        pre_order_traversal(&mut r.left_child, visit);
        pre_order_traversal(&mut r.right_child, visit);
    }
}

pub fn in_order_traversal(root: &mut BiTreeLink, visit: NodeVisitor) {
    if let Some(r) = root {
        in_order_traversal(&mut r.left_child, visit);
        visit(r);
        in_order_traversal(&mut r.right_child, visit);
    }
}

#[allow(dead_code)]
pub fn post_order_traversal(root: &mut BiTreeLink, visit: NodeVisitor) {
    if let Some(r) = root {
        post_order_traversal(&mut r.left_child, visit);
        post_order_traversal(&mut r.right_child, visit);
        visit(r);
    }
}

pub fn gen_one_image(root: &BiTreeLink, graph_name: &str, file_name: &str, seq_no: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    bi_tree_to_dot(root, &dot_file_name, graph_name, true);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux), like system()
    let _ = Command::new("sh").arg("-c").arg(command).status();
}

fn display_visited(f: &mut impl Write, root: &BiTreeLink) {
    if let Some(n) = root {
        if n.visited {
            let _ = writeln!(f, "\"{}\" [color=red]", n.value.name);
        } else {
            let _ = writeln!(f, "\"{}\"", n.value.name);
        }
        display_visited(f, &n.left_child);
        display_visited(f, &n.right_child);
    }
}

/*
    Dot Files

    We assume each node has a distinct key value.

          100
         /   \
       98    101
      /  \
    97    99

    digraph OutBiTree {
    "100" -> {"98"} [label="L"]
    "100" -> {"101"} [label="R"]
    "98" -> {"97"} [label="L"]
    "98" -> {"99"} [label="R"]
    "97" [color=red]
    }

    Force the left to right order of nodes (missing children are drawn as invisible nodes).

    https://stackoverflow.com/questions/29864726/force-the-left-to-right-order-of-nodes-in-graphviz
 */
pub fn bi_tree_to_dot(root: &BiTreeLink, file_path: &str, graph_name: &str, show_visited: bool) {
    let Ok(file) = File::create(file_path) else { return };
    let mut f = BufWriter::new(file);
    let edge_connector_str = "->";
    let _ = writeln!(f, "digraph {} {{", graph_name);

    // breadth-first traversal with a queue
    let mut queue: Queue<&BiTreeNode> = Queue::new();
    let mut hidden_node_cnt: i64 = 0;
    let hidden_node_prefix = "HD";
    if let Some(root) = root {
        queue.enqueue(root);
        while !queue.is_empty() {
            let cur_node = queue.dequeue();
            if cur_node.left_child.is_none() && cur_node.right_child.is_none() {
                continue;
            }
            for (child, label) in [(&cur_node.left_child, "L"), (&cur_node.right_child, "R")] {
                if let Some(c) = child {
                    let _ = writeln!(
                        f,
                        "\"{}\" {} {{\"{}\"}} [label=\"{}\"]",
                        cur_node.value.name, edge_connector_str, c.value.name, label
                    );
                    queue.enqueue(c);
                } else {
                    let _ = writeln!(
                        f,
                        "\"{}\" {} {{\"{}{}\"}} [label=\"{}\"] [style=invis]",
                        cur_node.value.name, edge_connector_str, hidden_node_prefix, hidden_node_cnt, label
                    );
                    let _ = writeln!(f, "\"{}{}\" [style=invis]", hidden_node_prefix, hidden_node_cnt);
                    hidden_node_cnt += 1;
                }
            }
        }
    }
    // "0" [color=red]
    if show_visited {
        display_visited(&mut f, root);
    }
    let _ = writeln!(f, "}}");
}

/////////////////////////////////// Binary Search Tree ///////////////////////////////////////////

// `node_link` plays the role of `BiTreeNodePtr *pNodePtr` in C: the link (parent's child field,
// or the root variable) that we may overwrite.
pub fn bi_tree_insert(node_link: &mut BiTreeLink, num_val: i64, node_name: Option<&str>) {
    match node_link {
        None => {
            *node_link = Some(create_binary_tree_node(num_val, node_name, None, None));
        }
        Some(node) => {
            if num_val < node.value.num_val {
                bi_tree_insert(&mut node.left_child, num_val, node_name);
            } else if num_val > node.value.num_val {
                bi_tree_insert(&mut node.right_child, num_val, node_name);
            } else {
                // If num_val is already in the binary search tree, do nothing.
            }
        }
    }
}

/*
    Please complete the code in Q1-Q5 (then uncomment the call in main.rs).

pub fn bi_tree_search(root: &BiTreeLink, num_val: i64) -> Option<&BiTreeNode> {
    match root {
        ______Q1______ => ______Q2______,
        Some(node) => {
            if num_val == node.value.num_val {
                ______Q3______
            } else if num_val < node.value.num_val {
                ______Q4______
            } else { // num_val > node.value.num_val
                ______Q5______
            }
        }
    }
}
*/

pub fn bi_tree_min_value_node(root: &BiTreeLink) -> Option<&BiTreeNode> {
    let mut cur = root.as_deref()?;
    // Get the left-most node
    while let Some(left) = cur.left_child.as_deref() {
        cur = left;
    }
    Some(cur)
}

#[derive(Clone, Copy)]
enum Dir {
    Left,
    Right,
}

// Follow `path` from the root and return the link reached (the C code's *pNodePtr).
fn link_at<'a>(root: &'a mut BiTreeLink, path: &[Dir]) -> &'a mut BiTreeLink {
    let mut link = root;
    for d in path {
        let node = link.as_mut().expect("valid path");
        link = match d {
            Dir::Left => &mut node.left_child,
            Dir::Right => &mut node.right_child,
        };
    }
    link
}

pub fn bi_tree_delete(root: &mut BiTreeLink, num_val: i64) {
    bi_tree_delete_rec(root, &mut Vec::new(), num_val);
}

/*
    The whole tree (root) is only needed for generating the image of the binary search tree.
    In this recursive function, the link at `path` (from root) might point to a sub-tree in the BST.

    In C, both pRoot and pNodePtr are passed. Rust does not allow a mutable reference into
    the tree while the whole tree is being read (for the image), so the current position is
    represented by the path from the root instead.
 */
fn bi_tree_delete_rec(root: &mut BiTreeLink, path: &mut Vec<Dir>, num_val: i64) {
    static CNT: AtomicI64 = AtomicI64::new(0);

    let node_link = link_at(root, path);
    let Some(node) = node_link else { return };
    if num_val < node.value.num_val {
        path.push(Dir::Left);
        bi_tree_delete_rec(root, path, num_val);
    } else if num_val > node.value.num_val {
        path.push(Dir::Right);
        bi_tree_delete_rec(root, path, num_val);
    } else {
        /************************************************************************
            If the node (to be deleted) has:

                0 child:
                    left_child == None && right_child == None    // case 00

                1 child:
                    left_child == None && right_child != None    // case 01
                    or
                    left_child != None && right_child == None    // case 10

                2 children:
                    left_child != None && right_child != None    // case 11
         **************************************************************************/
        if node.left_child.is_none() || node.right_child.is_none() {
            // case 00, case 01 and case 10
            let mut old = node_link.take().unwrap();
            println!("deleting {}", old.value.num_val);
            let tmp = if old.left_child.is_none() {
                old.right_child.take()
            } else {
                old.left_child.take()
            };
            // the deleted node is freed here
            drop(old);
            *link_at(root, path) = tmp;

            let c = CNT.fetch_add(1, Ordering::Relaxed) + 1;
            gen_one_image(root, "BiTreeDelete", "images/BiTreeDelete", c);
        } else {
            // case 11:  with two children
            // Get node's in-order successor, which is the left-most node in its right sub-tree.
            let mut succ = node.right_child.as_mut().unwrap();
            while succ.left_child.is_some() {
                succ = succ.left_child.as_mut().unwrap();
            }
            // (Swapping is done for clearer debugging output)
            // Swap the values of the node and its in-order successor
            // (node and succ can't be borrowed mutably at the same time, so swap via a copy)
            let succ_val = std::mem::replace(&mut succ.value, NodeValue::default());
            let node_val = std::mem::replace(&mut node.value, succ_val);
            let mut succ = node.right_child.as_mut().unwrap();
            while succ.left_child.is_some() {
                succ = succ.left_child.as_mut().unwrap();
            }
            succ.value = node_val;
            let target = succ.value.num_val;

            // Display the inconsistent state
            let c = CNT.fetch_add(1, Ordering::Relaxed) + 1;
            gen_one_image(root, "BiTreeDelete", "images/BiTreeDelete", c);
            // Now, num_val is in the right sub-tree. Let us recursively delete it.
            // Temporarily, the whole binary search tree is at an inconsistent state.
            // It will become consistent when the deletion is really done.
            path.push(Dir::Right);
            bi_tree_delete_rec(root, path, target);
        }
    }
}
