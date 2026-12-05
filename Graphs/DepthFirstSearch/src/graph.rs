//! A graph stored as an adjacency matrix (shared by the algorithm modules).

#![allow(dead_code)]

use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

pub type AdjMatrixElementTy = i64;

pub const CONNECTED: AdjMatrixElementTy = 1;

/// Max length of an identifier (e.g., a graph node's name)
const MAX_ID_LEN: usize = 127;

/// Whether gen_one_image() echoes the `dot` command it runs
const PRINT_DOT_COMMAND: bool = false;

/// Storing information of a graph node
#[derive(Clone, Default)]
pub struct GraphNode {
    pub name: String,
    /// whether the node is currently on the (call) stack; drawn as a box
    pub onstack: bool,
}

pub struct Graph {
    /*
       Memory Layout:
                          -----------------------------------------------------------
        adj_matrix ---->  Element(0, 0),   Element(0, 1),    ...,       Element(0, n-1),     // each row has n elements
                          Element(1, 0),   Element(1, 1),    ...,       Element(1, n-1),

                          .....                            Element(u, v)     ...             // (n * u + v) elements away from Element(0, 0)

                          Element(n-1, 0), Element(n-1, 1),  ...,       Element(n-1, n-1)
                          -----------------------------------------------------------
                                      Adjacency Matrix on Heap
     */
    pub adj_matrix: Vec<AdjMatrixElementTy>,
    /*
       Memory Layout
                        ---------------------------
                        nodes[n-1]


                        nodes[1]
       nodes ----->     nodes[0]
                       ----------------------------
                        GraphNode[n] on Heap
     */
    pub nodes: Vec<GraphNode>,
    /// number of nodes
    pub n: usize,
    /// whether it is a directed graph
    pub is_directed: bool,
}

/// Execute a command in a child process via the shell (fork() + exec() on Linux), like C's system().
pub fn system(cmd: &str) {
    let _ = Command::new("sh").arg("-c").arg(cmd).status();
}

impl Graph {
    /// Create a graph which can contain n nodes
    pub fn new(n: usize, is_directed: bool) -> Self {
        assert!(n > 0);
        Graph {
            adj_matrix: vec![0; n * n],
            nodes: vec![GraphNode::default(); n],
            n,
            is_directed,
        }
    }

    // 0 <= u < n,  0 <= v < n
    // Element(u, v) is (n * u + v) elements away from Element(0, 0)
    pub fn matrix_element(&self, u: usize, v: usize) -> AdjMatrixElementTy {
        self.adj_matrix[self.n * u + v]
    }

    fn set_matrix_element(&mut self, u: usize, v: usize, val: AdjMatrixElementTy) {
        let n = self.n;
        self.adj_matrix[n * u + v] = val;
    }

    pub fn is_legal_node_num(&self, u: usize) -> bool {
        u < self.n
    }

    /// Add an undirected edge between u and v
    pub fn add_undirected_edge(&mut self, u: usize, v: usize, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.set_matrix_element(u, v, val);
            self.set_matrix_element(v, u, val);
        }
    }

    /// Add a directed edge from u to v
    pub fn add_directed_edge(&mut self, u: usize, v: usize, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.set_matrix_element(u, v, val);
        }
    }

    /// Add a directed edge from u to v, or an undirected edge between u and v
    pub fn add_edge(&mut self, u: usize, v: usize, val: AdjMatrixElementTy) {
        if self.is_directed {
            self.add_directed_edge(u, v, val);
        } else {
            self.add_undirected_edge(u, v, val);
        }
    }

    pub fn add_node(&mut self, u: usize, name: &str) {
        if self.is_legal_node_num(u) {
            self.nodes[u].name = name.chars().take(MAX_ID_LEN - 1).collect();
        }
    }

    /// for debugging
    pub fn print(&self) {
        println!("**********  The Adjacency Matrix ************* ");
        for u in 0..self.n {
            for v in 0..self.n {
                print!("{} ", self.matrix_element(u, v));
            }
            println!();
        }
        println!("\n****** Graph Nodes ********");
        for u in 0..self.n {
            println!("Graph Node {}: {}", u, self.nodes[u].name);
        }
        println!();
    }

    /// Based on graph_to_dot(): generate "<file_name>_<seq_no>.dot" and convert it to a png with `dot`.
    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: usize, visited: Option<&[bool]>) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.graph_to_dot(&dot_file_name, graph_name, self.is_directed, false, visited, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        if PRINT_DOT_COMMAND {
            println!("{}", command);
        }
        // Execute the command in a child process (fork() + exec() on Linux)
        system(&command);
    }

    /*
        Dot Files

    1.  Directed graph with labels

        digraph ShortestGraph {
        "3" -> {"0"} [label="4"]
        "3" -> {"4"} [label="2"]
        "0" -> {"2"} [label="3"]
        ...
        }

    2. Undirected graph without labels

        graph DfsGraph {
        "3" -- {"0"}
        "0" -- {"2"}
        ...
        }

    3.  Once we get a dot file, we can convert it into a png file.

        $ dot -T png images/RecursiveDFS_0000.dot -o images/RecursiveDFS_0000.png
     */
    pub fn graph_to_dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
    ) {
        // FIXME: check sanity of the parameters.
        let Ok(f) = File::create(file_path) else { return };
        let mut out = BufWriter::new(f);
        let _ = (|| -> std::io::Result<()> {
            let edge_connector = if is_directed_graph {
                writeln!(out, "digraph {} {{", graph_name)?;
                "->"
            } else {
                writeln!(out, "graph {} {{", graph_name)?;
                "--"
            };
            for u in 0..self.n {
                // an undirected edge is only emitted once (upper triangle)
                let v_start = if is_directed_graph { 0 } else { u };
                for v in v_start..self.n {
                    let val = self.matrix_element(u, v);
                    if val != 0 {
                        write!(out, "\"{}\" {} {{\"{}\"}}", self.nodes[u].name, edge_connector, self.nodes[v].name)?;
                        if display_label {
                            write!(out, " [label=\"{}\"]", val)?;
                        }
                        writeln!(out)?;
                    }
                }
            }
            // "0" [color=red]
            for (i, node) in self.nodes.iter().enumerate() {
                let is_visited = display_visited && visited.is_some_and(|vis| vis[i]);
                match (is_visited, node.onstack) {
                    (true, true) => writeln!(out, "\"{}\" [color=red] [shape=box]", node.name)?,
                    (true, false) => writeln!(out, "\"{}\" [color=red]", node.name)?,
                    (false, true) => writeln!(out, "\"{}\"  [shape=box]", node.name)?,
                    (false, false) => writeln!(out, "\"{}\"", node.name)?,
                }
            }
            writeln!(out, "}}")?;
            out.flush()
        })();
    }
}
