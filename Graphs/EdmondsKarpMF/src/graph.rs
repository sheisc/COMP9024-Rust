//! Graph represented by an adjacency matrix, plus the Edmonds-Karp max-flow algorithm.

#![allow(dead_code)]

use crate::queue::Queue;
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

        In the max-flow algorithm, adj_matrix holds the residual capacities,
        while orig_matrix keeps the original capacities.
     */
    adj_matrix: Vec<AdjMatrixElementTy>,
    orig_matrix: Vec<AdjMatrixElementTy>,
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
        let sz = (n * n) as usize;
        Graph {
            adj_matrix: vec![0; sz],
            orig_matrix: vec![0; sz],
            nodes: vec![GraphNode::default(); n as usize],
            n,
            is_directed,
            img_count: 0,
        }
    }

    // 0 <= u < n,  0 <= v < n
    // Element(u, v) is (n * u + v) elements away from Element(0, 0)
    fn idx(&self, u: i64, v: i64) -> usize {
        (self.n * u + v) as usize
    }

    fn m(&self, u: i64, v: i64) -> AdjMatrixElementTy {
        self.adj_matrix[self.idx(u, v)]
    }

    fn m_mut(&mut self, u: i64, v: i64) -> &mut AdjMatrixElementTy {
        let i = self.idx(u, v);
        &mut self.adj_matrix[i]
    }

    fn orig(&self, u: i64, v: i64) -> AdjMatrixElementTy {
        self.orig_matrix[self.idx(u, v)]
    }

    fn is_legal_node_num(&self, u: i64) -> bool {
        u >= 0 && u < self.n
    }

    /// Add an undirected edge between u and v
    pub fn add_undirected_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            let (a, b) = (self.idx(u, v), self.idx(v, u));
            self.adj_matrix[a] = val;
            self.adj_matrix[b] = val;
            self.orig_matrix[a] = val;
            self.orig_matrix[b] = val;
        }
    }

    /// Add a directed edge from u to v
    pub fn add_directed_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            let a = self.idx(u, v);
            self.adj_matrix[a] = val;
            self.orig_matrix[a] = val;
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

    fn print_path(&self, source: i64, sink: i64, parents: &[i64], path_flow: AdjMatrixElementTy) {
        // Print the path from source to sink
        print!("Path: ");
        let mut path = Vec::new();
        let mut v = sink;
        while v != source {
            path.push(v);
            v = parents[v as usize];
        }
        path.push(source);

        let names: Vec<&str> = path
            .iter()
            .rev()
            .map(|&x| self.nodes[x as usize].name.as_str())
            .collect();
        print!("{}", names.join(" -> "));
        println!(", Flow: {}", path_flow);
    }

    /// Breadth-first search for an augmenting path (in the residual graph) from source to sink.
    /// Using BFS means the shortest augmenting path (in number of edges) is always chosen,
    /// which is what distinguishes Edmonds-Karp from the generic Ford-Fulkerson method.
    /// Returns true when it finds a path, otherwise false.
    pub fn get_path_in_bfs(&self, source: i64, sink: i64, parents: &mut [i64], visited: &mut [bool]) -> bool {
        visited.iter_mut().for_each(|x| *x = false);

        let mut queue = Queue::new();
        queue.enqueue(source);
        visited[source as usize] = true;
        parents[source as usize] = -1;

        while !queue.is_empty() {
            let u = queue.dequeue();
            for v in 0..self.n {
                if !visited[v as usize] && self.m(u, v) > 0 {
                    queue.enqueue(v);
                    visited[v as usize] = true;
                    parents[v as usize] = u;
                    if v == sink {
                        return true;
                    }
                }
            }
        }
        println!();
        false
    }

    pub fn edmonds_karp_mf(&mut self, source: i64, sink: i64) -> AdjMatrixElementTy {
        let n = self.n as usize;
        let mut parents = vec![-1i64; n];
        let mut visited = vec![false; n];
        let mut path = vec![-1i64; n];

        let mut max_flow: AdjMatrixElementTy = 0;

        self.gen_next_image("EdmondsKarpMF", "images/EdmondsKarpMF", &path, 0, false);

        while self.get_path_in_bfs(source, sink, &mut parents, &mut visited) {
            let mut path_flow = INFINITY_VALUE;

            let mut len = 0usize;
            path[len] = sink;
            len += 1;

            // Get the minimum capacity in the found path
            let mut v = sink;
            while v != source {
                let u = parents[v as usize];
                path[len] = u;
                len += 1;
                if self.m(u, v) < path_flow {
                    path_flow = self.m(u, v);
                }
                v = u;
            }

            self.gen_next_image("EdmondsKarpMF", "images/EdmondsKarpMF", &path, len, true);

            // Update residual capacities of the edges and reversed edges along the path
            let mut v = sink;
            while v != source {
                let u = parents[v as usize];
                *self.m_mut(u, v) -= path_flow;
                *self.m_mut(v, u) += path_flow;
                v = u;
            }

            max_flow += path_flow;

            self.print_path(source, sink, &parents, path_flow);

            self.gen_next_image("EdmondsKarpMF", "images/EdmondsKarpMF", &path, 0, true);
            self.gen_next_image("EdmondsKarpMF", "images/EdmondsKarpMF", &path, 0, false);
        }

        max_flow
    }

    ////////////////////// Graph2Dot ////////////////////////////////////////////////

    fn gen_next_image(&mut self, graph_name: &str, file_name: &str, path: &[i64], len: usize, display_reversed_edges: bool) {
        let seq = self.img_count;
        self.gen_one_image(graph_name, file_name, seq, path, len, display_reversed_edges);
        self.img_count += 1;
    }

    pub fn gen_one_image(
        &self,
        graph_name: &str,
        file_name: &str,
        seq_no: i64,
        path: &[i64],
        len: usize,
        display_reversed_edges: bool,
    ) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.graph2dot(&dot_file_name, graph_name, self.is_directed, &path[..len], display_reversed_edges);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(command).status();
    }

    /// Dot Files
    pub fn graph2dot(&self, file_path: &str, graph_name: &str, is_directed_graph: bool, path: &[i64], display_reversed_edges: bool) {
        let Ok(file) = File::create(file_path) else {
            return;
        };
        let mut f = BufWriter::new(file);
        let _ = self.write_dot(&mut f, graph_name, is_directed_graph, path, display_reversed_edges);
    }

    fn write_dot<W: Write>(&self, f: &mut W, graph_name: &str, is_directed_graph: bool, path: &[i64], display_reversed_edges: bool) -> std::io::Result<()> {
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
                let orig_val = self.orig(u, v);
                if val != 0 || orig_val != 0 {
                    // an edge with orig_val == 0 is a reversed edge in the residual graph
                    if orig_val == 0 && !display_reversed_edges {
                        continue;
                    }
                    write!(f, "\"{}\" {} {{\"{}\"}}", self.nodes[u as usize].name, edge_connector_str, self.nodes[v as usize].name)?;
                    if orig_val == 0 {
                        write!(f, " [label=\"0/{}\"]", val)?;
                        write!(f, " [color=red] ")?;
                    } else {
                        // label: flow/capacity
                        write!(f, " [label=\"{}/{}\"]", orig_val - val, orig_val)?;
                        if val == 0 {
                            write!(f, " [color=gray] ")?;
                        }
                    }
                    writeln!(f)?;
                }
            }
        }

        // nodes on the current augmenting path are drawn as boxes
        for i in 0..self.n {
            write!(f, "\"{}\"", self.nodes[i as usize].name)?;
            if path.contains(&i) {
                writeln!(f, " [shape=box]")?;
            } else {
                writeln!(f)?;
            }
        }
        writeln!(f, "}}")?;
        f.flush()
    }
}
