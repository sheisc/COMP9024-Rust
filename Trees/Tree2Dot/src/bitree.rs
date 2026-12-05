use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::queue::Queue;

// Max length of an identifier (e.g., the name for a tree node)
pub const MAX_ID_LEN: usize = 127;

#[allow(dead_code)]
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
    // the current state when this node is pushed on the data stack (in non-recursive DFS traversals)
    pub state: NodeState,
    // whether this node has been visited
    pub visited: bool,
}

pub type BiTreeNodePtr = Box<BiTreeNode>;

/*
  Create a binary tree node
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

pub fn create_binary_tree() -> BiTreeNodePtr {
    /*********************************

           100
          /   \
        98    101
       /  \
     97    99

     *********************************/
    // To be simple, let's manually create the binary tree.
    let left_left = create_binary_tree_node(97, None, None, None);
    let left_right = create_binary_tree_node(99, None, None, None);
    let left = create_binary_tree_node(98, None, Some(left_left), Some(left_right));
    let right = create_binary_tree_node(101, None, None, None);
    create_binary_tree_node(100, None, Some(left), Some(right))
    // Alternatively, with node names:
    //   create_binary_tree_node(97, Some("Node A"), None, None), ...
}

// The tree is released automatically when the root Box is dropped
// (ReleaseBinaryTree() in C frees the nodes in postorder).

pub fn gen_one_image(root: Option<&BiTreeNode>, graph_name: &str, file_name: &str, seq_no: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    bi_tree_2_dot(root, &dot_file_name, graph_name, true);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);

    println!("{}", command);

    // Execute the command in a child process (like system() in C: fork() + exec() on Linux)
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}

fn display_visited(dot_file: &mut impl Write, root: Option<&BiTreeNode>) -> std::io::Result<()> {
    if let Some(r) = root {
        if r.visited {
            writeln!(dot_file, "\"{}\" [color=red]", r.value.name)?;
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


    digraph OurBiTree {
    "100" -> {"98"} [label="L"]
    "100" -> {"101"} [label="R"]
    "98" -> {"97"} [label="L"]
    "98" -> {"99"} [label="R"]
    "97" [color=red]
    }

    Force the left to right order of nodes.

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

    // breadth-first traversal
    let mut queue: Queue<&BiTreeNode> = Queue::new();
    if let Some(r) = root {
        queue.enqueue(r);
        while !queue.is_empty() {
            let cur = queue.dequeue();
            if let Some(l) = cur.left_child.as_deref() {
                writeln!(dot_file, "\"{}\" {} {{\"{}\"}} [label=\"L\"]", cur.value.name, edge_connector_str, l.value.name)?;
                queue.enqueue(l);
            }
            if let Some(rc) = cur.right_child.as_deref() {
                writeln!(dot_file, "\"{}\" {} {{\"{}\"}} [label=\"R\"]", cur.value.name, edge_connector_str, rc.value.name)?;
                queue.enqueue(rc);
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
