//! Binary trees: recursive and non-recursive (stack-based) traversals.
use std::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;
use std::rc::Rc;
use std::sync::atomic::{AtomicI64, Ordering};

use crate::queue::Queue;
use crate::stack::Stack;

// Max length of an identifier (e.g., the name for a tree node)
const MAX_ID_LEN: usize = 127;

// node value
#[derive(Clone, Debug, Default)]
pub struct NodeValue {
    // e.g, "9000", "Node A", "Node B"
    pub name: String,
    // value of an integer, e.g., 2024
    #[allow(dead_code)]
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

    For more information about the finite-state machine (Finite Automata, including DFA/NFA),
    please refer to COMP9102 (Programming Languages and Compilers).

    For a non-recursive pre-order traversal,
      we need to visit the top node on the stack when it is at state NS_FROM_UP.
    For a non-recursive in-order traversal,
      we need to visit the top node on the stack when it is at state NS_FROM_LEFT.
    For a non-recursive post-order traversal,
      we need to visit the top node on the stack when it is at state NS_FROM_RIGHT.
 */
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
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
    pub left_child: Option<BiTreeNodePtr>,
    // right subtree
    pub right_child: Option<BiTreeNodePtr>,
    // the current state when this node is pushed on the data stack (in non-recursive traversals)
    pub state: NodeState,
    // whether this node has been visited
    pub visited: bool,
}

// A shared, mutable pointer to a tree node (the node can be referenced by
// its parent and by the data stack/queue at the same time).
pub type BiTreeNodePtr = Rc<RefCell<BiTreeNode>>;

pub type NodeVisitor = fn(&BiTreeNodePtr);

// Create a binary tree node.
pub fn create_binary_tree_node(
    num_val: i64,
    node_name: Option<&str>,
    left: Option<BiTreeNodePtr>,
    right: Option<BiTreeNodePtr>,
) -> BiTreeNodePtr {
    // If node_name is not specified, we use the string representation of num_val as its node name.
    let name = match node_name {
        None => num_val.to_string(),
        Some(s) => s.chars().take(MAX_ID_LEN - 1).collect(),
    };
    Rc::new(RefCell::new(BiTreeNode {
        value: NodeValue { name, num_val },
        left_child: left,
        right_child: right,
        state: NodeState::NS_FROM_UP,
        visited: false,
    }))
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
    // (Alternative: name the nodes "Node A", "Node B", ... via Some("Node A").)
    let left_left = create_binary_tree_node(97, None, None, None);
    let left_right = create_binary_tree_node(99, None, None, None);
    let left = create_binary_tree_node(98, None, Some(left_left), Some(left_right));
    let right = create_binary_tree_node(101, None, None, None);
    create_binary_tree_node(100, None, Some(left), Some(right))
}

// The tree is released automatically when the last Rc to the root is dropped.

pub fn reset_node_state(root: Option<&BiTreeNodePtr>) {
    if let Some(r) = root {
        let n = r.borrow();
        reset_node_state(n.left_child.as_ref());
        reset_node_state(n.right_child.as_ref());
        drop(n);
        r.borrow_mut().visited = false;
    }
}

fn children(node: &BiTreeNodePtr) -> (Option<BiTreeNodePtr>, Option<BiTreeNodePtr>) {
    let n = node.borrow();
    (n.left_child.clone(), n.right_child.clone())
}

pub fn pre_order_traversal(root: Option<&BiTreeNodePtr>, visit: NodeVisitor) {
    if let Some(r) = root {
        visit(r);
        let (l, rt) = children(r);
        pre_order_traversal(l.as_ref(), visit);
        pre_order_traversal(rt.as_ref(), visit);
    }
}

pub fn in_order_traversal(root: Option<&BiTreeNodePtr>, visit: NodeVisitor) {
    if let Some(r) = root {
        let (l, rt) = children(r);
        in_order_traversal(l.as_ref(), visit);
        visit(r);
        in_order_traversal(rt.as_ref(), visit);
    }
}

pub fn post_order_traversal(root: Option<&BiTreeNodePtr>, visit: NodeVisitor) {
    if let Some(r) = root {
        let (l, rt) = children(r);
        post_order_traversal(l.as_ref(), visit);
        post_order_traversal(rt.as_ref(), visit);
        visit(r);
    }
}

// Set the state of child (if existing) to NS_FROM_UP and push it onto the stack
fn push_child(stack: &mut Stack<BiTreeNodePtr>, child: Option<BiTreeNodePtr>) {
    if let Some(c) = child {
        c.borrow_mut().state = NodeState::NS_FROM_UP;
        stack.push(c);
    }
}

pub fn pre_order_traversal2(root: Option<&BiTreeNodePtr>, visit: NodeVisitor) {
    static CNT: AtomicI64 = AtomicI64::new(0);

    if let Some(root) = root {
        let mut stack: Stack<BiTreeNodePtr> = Stack::new();
        root.borrow_mut().state = NodeState::NS_FROM_UP;

        gen_one_image(Some(root), "PreOrderTraversal2", "images/PreOrderTraversal2", CNT.load(Ordering::Relaxed));

        stack.push(root.clone());
        while !stack.is_empty() {
            let cur_node = stack.peek();
            let state = cur_node.borrow().state;
            match state {
                NodeState::NS_FROM_UP => {
                    visit(&cur_node);
                    let c = CNT.fetch_add(1, Ordering::Relaxed) + 1;
                    gen_one_image(Some(root), "PreOrderTraversal2", "images/PreOrderTraversal2", c);
                    // When cur_node becomes the top node again, it means we have visited its left sub-tree.
                    cur_node.borrow_mut().state = NodeState::NS_FROM_LEFT;
                    // Push its left child (if existing)
                    push_child(&mut stack, children(&cur_node).0);
                }
                NodeState::NS_FROM_LEFT => {
                    // When cur_node becomes the top node again, it means we have visited its right sub-tree.
                    cur_node.borrow_mut().state = NodeState::NS_FROM_RIGHT;
                    push_child(&mut stack, children(&cur_node).1);
                }
                NodeState::NS_FROM_RIGHT => {
                    // We can pop the node now
                    stack.pop();
                }
            }
        }
    }
}

