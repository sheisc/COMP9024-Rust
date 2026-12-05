use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::queue::Queue;

use std::sync::atomic::{AtomicI64, Ordering};

// Max length of an identifier (e.g., the name for a tree node)
pub const MAX_ID_LEN: usize = 127;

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
                 |  FromUp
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
       FromLeft        FromRight

    It is a simple finite-state machine, with the following state transition:

     FromUp  --->  FromLeft  ---> FromRight

    For more information about the finite-state machine (Finite Automata, including DFA/NFA),
    please refer to COMP9102 (Programming Languages and Compilers).

    For a non-recursive pre-order traversal,
      we need to visit the top node on the stack when it is at state FromUp.
    For a non-recursive in-order traversal,
      we need to visit the top node on the stack when it is at state FromLeft.
    For a non-recursive post-order traversal,
      we need to visit the top node on the stack when it is at state FromRight.
 */
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState {
    FromUp,    // 0
    FromLeft,  // 1
    FromRight, // 2
}

#[allow(dead_code)]
pub struct BiTreeNode {
    /*
     The value of a binary tree node:

     1. an integer for representing the node's value (e.g., 300),

     2. a string for representing its node name
     */
    pub value: NodeValue,
    // left subtree
    pub left_child: Option<Box<BiTreeNode>>,
    // right subtree
    pub right_child: Option<Box<BiTreeNode>>,
    // the current state when this node is pushed on the data stack (in non-recursive traversals)
    pub state: NodeState,
    // whether this node has been visited
    pub visited: bool,
}

pub type BiTreeNodePtr = Box<BiTreeNode>;

/*
    Create a binary tree node.
 */
pub fn create_binary_tree_node(
    num_val: i64,
    node_name: Option<&str>,
    left: Option<BiTreeNodePtr>,
    right: Option<BiTreeNodePtr>,
) -> BiTreeNodePtr {
    // If node_name is not specified, we use the string representation of num_val as its node name.
    let mut name = match node_name {
        None => num_val.to_string(),
        Some(s) => s.to_string(),
    };
    name.truncate(MAX_ID_LEN - 1);
    Box::new(BiTreeNode {
        value: NodeValue { name, num_val },
        left_child: left,
        right_child: right,
        state: NodeState::FromUp,
        visited: false,
    })
}

// A link to a (sub)tree: None stands for an empty tree (NULL in C)
pub type Link = Option<BiTreeNodePtr>;

// The tree is released automatically when the root Box is dropped
// (ReleaseBinaryTree() in C frees the nodes in postorder).

#[allow(dead_code)]
pub fn pre_order_traversal(root: Option<&mut BiTreeNode>, visit: &mut dyn FnMut(&mut BiTreeNode)) {
    if let Some(r) = root {
        visit(r);
        pre_order_traversal(r.left_child.as_deref_mut(), visit);
        pre_order_traversal(r.right_child.as_deref_mut(), visit);
    }
}

pub fn in_order_traversal(root: Option<&mut BiTreeNode>, visit: &mut dyn FnMut(&mut BiTreeNode)) {
    if let Some(r) = root {
        in_order_traversal(r.left_child.as_deref_mut(), visit);
        visit(r);
        in_order_traversal(r.right_child.as_deref_mut(), visit);
    }
}

#[allow(dead_code)]
pub fn post_order_traversal(root: Option<&mut BiTreeNode>, visit: &mut dyn FnMut(&mut BiTreeNode)) {
    if let Some(r) = root {
        post_order_traversal(r.left_child.as_deref_mut(), visit);
        post_order_traversal(r.right_child.as_deref_mut(), visit);
        visit(r);
    }
}

pub fn gen_one_image(root: Option<&BiTreeNode>, graph_name: &str, file_name: &str, seq_no: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    bi_tree_2_dot(root, &dot_file_name, graph_name, true);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);

    //println!("{}", command);

    // Execute the command in a child process (like system() in C: fork() + exec() on Linux)
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}

