//! A graph stored as an adjacency matrix, plus the Bellman-Ford algorithm.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

/// Must align with the type of `AdjMatrixElementTy`
pub const INFINITY_VALUE: AdjMatrixElementTy = i64::MAX;

/// Also see INFINITY_VALUE
pub type AdjMatrixElementTy = i64;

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
    nodes: Vec<GraphNode>,
    /// number of nodes
    n: usize,
    /// whether it is a directed graph
    is_directed: bool,
    /// Added for Dijkstra / Bellman-Ford
    distances: Vec<AdjMatrixElementTy>,
    img_count: usize,
}

/// Execute a command in a child process via the shell (like C's system()).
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
            distances: vec![0; n],
            img_count: 0,
        }
    }

    // 0 <= u < n,  0 <= v < n
    // Element(u, v) is (n * u + v) elements away from Element(0, 0)
    fn m(&self, u: usize, v: usize) -> AdjMatrixElementTy {
        self.adj_matrix[self.n * u + v]
    }

    fn set_m(&mut self, u: usize, v: usize, val: AdjMatrixElementTy) {
        let n = self.n;
        self.adj_matrix[n * u + v] = val;
    }

    fn is_legal_node_num(&self, u: usize) -> bool {
        u < self.n
    }

    /// Add an undirected edge between u and v
    pub fn add_undirected_edge(&mut self, u: usize, v: usize, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.set_m(u, v, val);
            self.set_m(v, u, val);
        }
    }

    /// Add a directed edge from u to v
    pub fn add_directed_edge(&mut self, u: usize, v: usize, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.set_m(u, v, val);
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
                print!("{} ", self.m(u, v));
            }
            println!();
        }
        println!("\n****** Graph Nodes ********");
        for u in 0..self.n {
            println!("Graph Node {}: {}", u, self.nodes[u].name);
        }
        println!();
    }

    /// Based on graph_to_dot()
    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: usize, visited: Option<&[bool]>) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);
        self.graph_to_dot(&dot_file_name, graph_name, self.is_directed, true, visited, true);
        // Execute the command in a child process (fork() + exec() on Linux)
        system(&format!("dot -T png {} -o {}", dot_file_name, png_file_name));
    }

    fn distance_str(&self, u: usize) -> String {
        if self.distances[u] == INFINITY_VALUE {
            "INF".to_string()
        } else {
            self.distances[u].to_string()
        }
    }

    /// Dot Files
    pub fn graph_to_dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
    ) {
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
                let v_start = if is_directed_graph { 0 } else { u };
                for v in v_start..self.n {
                    let val = self.m(u, v);
                    if val != 0 {
                        write!(
                            out,
                            "\"Node {}:{}\" {} {{\"Node {}:{}\"}}",
                            self.nodes[u].name,
                            self.distance_str(u),
                            edge_connector,
                            self.nodes[v].name,
                            self.distance_str(v)
                        )?;
                        if display_label {
                            write!(out, " [label=\"{}\"]", val)?;
                        }
                        writeln!(out)?;
                    }
                }
            }
            // "0" [color=red]
            for i in 0..self.n {
                let visited_i = display_visited && visited.is_some_and(|vis| vis[i]);
                if visited_i {
                    writeln!(out, "\"Node {}:{}\" [color=red]", self.nodes[i].name, self.distance_str(i))?;
                } else {
                    writeln!(out, "\"Node {}:{}\"", self.nodes[i].name, self.distance_str(i))?;
                }
            }
            writeln!(out, "}}")?;
            out.flush()
        })();
    }

    fn display_path(&self, preds: &[Option<usize>], v: usize) {
        // Follow the predecessors back to the start node, then print in forward order
        let mut path = Vec::new();
        let mut cur = Some(v);
        while let Some(x) = cur {
            path.push(x);
            cur = preds[x];
        }
        path.reverse();
        let names: Vec<&str> = path.iter().map(|&i| self.nodes[i].name.as_str()).collect();
        println!("\t{}\n", names.join(" --> "));
    }

    fn snapshot(&mut self) {
        self.gen_one_image("BellmanFord", "images/BellmanFord", self.img_count, None);
        self.img_count += 1;
    }

    /// Returns true if negative cycles are found, otherwise false.
    pub fn bellman_ford(&mut self, start_node_id: usize) -> bool {
        let n = self.n;
        let mut preds: Vec<Option<usize>> = vec![None; n];
        self.distances.iter_mut().for_each(|d| *d = INFINITY_VALUE);
        self.distances[start_node_id] = 0;

        self.snapshot();

        // checking all edges (n - 1) times
        for _ in 0..n - 1 {
            for u in 0..n {
                for v in 0..n {
                    let w = self.m(u, v);
                    if w != 0 && self.distances[u] != INFINITY_VALUE && self.distances[u] + w < self.distances[v] {
                        self.distances[v] = self.distances[u] + w;
                        preds[v] = Some(u);
                    }
                }
            }
            self.snapshot();
        }

        // checking all edges one more time to detect negative cycles
        for u in 0..n {
            for v in 0..n {
                let w = self.m(u, v);
                if w != 0 && self.distances[u] != INFINITY_VALUE && self.distances[u] + w < self.distances[v] {
                    // for visualizing the algorithm
                    self.distances[v] = self.distances[u] + w;
                    self.snapshot();
                    return true; // negative cycles found
                }
            }
        }

        // Output the shortest distances
        for v in 0..n {
            if self.distances[v] == INFINITY_VALUE {
                println!(
                    "The shortest path from node {} to node {}: INF ",
                    self.nodes[start_node_id].name, self.nodes[v].name
                );
            } else {
                println!(
                    "The shortest path from node {} to node {}: {}",
                    self.nodes[start_node_id].name, self.nodes[v].name, self.distances[v]
                );
                self.display_path(&preds, v);
            }
        }
        false
    }
}
