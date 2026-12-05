//! Binary tree and its traversal (recursive and non-recursive).
//!
//! The nodes live in an arena (`Vec<BiTreeNode>`) and are addressed by `NodeId`, so that
//! a non-recursive traversal can keep node ids on its own stack while the visitor
//! mutates the nodes and the whole tree is dumped to a dot file.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};

use crate::queue::Queue;
use crate::stack::Stack;

pub type NodeId = usize;

// Node value
#[derive(Clone, Debug)]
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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeState {
    FromUp,    // 0
    FromLeft,  // 1
    FromRight, // 2
}

pub struct BiTreeNode {
    /*
     The value of a binary tree node:

     1. an integer for representing the node's value (e.g., 300),

     2. a string for representing its node name
     */
    pub value: NodeValue,
    // left subtree
    pub left_child: Option<NodeId>,
    // right subtree
    pub right_child: Option<NodeId>,
    // the current state when this node is pushed on the data stack (in non-recursive traversals)
    pub state: NodeState,
    // whether this node has been visited
    pub visited: bool,
}

/// A visitor may modify the node (e.g., mark it as visited).
pub type NodeVisitor = fn(&mut BiTreeNode);

pub struct BiTree {
    nodes: Vec<BiTreeNode>,
    pub root: Option<NodeId>,
}

/// Run a shell command, like system() in C.
pub fn system(command: &str) {
    let _ = Command::new("sh").arg("-c").arg(command).status();
}

// "static long cnt" inside PreOrderTraversal2() and PostOrderTraversal2() in the C version
static PRE_ORDER2_CNT: AtomicI64 = AtomicI64::new(0);
static POST_ORDER2_CNT: AtomicI64 = AtomicI64::new(0);

impl BiTree {
    fn n(&mut self, id: NodeId) -> &mut BiTreeNode {
        &mut self.nodes[id]
    }

    pub fn node(&self, id: NodeId) -> &BiTreeNode {
        &self.nodes[id]
    }

    /*
        Create a binary tree node.
     */
    pub fn create_node(&mut self, num_val: i64, node_name: Option<&str>, left: Option<NodeId>, right: Option<NodeId>) -> NodeId {
        // If node_name is not specified, we use the string representation of num_val as its node name.
        let name = match node_name {
            None => num_val.to_string(),
            Some(s) => s.to_string(),
        };
        self.nodes.push(BiTreeNode {
            value: NodeValue { name, num_val },
            left_child: left,
            right_child: right,
            state: NodeState::FromUp,
            visited: false,
        });
        self.nodes.len() - 1
    }

    pub fn create_binary_tree() -> BiTree {
        /*********************************

               100
              /   \
            98    101
           /  \
         97    99

         *********************************/
        let mut t = BiTree { nodes: Vec::new(), root: None };
        // To be simple, let's manually create the binary tree.
        let left_left = t.create_node(97, None, None, None);
        let left_right = t.create_node(99, None, None, None);
        let left = t.create_node(98, None, Some(left_left), Some(left_right));
        let right = t.create_node(101, None, None, None);
        let root = t.create_node(100, None, Some(left), Some(right));
        // Alternatively, the nodes can be given names such as "Node A", "Node B", ...
        t.root = Some(root);
        t
    }

    pub fn reset_node_state(&mut self, root: Option<NodeId>) {
        if let Some(id) = root {
            let (l, r) = (self.node(id).left_child, self.node(id).right_child);
            self.reset_node_state(l);
            self.reset_node_state(r);
            self.n(id).visited = false;
        }
    }

    pub fn pre_order_traversal(&mut self, root: Option<NodeId>, visit: NodeVisitor) {
        if let Some(id) = root {
            visit(self.n(id));
            let (l, r) = (self.node(id).left_child, self.node(id).right_child);
            self.pre_order_traversal(l, visit);
            self.pre_order_traversal(r, visit);
        }
    }