fn display_visited(dot_file: &mut impl Write, root: Option<&BiTreeNode>) -> std::io::Result<()> {
    if let Some(r) = root {
        if r.visited {
            writeln!(dot_file, "\"{}\" [color=red]", r.value.name)?;
        } else {
            writeln!(dot_file, "\"{}\"", r.value.name)?;
        }
        display_visited(dot_file, r.left_child.as_deref())?;
        display_visited(dot_file, r.right_child.as_deref())?;
    }
    Ok(())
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

    Force the left to right order of nodes (by adding invisible nodes for missing children).

    https://stackoverflow.com/questions/29864726/force-the-left-to-right-order-of-nodes-in-graphviz
 */
fn write_dot(
    dot_file: &mut impl Write,
    root: Option<&BiTreeNode>,
    graph_name: &str,
    display_visited_nodes: bool,
) -> std::io::Result<()> {
    let edge_connector_str = "->";
    writeln!(dot_file, "digraph {} {{", graph_name)?;

    let mut queue: Queue<&BiTreeNode> = Queue::new();
    let mut hidden_node_cnt: i64 = 0;
    let hidden_node_prefix = "HD";
    if let Some(r) = root {
        queue.enqueue(r);
        while !queue.is_empty() {
            let cur = queue.dequeue();
            if cur.left_child.is_none() && cur.right_child.is_none() {
                continue;
            }

            if let Some(l) = cur.left_child.as_deref() {
                writeln!(dot_file, "\"{}\" {} {{\"{}\"}} [label=\"L\"]", cur.value.name, edge_connector_str, l.value.name)?;
                queue.enqueue(l);
            } else {
                writeln!(
                    dot_file,
                    "\"{}\" {} {{\"{}{}\"}} [label=\"L\"] [style=invis]",
                    cur.value.name, edge_connector_str, hidden_node_prefix, hidden_node_cnt
                )?;
                writeln!(dot_file, "\"{}{}\" [style=invis]", hidden_node_prefix, hidden_node_cnt)?;
                hidden_node_cnt += 1;
            }
            if let Some(rc) = cur.right_child.as_deref() {
                writeln!(dot_file, "\"{}\" {} {{\"{}\"}} [label=\"R\"]", cur.value.name, edge_connector_str, rc.value.name)?;
                queue.enqueue(rc);
            } else {
                writeln!(
                    dot_file,
                    "\"{}\" {} {{\"{}{}\"}} [label=\"R\"] [style=invis]",
                    cur.value.name, edge_connector_str, hidden_node_prefix, hidden_node_cnt
                )?;
                writeln!(dot_file, "\"{}{}\" [style=invis]", hidden_node_prefix, hidden_node_cnt)?;
                hidden_node_cnt += 1;
            }
        }
    }
    /*
    "0" [color=red]
     */
    if display_visited_nodes {
        display_visited(dot_file, root)?;
    }
    writeln!(dot_file, "}}")?;
    dot_file.flush()
}

pub fn bi_tree_2_dot(root: Option<&BiTreeNode>, file_path: &str, graph_name: &str, display_visited: bool) {
    if let Ok(f) = File::create(file_path) {
        let mut w = BufWriter::new(f);
        let _ = write_dot(&mut w, root, graph_name, display_visited);
    }
}

/////////////////////////////////// Binary Search Tree ///////////////////////////////////////////

// `node_link` plays the role of `BiTreeNodePtr *pNodePtr` in C:
// it is the link (in the parent node, or the root variable) we may need to update.
pub fn bi_tree_insert(node_link: &mut Link, num_val: i64, node_name: Option<&str>) {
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

#[allow(dead_code)]
pub fn bi_tree_insert2(node: Link, num_val: i64, node_name: Option<&str>) -> Link {
    match node {
        None => Some(create_binary_tree_node(num_val, node_name, None, None)),
        Some(mut n) => {
            if num_val < n.value.num_val {
                n.left_child = bi_tree_insert2(n.left_child.take(), num_val, node_name);
            } else if num_val > n.value.num_val {
                n.right_child = bi_tree_insert2(n.right_child.take(), num_val, node_name);
            } else {
                // If num_val is already in the binary search tree, do nothing.
            }
            Some(n)
        }
    }
}

/*
    Please complete the code in Q1-Q5 (then uncomment the call in main.rs).

pub fn bi_tree_search(root: Option<&BiTreeNode>, num_val: i64) -> Option<&BiTreeNode> {
    if ______Q1______ {
        return ______Q2______;
    }
    let r = root.unwrap();
    if num_val == r.value.num_val {
        ______Q3______
    } else if num_val < r.value.num_val {
        ______Q4______
    } else { // num_val > r.value.num_val
        ______Q5______
    }
}
*/

pub fn bi_tree_min_value_node(root: Option<&BiTreeNode>) -> Option<&BiTreeNode> {
    let mut cur = root?;
    // Get the left-most node
    while let Some(l) = cur.left_child.as_deref() {
        cur = l;
    }
    Some(cur)
}

fn bi_tree_min_value_node_mut(root: &mut BiTreeNode) -> &mut BiTreeNode {
    let mut cur = root;
    // Get the left-most node
    while cur.left_child.is_some() {
        cur = cur.left_child.as_deref_mut().unwrap();
    }
    cur
}

// which child to follow from a node
#[derive(Clone, Copy)]
pub enum Dir {
    Left,
    Right,
}

// Follow `path` from the root link and return the link reached (the C pointer `pNodePtr`).
fn link_at<'a>(root: &'a mut Link, path: &[Dir]) -> &'a mut Link {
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

// static long cnt in BiTreeDelete() in C
static DELETE_CNT: AtomicI64 = AtomicI64::new(0);

fn gen_delete_image(root: &Link) {
    let cnt = DELETE_CNT.fetch_add(1, Ordering::SeqCst) + 1;
    gen_one_image(root.as_deref(), "BiTreeDelete", "images/BiTreeDelete", cnt);
}

/*
    The parameter `root` is only used for generating the image of the binary search tree.
    In this recursive function, the link at `path` (relative to root) might point to a sub-tree in the BST.

    In C, two pointers (pRoot and pNodePtr) can alias the same tree. Rust's borrow rules forbid
    holding a shared reference to the whole tree while mutating a sub-tree, so instead of
    `BiTreeNodePtr *pNodePtr` we keep the path (a sequence of left/right moves) from the root
    to the current link, and re-borrow the link from the root whenever we need it.
 */
pub fn bi_tree_delete(root: &mut Link, path: &mut Vec<Dir>, num_val: i64) {
    let node_link = link_at(root, path);
    let Some(node) = node_link.as_mut() else {
        return;
    };
    if num_val < node.value.num_val {
        path.push(Dir::Left);
        bi_tree_delete(root, path, num_val);
        path.pop();
    } else if num_val > node.value.num_val {
        path.push(Dir::Right);
        bi_tree_delete(root, path, num_val);
        path.pop();
    } else {
        /************************************************************************
            If the node (to be deleted) has:

                0 child:

                    leftChild == NULL && rightChild == NULL    // case 00

                1 child:

                    leftChild == NULL && rightChild != NULL    // case 01

                    or
                    leftChild != NULL && rightChild == NULL    // case 10

                2 children:

                    leftChild != NULL && rightChild != NULL    // case 11

         **************************************************************************/
        if node.left_child.is_none() {
            // case 00 and case 01
            let mut old = node_link.take().unwrap();
            println!("deleting {}", old.value.num_val);
            *node_link = old.right_child.take();
            // `old` is freed here
            drop(old);
            gen_delete_image(root);
        } else if node.right_child.is_none() {
            // case 10
            let mut old = node_link.take().unwrap();
            println!("deleting {}", old.value.num_val);
            *node_link = old.left_child.take();
            drop(old);
            gen_delete_image(root);
        } else {
            // case 11:  with two children
            // Get the node's in-order successor, which is left-most node in its right sub-tree.
            let successor = bi_tree_min_value_node_mut(node.right_child.as_deref_mut().unwrap());

            // (Swapping is done for clearer debugging output)
            // Swap the values of the node and its in-order successor
            std::mem::swap(&mut node.value, &mut successor.value);
            let successor_num_val = successor.value.num_val;

            // Display the inconsistent state
            gen_delete_image(root);
            // Now, num_val is in right sub-tree. Let us recursively delete it.
            // Temporarily, the whole binary search tree is at an inconsistent state.
            // It will become consistent when the deletion is really done.
            path.push(Dir::Right);
            bi_tree_delete(root, path, successor_num_val);
            path.pop();
        }
    }
}

// In this recursive function, node might point to a sub-tree in the BST.
#[allow(dead_code)]
pub fn bi_tree_delete2(node: Link, num_val: i64) -> Link {
    let mut n = node?;
    if num_val < n.value.num_val {
        n.left_child = bi_tree_delete2(n.left_child.take(), num_val);
    } else if num_val > n.value.num_val {
        n.right_child = bi_tree_delete2(n.right_child.take(), num_val);
    } else {
        // See the case analysis in bi_tree_delete()
        if n.left_child.is_none() {
            // case 00 and case 01
            println!("deleting {}", n.value.num_val);
            return n.right_child.take();
        } else if n.right_child.is_none() {
            // case 10
            println!("deleting {}", n.value.num_val);
            return n.left_child.take();
        } else {
            // case 11:  with two children
            // Get the node's in-order successor, which is left-most node in its right sub-tree.
            let successor = bi_tree_min_value_node_mut(n.right_child.as_deref_mut().unwrap());

            // (Swapping is done for clearer debugging output)
            // Swap the values of the node and its in-order successor
            std::mem::swap(&mut n.value, &mut successor.value);
            // Now, num_val is in right sub-tree. Let us recursively delete it.
            // Temporarily, the whole binary search tree is at an inconsistent state.
            // It will become consistent when the deletion is really done.
            n.right_child = bi_tree_delete2(n.right_child.take(), num_val);
        }
    }
    Some(n)
}
