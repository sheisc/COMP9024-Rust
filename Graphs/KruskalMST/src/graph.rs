//! Graph represented by an adjacency matrix, plus Kruskal's minimum spanning tree algorithm.

#![allow(dead_code)]

use crate::disjoint_sets::DisjointSets;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

/// INFINITY_VALUE must align with the type of AdjMatrixElementTy
pub const INFINITY_VALUE: AdjMatrixElementTy = i64::MAX;

/// Also see INFINITY_VALUE
pub type AdjMatrixElementTy = i64;

pub const CONNECTED: AdjMatrixElementTy = 1;

/// Max length of an identifier (e.g., a graph node's name)
const MAX_ID_LEN: usize = 127;

/// Structure to represent an edge
#[derive(Clone, Copy, Default)]
pub struct GraphEdge {
    u: i64,
    v: i64,
    weight: AdjMatrixElementTy,
}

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
    nodes: Vec<GraphNode>,
    // number of nodes
    n: i64,
    // whether it is a directed graph
    is_directed: bool,
    img_count: i64,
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
            img_count: 0,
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

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64, visited: Option<&[bool]>, mst_edges: &[GraphEdge]) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.graph2dot(&dot_file_name, graph_name, self.is_directed, true, visited, mst_edges, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(command).status();
    }

    /// Dot Files
    #[allow(clippy::too_many_arguments)]
    pub fn graph2dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        mst_edges: &[GraphEdge],
        display_visited: bool,
    ) {
        let Ok(file) = File::create(file_path) else {
            return;
        };
        let mut f = BufWriter::new(file);
        let _ = self.write_dot(&mut f, graph_name, is_directed_graph, display_label, visited, mst_edges, display_visited);
    }

    #[allow(clippy::too_many_arguments)]
    fn write_dot<W: Write>(
        &self,
        f: &mut W,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        mst_edges: &[GraphEdge],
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
            let v_start = if is_directed_graph { 0 } else { u };
            for v in v_start..self.n {
                let val = self.m(u, v);
                if val != 0 {
                    write!(f, "\"Node {}\" {} {{\"Node {}\"}}", self.nodes[u as usize].name, edge_connector_str, self.nodes[v as usize].name)?;
                    if display_label {
                        write!(f, " [label=\"{}\"]", val)?;
                    }
                    if is_edge_in_mst(u, v, mst_edges) {
                        write!(f, "[color=red]")?;
                    }
                    writeln!(f)?;
                }
            }
        }

        for i in 0..self.n as usize {
            if display_visited && visited.is_some_and(|vis| vis[i]) {
                writeln!(f, "\"Node {}\" [color=red]", self.nodes[i].name)?;
            } else {
                writeln!(f, "\"Node {}\"", self.nodes[i].name)?;
            }
        }
        writeln!(f, "}}")?;
        f.flush()
    }

    /// Kruskal's algorithm:
    ///   (1) sort all edges by weight in ascending order;
    ///   (2) for each edge (u, v) in that order, add it to the MST if u and v are in
    ///       different disjoint sets (i.e., it does not create a cycle), and merge the two sets.
    pub fn kruskal_mst(&mut self) {
        assert!(!self.is_directed);

        // collect all the edges (u <= v, as the graph is undirected)
        let mut all_edges: Vec<GraphEdge> = Vec::new();
        for u in 0..self.n {
            for v in u..self.n {
                if self.m(u, v) != 0 {
                    all_edges.push(GraphEdge { u, v, weight: self.m(u, v) });
                }
            }
        }
        if all_edges.is_empty() {
            return;
        }

        let mut mst_edges = vec![GraphEdge::default(); self.n as usize];
        let mut djs = DisjointSets::new(self.n);
        let mut edges_added = 0usize;

        // stable sort (glibc's qsort() is a merge sort for small arrays)
        all_edges.sort_by_key(|e| e.weight);

        self.gen_one_image("KruskalMST", "images/KruskalMST", self.img_count, None, &mst_edges[..edges_added]);
        self.img_count += 1;

        for (i, e) in all_edges.iter().enumerate() {
            let u_rep = djs.find(e.u);
            let v_rep = djs.find(e.v);

            println!("============================================== Step {} ==============================================\n", i + 1);
            println!("\tAdd: {} -- {}\n", self.nodes[e.u as usize].name, self.nodes[e.v as usize].name);

            // tentatively add the edge (it is highlighted in the image even if it creates a cycle)
            mst_edges[edges_added] = *e;

            self.gen_one_image("KruskalMST", "images/KruskalMST", self.img_count, None, &mst_edges[..edges_added + 1]);
            self.img_count += 1;
            if u_rep != v_rep {
                djs.union(u_rep, v_rep);
                edges_added += 1;
            } else {
                println!("Cycle detected.");
            }
        }
    }
}

fn is_edge_in_mst(u: i64, v: i64, mst_edges: &[GraphEdge]) -> bool {
    // undirected edge:  u --> v,  v --> u
    mst_edges.iter().any(|e| (u == e.u && v == e.v) || (v == e.u && u == e.v))
}
