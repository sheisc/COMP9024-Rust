//! Binary Search Tree with self-balancing (AVL tree).
//!
//! The C version manipulates `BiTreeNodePtr *pNodePtr` (a pointer to the link which points
//! to a sub-tree). In this Rust port the nodes live in an arena (`Vec<BiTreeNode>`) and are
//! addressed by `NodeId`; a `Link` names the slot (the root pointer, or the left/right child
//! field of a node) that plays the role of `pNodePtr`.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::queue::Queue;

pub type NodeId = usize;

// token value
#[derive(Clone, Debug)]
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
#[allow(dead_code)]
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
    #[allow(dead_code)]
    pub state: NodeState,
    // whether this node has been visited
    pub visited: bool,
    //
    pub height: i32,
}

/// The equivalent of `BiTreeNodePtr *pNodePtr` in the C code.
#[derive(Clone, Copy)]
pub enum Link {
    Root,
    Left(NodeId),
    Right(NodeId),
}

pub struct BiTree {
    nodes: Vec<BiTreeNode>,
    free_list: Vec<NodeId>,
    pub root: Option<NodeId>,
}

/// Run a shell command, like system() in C.
pub fn system(command: &str) {
    let _ = Command::new("sh").arg("-c").arg(command).status();
}

fn get_max(h1: i32, h2: i32) -> i32 {
    if h1 > h2 {
        h1
    } else {
        h2
    }
}

impl Default for BiTree {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
impl BiTree {
    /// An empty binary tree
    pub fn new() -> Self {
        BiTree { nodes: Vec::new(), free_list: Vec::new(), root: None }
    }

    pub fn node(&self, id: NodeId) -> &BiTreeNode {
        &self.nodes[id]
    }

    fn n(&mut self, id: NodeId) -> &mut BiTreeNode {
        &mut self.nodes[id]
    }

    fn get(&self, link: Link) -> Option<NodeId> {
        match link {
            Link::Root => self.root,
            Link::Left(p) => self.node(p).left_child,
            Link::Right(p) => self.node(p).right_child,
        }
    }

    fn set(&mut self, link: Link, v: Option<NodeId>) {
        match link {
            Link::Root => self.root = v,
            Link::Left(p) => self.n(p).left_child = v,
            Link::Right(p) => self.n(p).right_child = v,
        }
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
        let node = BiTreeNode {
            value: NodeValue { name, num_val },
            left_child: left,
            right_child: right,
            state: NodeState::FromUp,
            visited: false,
            height: 1,
        };
        if let Some(id) = self.free_list.pop() {
            self.nodes[id] = node;
            id
        } else {
            self.nodes.push(node);
            self.nodes.len() - 1
        }
    }

    fn free_node(&mut self, id: NodeId) {
        self.free_list.push(id);
    }

    pub fn pre_order_traversal(&self, root: Option<NodeId>, visit: &mut dyn FnMut(&BiTreeNode)) {
        if let Some(id) = root {
            visit(self.node(id));
            self.pre_order_traversal(self.node(id).left_child, visit);
            self.pre_order_traversal(self.node(id).right_child, visit);
        }
    }

    pub fn in_order_traversal(&self, root: Option<NodeId>, visit: &mut dyn FnMut(&BiTreeNode)) {
        if let Some(id) = root {
            self.in_order_traversal(self.node(id).left_child, visit);
            visit(self.node(id));
            self.in_order_traversal(self.node(id).right_child, visit);
        }
    }

    pub fn post_order_traversal(&self, root: Option<NodeId>, visit: &mut dyn FnMut(&BiTreeNode)) {
        if let Some(id) = root {
            self.post_order_traversal(self.node(id).left_child, visit);
            self.post_order_traversal(self.node(id).right_child, visit);
            visit(self.node(id));
        }
    }

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.bi_tree2dot(&dot_file_name, graph_name, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux)
        system(&command);
    }