    pub fn in_order_traversal(&mut self, root: Option<NodeId>, visit: NodeVisitor) {
        if let Some(id) = root {
            let (l, r) = (self.node(id).left_child, self.node(id).right_child);
            self.in_order_traversal(l, visit);
            visit(self.n(id));
            self.in_order_traversal(r, visit);
        }
    }

    pub fn post_order_traversal(&mut self, root: Option<NodeId>, visit: NodeVisitor) {
        if let Some(id) = root {
            let (l, r) = (self.node(id).left_child, self.node(id).right_child);
            self.post_order_traversal(l, visit);
            self.post_order_traversal(r, visit);
            visit(self.n(id));
        }
    }

    pub fn pre_order_traversal2(&mut self, root: Option<NodeId>, visit: NodeVisitor) {
        let Some(root) = root else {
            return;
        };
        let mut stack = Stack::new();
        self.n(root).state = NodeState::FromUp;

        self.gen_one_image(Some(root), "PreOrderTraversal2", "images/PreOrderTraversal2", PRE_ORDER2_CNT.load(Ordering::Relaxed));

        stack.push(root);
        while !stack.is_empty() {
            let cur = *stack.peek();
            match self.node(cur).state {
                NodeState::FromUp => {
                    visit(self.n(cur));
                    let cnt = PRE_ORDER2_CNT.fetch_add(1, Ordering::Relaxed) + 1;
                    self.gen_one_image(Some(root), "PreOrderTraversal2", "images/PreOrderTraversal2", cnt);
                    // When cur becomes the top node again, it means we have visited its left sub-tree.
                    self.n(cur).state = NodeState::FromLeft;
                    // Push its left child (if existing)
                    if let Some(l) = self.node(cur).left_child {
                        self.n(l).state = NodeState::FromUp;
                        stack.push(l);
                    }
                }
                NodeState::FromLeft => {
                    // When cur becomes the top node again, it means we have visited its right sub-tree.
                    self.n(cur).state = NodeState::FromRight;
                    if let Some(r) = self.node(cur).right_child {
                        self.n(r).state = NodeState::FromUp;
                        stack.push(r);
                    }
                }
                NodeState::FromRight => {
                    // We can pop the node now
                    stack.pop();
                }
            }
        }
    }

    /*
        Please complete the code in Q1-Q5.

        Non-recursive in-order traversal.

    pub fn in_order_traversal2(&mut self, root: Option<NodeId>, visit: NodeVisitor) {
        let Some(root) = root else {
            return;
        };
        let mut stack = Stack::new();
        self.n(root).state = NodeState::FromUp;

        stack.push(root);
        while !stack.is_empty() {
            let cur = *stack.peek();

            match self.node(cur).state {
                NodeState::FromUp => {
                    ______Q1______;
                    if let Some(l) = self.node(cur).left_child {
                        ______Q2______;
                        stack.push(l);
                    }
                }
                NodeState::FromLeft => {
                    ______Q3______;
                    ______Q4______;
                    if let Some(r) = self.node(cur).right_child {
                        self.n(r).state = NodeState::FromUp;
                        stack.push(r);
                    }
                }
                NodeState::FromRight => {
                    ______Q5______;
                }
            }
        }
    }
     */

    pub fn post_order_traversal2(&mut self, root: Option<NodeId>, visit: NodeVisitor) {
        let Some(root) = root else {
            return;
        };
        let mut stack = Stack::new();
        self.n(root).state = NodeState::FromUp;

        self.gen_one_image(Some(root), "PostOrderTraversal2", "images/PostOrderTraversal2", POST_ORDER2_CNT.load(Ordering::Relaxed));

        stack.push(root);
        while !stack.is_empty() {
            let cur = *stack.peek();
            match self.node(cur).state {
                NodeState::FromUp => {
                    // When cur becomes the top node again, it means we have visited its left sub-tree.
                    self.n(cur).state = NodeState::FromLeft;
                    // Push its left child (if existing)
                    if let Some(l) = self.node(cur).left_child {
                        self.n(l).state = NodeState::FromUp;
                        stack.push(l);
                    }
                }
                NodeState::FromLeft => {
                    // When cur becomes the top node again, it means we have visited its right sub-tree.
                    self.n(cur).state = NodeState::FromRight;
                    // Push its right child (if existing)
                    if let Some(r) = self.node(cur).right_child {
                        self.n(r).state = NodeState::FromUp;
                        stack.push(r);
                    }
                }
                NodeState::FromRight => {
                    visit(self.n(cur));
                    let cnt = POST_ORDER2_CNT.fetch_add(1, Ordering::Relaxed) + 1;
                    self.gen_one_image(Some(root), "PostOrderTraversal2", "images/PostOrderTraversal2", cnt);
                    // We can pop the node now
                    stack.pop();
                }
            }
        }
    }