/*
    Please complete the code in Q1-Q5 (then uncomment the call in main.rs).

    Non-recursive in-order traversal.

pub fn in_order_traversal2(root: Option<&BiTreeNodePtr>, visit: NodeVisitor) {
    if let Some(root) = root {
        let mut stack: Stack<BiTreeNodePtr> = Stack::new();
        root.borrow_mut().state = NodeState::NS_FROM_UP;

        stack.push(root.clone());
        while !stack.is_empty() {
            let cur_node = stack.peek();
            let state = cur_node.borrow().state;
            match state {
                NodeState::NS_FROM_UP => {
                    ______Q1______;
                    if let Some(left) = children(&cur_node).0 {
                        ______Q2______;
                        stack.push(left);
                    }
                }
                NodeState::NS_FROM_LEFT => {
                    ______Q3______;
                    ______Q4______;
                    if let Some(right) = children(&cur_node).1 {
                        right.borrow_mut().state = NodeState::NS_FROM_UP;
                        stack.push(right);
                    }
                }
                NodeState::NS_FROM_RIGHT => {
                    ______Q5______;
                }
            }
        }
    }
}
*/

pub fn post_order_traversal2(root: Option<&BiTreeNodePtr>, visit: NodeVisitor) {
    static CNT: AtomicI64 = AtomicI64::new(0);

    if let Some(root) = root {
        let mut stack: Stack<BiTreeNodePtr> = Stack::new();
        root.borrow_mut().state = NodeState::NS_FROM_UP;

        gen_one_image(Some(root), "PostOrderTraversal2", "images/PostOrderTraversal2", CNT.load(Ordering::Relaxed));

        stack.push(root.clone());
        while !stack.is_empty() {
            let cur_node = stack.peek();
            let state = cur_node.borrow().state;
            match state {
                NodeState::NS_FROM_UP => {
                    // When cur_node becomes the top node again, it means we have visited its left sub-tree.
                    cur_node.borrow_mut().state = NodeState::NS_FROM_LEFT;
                    // Push its left child (if existing)
                    push_child(&mut stack, children(&cur_node).0);
                }
                NodeState::NS_FROM_LEFT => {
                    // when cur_node becomes the top node again, it means we have visited its right sub-tree.
                    cur_node.borrow_mut().state = NodeState::NS_FROM_RIGHT;
                    // Push its right child (if existing)
                    push_child(&mut stack, children(&cur_node).1);
                }
                NodeState::NS_FROM_RIGHT => {
                    visit(&cur_node);
                    let c = CNT.fetch_add(1, Ordering::Relaxed) + 1;
                    gen_one_image(Some(root), "PostOrderTraversal2", "images/PostOrderTraversal2", c);
                    // We can pop the node now
                    stack.pop();
                }
            }
        }
    }
}

pub fn gen_one_image(root: Option<&BiTreeNodePtr>, graph_name: &str, file_name: &str, seq_no: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    bi_tree_to_dot(root, &dot_file_name, graph_name, true);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux), like system()
    let _ = Command::new("sh").arg("-c").arg(command).status();
}

fn display_visited(f: &mut impl Write, root: Option<&BiTreeNodePtr>) {
    if let Some(r) = root {
        let n = r.borrow();
        if n.visited {
            let _ = writeln!(f, "\"{}\" [color=red]", n.value.name);
        }
        display_visited(f, n.left_child.as_ref());
        display_visited(f, n.right_child.as_ref());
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

    Force the left to right order of nodes.

    https://stackoverflow.com/questions/29864726/force-the-left-to-right-order-of-nodes-in-graphviz
 */
pub fn bi_tree_to_dot(root: Option<&BiTreeNodePtr>, file_path: &str, graph_name: &str, show_visited: bool) {
    let Ok(file) = File::create(file_path) else { return };
    let mut f = BufWriter::new(file);
    let edge_connector_str = "->";
    let _ = writeln!(f, "digraph {} {{", graph_name);

    // breadth-first traversal with a queue
    let mut queue: Queue<BiTreeNodePtr> = Queue::new();
    if let Some(root) = root {
        queue.enqueue(root.clone());
        while !queue.is_empty() {
            let cur_node = queue.dequeue();
            let n = cur_node.borrow();
            if let Some(l) = &n.left_child {
                let _ = writeln!(
                    f,
                    "\"{}\" {} {{\"{}\"}} [label=\"L\"]",
                    n.value.name,
                    edge_connector_str,
                    l.borrow().value.name
                );
                queue.enqueue(l.clone());
            }
            if let Some(r) = &n.right_child {
                let _ = writeln!(
                    f,
                    "\"{}\" {} {{\"{}\"}} [label=\"R\"]",
                    n.value.name,
                    edge_connector_str,
                    r.borrow().value.name
                );
                queue.enqueue(r.clone());
            }
        }
    }
    // "0" [color=red]
    if show_visited {
        display_visited(&mut f, root);
    }
    let _ = writeln!(f, "}}");
}