    /// e.g., "50_H=3_B=0"
    fn label(&self, id: NodeId) -> String {
        let n = self.node(id);
        format!("{}_H={}_B={}", n.value.name, n.height, self.balance_factor(Some(id)))
    }

    fn display_visited(&self, out: &mut impl Write, root: Option<NodeId>) -> std::io::Result<()> {
        if let Some(id) = root {
            if self.node(id).visited {
                writeln!(out, "\"{}\" [color=red]", self.label(id))?;
            } else {
                writeln!(out, "\"{}\"", self.label(id))?;
            }
            self.display_visited(out, self.node(id).left_child)?;
            self.display_visited(out, self.node(id).right_child)?;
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

        Force the left to right order of nodes.

        https://stackoverflow.com/questions/29864726/force-the-left-to-right-order-of-nodes-in-graphviz
     */
    pub fn bi_tree2dot(&self, file_path: &str, graph_name: &str, display_visited: bool) {
        if let Ok(f) = File::create(file_path) {
            let mut out = BufWriter::new(f);
            let _ = self.write_dot(&mut out, graph_name, display_visited);
        }
    }

    fn write_dot(&self, out: &mut impl Write, graph_name: &str, display_visited: bool) -> std::io::Result<()> {
        let edge_connector_str = "->";
        writeln!(out, "digraph {} {{", graph_name)?;
        let mut queue = Queue::new();
        let mut hidden_node_cnt = 0;
        let hidden_node_prefix = "HD";
        if let Some(root) = self.root {
            queue.enqueue(root);
            while !queue.is_empty() {
                let cur = queue.dequeue();
                let n = self.node(cur);
                if n.left_child.is_none() && n.right_child.is_none() {
                    continue;
                }
                if let Some(l) = n.left_child {
                    writeln!(out, "\"{}\" {} {{\"{}\"}} [label=\"L\"]", self.label(cur), edge_connector_str, self.label(l))?;
                    queue.enqueue(l);
                } else {
                    writeln!(
                        out,
                        "\"{}\" {} {{\"{}{}\"}} [label=\"L\"] [style=invis]",
                        self.label(cur),
                        edge_connector_str,
                        hidden_node_prefix,
                        hidden_node_cnt
                    )?;
                    writeln!(out, "\"{}{}\" [style=invis]", hidden_node_prefix, hidden_node_cnt)?;
                    hidden_node_cnt += 1;
                }
                if let Some(r) = n.right_child {
                    writeln!(out, "\"{}\" {} {{\"{}\"}} [label=\"R\"]", self.label(cur), edge_connector_str, self.label(r))?;
                    queue.enqueue(r);
                } else {
                    writeln!(
                        out,
                        "\"{}\" {} {{\"{}{}\"}} [label=\"R\"] [style=invis]",
                        self.label(cur),
                        edge_connector_str,
                        hidden_node_prefix,
                        hidden_node_cnt
                    )?;
                    writeln!(out, "\"{}{}\" [style=invis]", hidden_node_prefix, hidden_node_cnt)?;
                    hidden_node_cnt += 1;
                }
            }
        }
        /*
        "0" [color=red]
         */
        if display_visited {
            self.display_visited(out, self.root)?;
        }
        writeln!(out, "}}")?;
        out.flush()
    }

    /////////////////////////////////// Binary Search Tree ///////////////////////////////////////////

    pub fn height(&self, root: Option<NodeId>) -> i32 {
        match root {
            Some(id) => self.node(id).height,
            None => 0,
        }
    }

    fn update_height(&mut self, id: NodeId) {
        let max = get_max(self.height(self.node(id).left_child), self.height(self.node(id).right_child));
        self.n(id).height = max + 1;
    }

    pub fn balance_factor(&self, root: Option<NodeId>) -> i32 {
        match root {
            Some(id) => self.height(self.node(id).left_child) - self.height(self.node(id).right_child),
            None => 0,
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
        let a = self.node(c).left_child.unwrap();
        let b = self.node(a).right_child;

        self.n(a).right_child = Some(c);
        self.n(c).left_child = b;
        // NodeC's height should be updated before NodeA's height
        self.update_height(c);
        self.update_height(a);
        // Let *pNodePtr point to NodeA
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
        let c = self.node(a).right_child.unwrap();
        let b = self.node(c).left_child;

        self.n(c).left_child = Some(a);
        self.n(a).right_child = b;
        // NodeA's height should be updated before NodeC's height
        self.update_height(a);
        self.update_height(c);
        // Let *pNodePtr point to NodeC
        self.set(link, Some(c));
    }

    /*
        Rotate the subtree pointed to by `link` when necessary.

        cnt, graph_name and file_name are used in generating images for visualizing the algorithms.

        We define:

        The balance factor of a tree node:

            BalanceFactor(pNode) = Height(pNode->left) - Height(pNode->right)

        The height of a empty tree (pNode == NULL) is 0.
        BTW, some people define the height of the node (pointed to by pNode) to be -1 when pNode is NULL.

        A tree node is left-heavy when its balance factor is larger than 0  (bf > 0).
        A tree node is right-heavy when its balance factor is smaller than 0 (bf < 0).
     */
    fn self_balance(&mut self, link: Link, cnt: &mut i64, graph_name: &str, file_name: &str) {
        let p = self.get(link).unwrap();

        // calculate its balance factor
        let b_factor = self.balance_factor(Some(p));
        let left_bf = self.balance_factor(self.node(p).left_child);
        let right_bf = self.balance_factor(self.node(p).right_child);

        if b_factor > 1 && left_bf >= 0 {
            /*
                Left-Left Case:  the unbalanced node is left-heavy, and its left child is left-heavy or in-balance

                                 Suppose NodeC has a right child, NodeD.
                                 When NodeD is deleted from the AVL Tree, NodeC becomes unbalanced.
                                 But NodeC's left child (NodeA) can be in-balance when NodeB exists.

                            *pNodePtr
                                .
                                .
                                .
                                V
                              NodeC  (unbalanced node)
                               /
                            NodeA
                            /   \
                        Node0   NodeB (or NULL)
             */
            println!("Left-Left Case: Right Rotate");
            self.right_rotate(link);
        } else if b_factor < -1 && right_bf <= 0 {
            /*
                Right-Right Case: the unbalanced node is right-heavy, and its right child is right-heavy or in-balance

                        *pNodePtr
                            .
                            .
                            .
                            V
                          NodeA  (unbalanced node)
                             \
                            NodeC
                            /   \
                        NodeB   Node0
                      (or NULL)
             */
            println!("Right-Right Case: Left Rotate");
            self.left_rotate(link);
        } else if b_factor > 1 && left_bf < 0 {
            /*
                Left-Right Case:  the unbalanced node is left-heavy, and its left child is right-heavy

                            *pNodePtr
                                .
                                .
                                .
                                V
                              NodeC   (unbalanced)
                               /
                            NodeA
                               \
                              NodeB

             */
            println!("Left-Right Case: Left Rotate + Right Rotate");
            self.left_rotate(Link::Left(p));
            *cnt += 1;
            self.gen_one_image(graph_name, file_name, *cnt);
            self.right_rotate(link);
        } else if b_factor < -1 && right_bf > 0 {
            /*
                Right-Left Case:  the unbalanced node is right-heavy, and its right child is left-heavy

                            *pNodePtr
                                .
                                .
                                .
                                V
                              NodeA  (unbalanced)
                                 \
                                NodeC
                                /
                            NodeB
             */
            println!("Right-Left Case: Right Rotate + Left Rotate");
            self.right_rotate(Link::Right(p));
            *cnt += 1;
            self.gen_one_image(graph_name, file_name, *cnt);
            self.left_rotate(link);
        }
    }

    pub fn insert(&mut self, link: Link, num_val: i64, node_name: Option<&str>, cnt: &mut i64) {
        let graph_name = "BiTreeBiTreeInsert";
        let file_name = "images/BiTreeBiTreeInsert";
        match self.get(link) {
            None => {
                let tmp = self.create_node(num_val, node_name, None, None);
                self.set(link, Some(tmp));
                println!("inserting {}", num_val);
            }
            Some(p) => {
                // on stack
                self.n(p).visited = true;
                let v = self.node(p).value.num_val;
                if num_val < v {
                    self.insert(Link::Left(p), num_val, node_name, cnt);
                } else if num_val > v {
                    self.insert(Link::Right(p), num_val, node_name, cnt);
                } else {
                    // If num_val is already in the binary search tree, do nothing.
                    // off stack
                    self.n(p).visited = false;
                    return;
                }

                // recalculate and store its height
                self.update_height(p);

                *cnt += 1;
                self.gen_one_image(graph_name, file_name, *cnt);

                self.self_balance(link, cnt, graph_name, file_name);
                // off stack
                self.n(p).visited = false;
            }
        }
    }

    /*
    pub fn search(&self, root: Option<NodeId>, num_val: i64) -> Option<NodeId> {
        if ______Q1______ {
            return ______Q2______;
        }
        let r = root.unwrap();
        if num_val == self.node(r).value.num_val {
            ______Q3______
        } else if num_val < self.node(r).value.num_val {
            ______Q4______
        } else { // num_val > self.node(r).value.num_val
            ______Q5______
        }
    }
    */

    pub fn min_value_node(&self, root: Option<NodeId>) -> Option<NodeId> {
        let mut cur = root?;
        // Get the left-most node
        while let Some(l) = self.node(cur).left_child {
            cur = l;
        }
        Some(cur)
    }

    // In this recursive function, `link` might point to a sub-tree in the BST.
    pub fn delete(&mut self, link: Link, num_val: i64, cnt: &mut i64) {
        let graph_name = "BiTreeDelete";
        let file_name = "images/BiTreeDelete";
        let Some(p) = self.get(link) else {
            return;
        };
        // It is on stack
        self.n(p).visited = true;
        let v = self.node(p).value.num_val;
        if num_val < v {
            self.delete(Link::Left(p), num_val, cnt);
        } else if num_val > v {
            self.delete(Link::Right(p), num_val, cnt);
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
            let (l, r) = (self.node(p).left_child, self.node(p).right_child);
            if l.is_none() || r.is_none() {
                // case 00, case 01 and case 10
                let tmp = if l.is_none() { r } else { l };
                println!("deleting {}", v);
                self.free_node(p);
                self.set(link, tmp);
            } else {
                // case 11:  with two children
                // Get the node's in-order successor, which is left-most node in its right sub-tree.
                let succ = self.min_value_node(r).unwrap();

                // (Swapping is done for clearer debugging output)
                // Swap the values of the node and its in-order successor
                let val = self.node(p).value.clone();
                self.n(p).value = self.node(succ).value.clone();
                self.n(succ).value = val;

                // Display the inconsistent state
                *cnt += 1;
                self.gen_one_image(graph_name, file_name, *cnt);

                // Now, num_val is in right sub-tree. Let us recursively delete it.
                // Temporarily, the whole binary search tree is at an inconsistent state.
                // It will become consistent when the deletion is really done.
                let sv = self.node(succ).value.num_val;
                self.delete(Link::Right(p), sv, cnt);
            }
        }
        //
        let Some(p) = self.get(link) else {
            // If it is NULL, just return.
            return;
        };

        // recalculate and store its height
        self.update_height(p);
        *cnt += 1;
        self.gen_one_image(graph_name, file_name, *cnt);

        self.self_balance(link, cnt, graph_name, file_name);
        // It is not on stack
        self.n(p).visited = false;
    }
}
