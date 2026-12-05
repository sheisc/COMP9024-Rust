//! An (un)directed graph represented by an adjacency matrix.

#![allow(dead_code)]

use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

pub type AdjMatrixElementTy = i64;

pub const CONNECTED: AdjMatrixElementTy = 1;

/// Max length of an identifier (e.g., a graph node's name)
const MAX_ID_LEN: usize = 127;

/// Storing information of a graph node
#[derive(Clone, Default)]
struct GraphNode {
    name: String,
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
    adj_matrix: Vec<AdjMatrixElementTy>,
    /*
       Memory Layout
                        ---------------------------
                        nodes[n-1]


                        nodes[1]
       nodes ----->     nodes[0]
                       ----------------------------
                        GraphNode[n] on Heap
     */
    nodes: Vec<GraphNode>,
    // number of nodes
    n: i64,
    // whether it is a directed graph
    is_directed: bool,
}

impl Graph {
    /// Create a graph which can contain n nodes
    pub fn new(n: i64, is_directed: bool) -> Self {
        assert!(n > 0);
        Graph {
            adj_matrix: vec![0; (n * n) as usize],
            nodes: vec![GraphNode::default(); n as usize],
            n,
            is_directed,
        }
    }

    // 0 <= u < n,  0 <= v < n
    // Element(u, v) is (n * u + v) elements away from Element(0, 0)
    fn m(&self, u: i64, v: i64) -> AdjMatrixElementTy {
        self.adj_matrix[(self.n * u + v) as usize]
    }

    fn set(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        let i = (self.n * u + v) as usize;
        self.adj_matrix[i] = val;
    }

    fn is_legal_node_num(&self, u: i64) -> bool {
        u >= 0 && u < self.n
    }

    /// Add an undirected edge between u and v
    pub fn add_undirected_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.set(u, v, val);
            self.set(v, u, val);
        }
    }

    /// Add a directed edge from u to v
    pub fn add_directed_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.set(u, v, val);
        }
    }

    /// Add a directed edge from u to v, or an undirected edge between u and v
    pub fn add_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_directed {
            self.add_directed_edge(u, v, val);
        } else {
            self.add_undirected_edge(u, v, val);
        }
    }

    pub fn add_node(&mut self, u: i64, name: &str) {
        if self.is_legal_node_num(u) {
            // like snprintf(name, MAX_ID_LEN, ...): at most MAX_ID_LEN - 1 chars
            self.nodes[u as usize].name = name.chars().take(MAX_ID_LEN - 1).collect();
        }
    }

    /// for debugging
    pub fn print(&self) {
        println!("**********  The Adjacency Matrix ************* ");
        for u in 0..self.n {
            for v in 0..self.n {
                print!("{} ", self.m(u, v));
            }
            println!();
        }
        println!("\n****** Graph Nodes ********");
        for u in 0..self.n {
            println!("Graph Node {}: {}", u, self.nodes[u as usize].name);
        }
        println!();
    }

    // Based on graph2dot()
    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64, visited: Option<&[bool]>) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.graph2dot(&dot_file_name, graph_name, self.is_directed, false, visited, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);

        println!("{}", command);

        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(command).status();
    }

    /*
        Dot Files

    1.  Directed graph with labels

        digraph OutDirectedGraph {
        "3" -> {"0"} [label="4"]
        "3" -> {"4"} [label="2"]
        "0" -> {"2"} [label="3"]
        "0" -> {"4"} [label="4"]
        "4" -> {"2"} [label="4"]
        "4" -> {"6"} [label="5"]
        "2" -> {"5"} [label="5"]
        "1" -> {"2"} [label="2"]
        "1" -> {"5"} [label="2"]
        "6" -> {"5"} [label="5"]
        "6" -> {"7"} [label="3"]
        }

    2. Undirected graph without labels

        graph OutUndirectedGraph {
        "3" -- {"0"}
        "0" -- {"2"}
        "0" -- {"4"}
        "4" -- {"2"}
        "2" -- {"5"}
        "2" -- {"1"}
        "2" -- {"6"}
        "1" -- {"5"}
        "6" -- {"7"}
        }

    3.  Once we get a dot file, we can convert it into a png file.

    $ dot -T png images/RecursiveDFS_0000.dot -o images/RecursiveDFS_0000.png
     */
    pub fn graph2dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
    ) {
        let Ok(file) = File::create(file_path) else {
            return;
        };
        let mut f = BufWriter::new(file);
        let _ = self.write_dot(&mut f, graph_name, is_directed_graph, display_label, visited, display_visited);
    }

    fn write_dot<W: Write>(
        &self,
        f: &mut W,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
    ) -> std::io::Result<()> {
        let edge_connector_str = if is_directed_graph {
            writeln!(f, "digraph {} {{", graph_name)?;
            "->"
        } else {
            writeln!(f, "graph {} {{", graph_name)?;
            "--"
        };

        for u in 0..self.n {
            // for an undirected graph, each edge is output only once (v >= u)
            let v_start = if is_directed_graph { 0 } else { u };
            for v in v_start..self.n {
                let val = self.m(u, v);
                if val != 0 {
                    write!(f, "\"{}\" {} {{\"{}\"}}", self.nodes[u as usize].name, edge_connector_str, self.nodes[v as usize].name)?;
                    if display_label {
                        write!(f, " [label=\"{}\"]", val)?;
                    }
                    writeln!(f)?;
                }
            }
        }
        /*
        "0" [color=red]
         */
        for i in 0..self.n as usize {
            if display_visited && visited.is_some_and(|vis| vis[i]) {
                writeln!(f, "\"{}\" [color=red]", self.nodes[i].name)?;
            } else {
                writeln!(f, "\"{}\"", self.nodes[i].name)?;
            }
        }
        writeln!(f, "}}")?;
        f.flush()
    }
}