    pub fn non_recursive_traversal(&mut self, root: Option<NodeId>, visit: NodeVisitor, when_to_visit: NodeState) {
        let Some(root) = root else {
            return;
        };
        let mut stack = Stack::new();
        self.n(root).state = NodeState::FromUp;

        stack.push(root);
        while !stack.is_empty() {
            let cur = *stack.peek();
            if self.node(cur).state == when_to_visit {
                visit(self.n(cur));
            }
            match self.node(cur).state {
                NodeState::FromUp => {
                    // When cur becomes the top node again, it means we have visited its left sub-tree.
                    self.n(cur).state = NodeState::FromLeft;
                    // Push its left child (if existing)
                    if let Some(l) = self.node(cur).left_child {
                        self.n(l).state = NodeState::FromUp;
                        stack.push(l);
                    }
                }
                NodeState::FromLeft => {
                    // When cur becomes the top node again, it means we have visited its right sub-tree.
                    self.n(cur).state = NodeState::FromRight;
                    // Push its right child (if existing)
                    if let Some(r) = self.node(cur).right_child {
                        self.n(r).state = NodeState::FromUp;
                        stack.push(r);
                    }
                }
                NodeState::FromRight => {
                    // We can pop the node now
                    stack.pop();
                }
            }
        }
    }

    pub fn gen_one_image(&self, root: Option<NodeId>, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.bi_tree2dot(root, &dot_file_name, graph_name, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux)
        system(&command);
    }

    fn display_visited(&self, out: &mut impl Write, root: Option<NodeId>) -> std::io::Result<()> {
        if let Some(id) = root {
            let n = self.node(id);
            if n.visited {
                writeln!(out, "\"{}\" [color=red]", n.value.name)?;
            }
            self.display_visited(out, n.left_child)?;
            self.display_visited(out, n.right_child)?;
        }
        Ok(())
    }

    /*
        Dot Files

        We simple assume each node has a distinct key value.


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
    pub fn bi_tree2dot(&self, root: Option<NodeId>, file_path: &str, graph_name: &str, display_visited: bool) {
        if let Ok(f) = File::create(file_path) {
            let mut out = BufWriter::new(f);
            let _ = self.write_dot(&mut out, root, graph_name, display_visited);
        }
    }

    fn write_dot(&self, out: &mut impl Write, root: Option<NodeId>, graph_name: &str, display_visited: bool) -> std::io::Result<()> {
        let edge_connector_str = "->";
        writeln!(out, "digraph {} {{", graph_name)?;
        let mut queue = Queue::new();
        if let Some(r) = root {
            queue.enqueue(r);
            while !queue.is_empty() {
                let cur = self.node(queue.dequeue());
                if let Some(l) = cur.left_child {
                    writeln!(out, "\"{}\" {} {{\"{}\"}} [label=\"L\"]", cur.value.name, edge_connector_str, self.node(l).value.name)?;
                    queue.enqueue(l);
                }
                if let Some(r) = cur.right_child {
                    writeln!(out, "\"{}\" {} {{\"{}\"}} [label=\"R\"]", cur.value.name, edge_connector_str, self.node(r).value.name)?;
                    queue.enqueue(r);
                }
            }
        }
        /*
        "0" [color=red]
         */
        if display_visited {
            self.display_visited(out, root)?;
        }
        writeln!(out, "}}")?;
        out.flush()
    }
}
