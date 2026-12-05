//! Graph represented by an adjacency matrix, plus Prim's minimum spanning tree algorithm.

#![allow(dead_code)]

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
    /*
        Added for Dijkstra (also used by Prim):
        distances[u] is the weight of the lightest edge connecting u to the tree built so far
     */
    distances: Vec<AdjMatrixElementTy>,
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
            distances: vec![0; n as usize],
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
    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64, visited: &[bool], parents: &[i64]) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.graph2dot(&dot_file_name, graph_name, self.is_directed, true, visited, parents, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(command).status();
    }

    fn distance_str(&self, u: i64) -> String {
        let d = self.distances[u as usize];
        if d == INFINITY_VALUE {
            "INF".to_string()
        } else {
            d.to_string()
        }
    }

    /// Dot Files
    #[allow(clippy::too_many_arguments)]
    pub fn graph2dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: &[bool],
        parents: &[i64],
        display_visited: bool,
    ) {
        let Ok(file) = File::create(file_path) else {
            return;
        };
        let mut f = BufWriter::new(file);
        let _ = self.write_dot(&mut f, graph_name, is_directed_graph, display_label, visited, parents, display_visited);
    }

    #[allow(clippy::too_many_arguments)]
    fn write_dot<W: Write>(
        &self,
        f: &mut W,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: &[bool],
        parents: &[i64],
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
                    write!(
                        f,
                        "\"Node {}:{}\" {} {{\"Node {}:{}\"}}",
                        self.nodes[u as usize].name,
                        self.distance_str(u),
                        edge_connector_str,
                        self.nodes[v as usize].name,
                        self.distance_str(v)
                    )?;
                    if display_label {
                        write!(f, " [label=\"{}\"]", val)?;
                    }
                    // an edge of the tree built so far
                    if (parents[v as usize] == u || parents[u as usize] == v) && visited[v as usize] && visited[u as usize] {
                        write!(f, "[color=red]")?;
                    }
                    writeln!(f)?;
                }
            }
        }

        for i in 0..self.n {
            let name = &self.nodes[i as usize].name;
            if display_visited && visited[i as usize] {
                writeln!(f, "\"Node {}:{}\" [color=red]", name, self.distance_str(i))?;
            } else {
                writeln!(f, "\"Node {}:{}\"", name, self.distance_str(i))?;
            }
        }
        writeln!(f, "}}")?;
        f.flush()
    }

    /// Prim's algorithm.
    ///
    ///   (1) The distances of paths are accumulated in Dijkstra's algorithm
    ///   (2) Only the distances of single edges are tracked in Prim's algorithm
    ///
    /// Returns Err(()) when the undirected graph is unconnected.
    pub fn prim_mst(&mut self, start_node_id: i64) -> Result<(), ()> {
        assert!(self.is_legal_node_num(start_node_id));
        let n = self.n as usize;

        let mut visited = vec![false; n];
        let mut parents = vec![-1i64; n];
        let mut img_cnt: i64 = 0;

        self.distances.iter_mut().for_each(|d| *d = INFINITY_VALUE);

        self.gen_one_image("PrimMST", "images/PrimMST", img_cnt, &visited, &parents);

        self.distances[start_node_id as usize] = 0;
        for i in 0..self.n {
            println!("============================================== Step {} ==============================================\n", i + 1);
            let Some(u) = get_node_id_with_min_distance(&self.distances, &visited) else {
                // The undirected graph is unconnected
                return Err(());
            };

            visited[u] = true;
            println!("Node {} is selected\n", u);
            if parents[u] != -1 {
                println!("\tAdd: {} -- {}\n", self.nodes[parents[u] as usize].name, self.nodes[u].name);
            }

            img_cnt += 1;
            self.gen_one_image("PrimMST", "images/PrimMST", img_cnt, &visited, &parents);

            // update the distances of the unvisited neighbours of u
            let mut changed = false;
            for v in 0..n {
                let w = self.m(u as i64, v as i64);
                if !visited[v] && w != 0 && self.distances[u] != INFINITY_VALUE && w < self.distances[v] {
                    self.distances[v] = w;
                    parents[v] = u as i64;
                    changed = true;
                }
            }
            if changed {
                img_cnt += 1;
                self.gen_one_image("PrimMST", "images/PrimMST", img_cnt, &visited, &parents);
            }
        }
        Ok(())
    }
}

/// When this function returns None,
/// it means the undirected graph is unconnected.
fn get_node_id_with_min_distance(distances: &[AdjMatrixElementTy], visited: &[bool]) -> Option<usize> {
    let mut min = INFINITY_VALUE;
    let mut min_index = None;
    for u in 0..distances.len() {
        if !visited[u] && distances[u] < min {
            min = distances[u];
            min_index = Some(u);
        }
    }
    min_index
}
