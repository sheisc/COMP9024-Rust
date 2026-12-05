//! A graph stored as an adjacency matrix, plus the Dijkstra algorithm.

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
    /// Added for Dijkstra: distances[i] is the (current) shortest distance from the start node to node i
    distances: Vec<AdjMatrixElementTy>,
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

    /// Select the unvisited node with the minimum distance (ties: the largest node id).
    fn get_node_id_with_min_distance(&self, visited: &[bool]) -> usize {
        let mut min = INFINITY_VALUE;
        let mut min_index = None;
        for u in 0..self.n {
            if !visited[u] && self.distances[u] <= min {
                min = self.distances[u];
                min_index = Some(u);
            }
        }
        min_index.expect("no unvisited node left")
    }

    fn print_table_line(&self) {
        println!("\t-----------{}", "---------".repeat(self.n));
    }

    fn print_distances_and_visited(&self, visited: &[bool], pre_node_ids: Option<&[i64]>) {
        self.print_table_line();

        print!("\tnode id:   ");
        for i in 0..self.n {
            print!("{:9}", i);
        }
        println!();

        self.print_table_line();

        print!("\tdistances: ");
        for &d in &self.distances {
            if d == INFINITY_VALUE {
                print!("{:>9}", "INF");
            } else {
                print!("{:9}", d);
            }
        }
        println!();

        print!("\tvisited:   ");
        for &v in visited {
            print!("{:9}", v as i32);
        }
        println!();

        if let Some(pre) = pre_node_ids {
            print!("\tpreNodeIds:");
            for p in pre {
                print!("{:9}", p);
            }
        }
        println!();

        self.print_table_line();
        println!();
    }

    fn gen_dijkstra_image(&self, cnt: usize, visited: &[bool]) {
        if self.is_directed {
            self.gen_one_image("DijkstraDirected", "images/DijkstraDirected", cnt, Some(visited));
        } else {
            self.gen_one_image("DijkstraUndirected", "images/DijkstraUndirected", cnt, Some(visited));
        }
    }

    /// Dijkstra's algorithm: repeatedly select the unvisited node u with the minimum
    /// distance, mark it visited (its distance is now final), and relax all edges u -> v.
    pub fn dijkstra(&mut self, start_node_id: usize) {
        assert!(self.is_legal_node_num(start_node_id));
        let n = self.n;
        let mut visited = vec![false; n];
        let mut img_cnt = 0;

        self.distances.iter_mut().for_each(|d| *d = INFINITY_VALUE);

        self.gen_dijkstra_image(img_cnt, &visited);

        self.distances[start_node_id] = 0;
        // Find the shortest distances
        for i in 0..n {
            println!("============================================== Step {} ==============================================\n", i + 1);
            let u = self.get_node_id_with_min_distance(&visited);
            self.print_distances_and_visited(&visited, None);

            visited[u] = true;
            println!("Node {} is selected\n", u);

            img_cnt += 1;
            self.gen_dijkstra_image(img_cnt, &visited);

            let mut changed = false;
            for v in 0..n {
                let w = self.m(u, v);
                if !visited[v] && w != 0 && self.distances[u] != INFINITY_VALUE && self.distances[u] + w < self.distances[v] {
                    println!(
                        "Updating distances[{}]: {} --> ... --> {} --> {}; distance from {} to {} is {}\n",
                        v, start_node_id, u, v, u, v, w
                    );
                    self.distances[v] = self.distances[u] + w;
                    changed = true;
                }
            }
            if changed {
                img_cnt += 1;
                self.gen_dijkstra_image(img_cnt, &visited);
            }
            self.print_distances_and_visited(&visited, None);
        }
        // Output the shortest distances
        for v in 0..n {
            if self.distances[v] == INFINITY_VALUE {
                println!(
                    "Shortest path from node {} to node {}: INF ",
                    self.nodes[start_node_id].name, self.nodes[v].name
                );
            } else {
                println!(
                    "Shortest path from node {} to node {}: {}",
                    self.nodes[start_node_id].name, self.nodes[v].name, self.distances[v]
                );
            }
        }
    }
}
