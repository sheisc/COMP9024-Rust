//! Graph represented by an adjacency matrix, plus algorithms for the Traveling Salesman Problem.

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

    /////////////////////////////////////  TravelingSalesman() ///////////////////////////////////////////

    fn get_route_length(&self, route: &[i64]) -> AdjMatrixElementTy {
        let n = route.len();
        let mut length = 0;
        for i in 0..n {
            let u = route[i];
            let v = route[(i + 1) % n];
            let val = self.m(u, v);
            if val == 0 {
                // not connected
                return INFINITY_VALUE;
            }
            length += val;
        }
        length
    }

    fn print_current_route(&self, route: &[i64], min_val: AdjMatrixElementTy) {
        let n = route.len();
        print!("The length of the route is {}: ", min_val);
        for i in 0..n {
            print!("{} -> ", self.nodes[route[i] as usize].name);
            if i == n - 1 {
                let v = route[(i + 1) % n];
                print!("{}\n\n", self.nodes[v as usize].name);
            }
        }
    }

    /// Enumerate all permutations of route[left..=right] (brute force, O(n!)).
    fn permute_all_routes(&mut self, route: &mut [i64], left: usize, right: usize, min_route: &mut [i64], min_val: &mut AdjMatrixElementTy) {
        if left >= right {
            let length = self.get_route_length(route);
            if length < *min_val {
                *min_val = length;
                min_route.copy_from_slice(route);
                self.print_current_route(route, length);
                self.gen_next_image(None, Some(route));
            }
        } else {
            for i in left..=right {
                route.swap(left, i);
                self.permute_all_routes(route, left + 1, right, min_route, min_val);
                route.swap(left, i);
            }
        }
    }

    /// Exact solution by trying every permutation of the cities.
    pub fn tsp_permute(&mut self) {
        let n = self.n as usize;
        let mut route: Vec<i64> = (0..self.n).collect();
        let mut min_route = vec![0i64; n];
        let mut min_val = INFINITY_VALUE;

        self.permute_all_routes(&mut route, 0, n - 1, &mut min_route, &mut min_val);

        if min_val != INFINITY_VALUE {
            print!("\n\n******** The shortest route found in TspPermute()  ************ \n\n");
            self.print_current_route(&min_route, min_val);
        } else {
            print!("\n\nNo route found in TspPermute().\n\n");
        }

        self.gen_next_image(None, Some(&min_route));
    }

    /// Greedy heuristic: starting from node u, always go to the nearest unvisited neighbour.
    pub fn tsp_nearest_neighbour(&mut self, mut u: i64) {
        assert!(self.is_legal_node_num(u));
        let n = self.n as usize;
        let mut visited = vec![false; n];
        let mut route = vec![0i64; n];
        route[0] = u;
        visited[u as usize] = true;
        let mut step = 1;
        while step < n {
            let mut min_distance = INFINITY_VALUE;
            let mut min_node_id = -1i64;
            // find the nearest unvisited neighbour
            for v in 0..n {
                if !visited[v] {
                    let distance = self.m(u, v as i64);
                    if distance != 0 && distance < min_distance {
                        min_node_id = v as i64;
                        min_distance = distance;
                    }
                }
            }
            u = min_node_id;
            if min_node_id != -1 {
                route[step] = min_node_id;
                visited[min_node_id as usize] = true;
            } else {
                break;
            }
            step += 1;
        }
        if step < n {
            print!("\n\nNo route found in TspNearestNeighbour().\n\n");
        } else {
            let length = self.get_route_length(&route);
            print!("\n\n******** The shortest route in TspNearestNeighbour({}) ************ \n\n", route[0]);
            self.print_current_route(&route, length);
            self.gen_next_image(None, Some(&route));
        }
    }

    ///////////////////////// graph2dot() ////////////////////////////////////////////////////////////////

    fn gen_next_image(&mut self, visited: Option<&[bool]>, route: Option<&[i64]>) {
        self.gen_one_image("TravelingSalesman", "images/TravelingSalesman", self.img_count, visited, route);
        self.img_count += 1;
    }

    // Based on graph2dot()
    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64, visited: Option<&[bool]>, route: Option<&[i64]>) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.graph2dot(&dot_file_name, graph_name, self.is_directed, true, visited, true, route);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(command).status();
    }

    /// Dot Files (node ids are the addresses of the graph nodes, as in the C version)
    #[allow(clippy::too_many_arguments)]
    pub fn graph2dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
        route: Option<&[i64]>,
    ) {
        let Ok(file) = File::create(file_path) else {
            return;
        };
        let mut f = BufWriter::new(file);
        let _ = self.write_dot(&mut f, graph_name, is_directed_graph, display_label, visited, display_visited, route);
    }

    #[allow(clippy::too_many_arguments)]
    fn write_dot<W: Write>(
        &self,
        f: &mut W,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
        route: Option<&[i64]>,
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
                    write!(f, "\"{:p}\" {} \"{:p}\"", &self.nodes[u as usize], edge_connector_str, &self.nodes[v as usize])?;
                    if display_label {
                        write!(f, " [label=\"{}\"]", val)?;
                    }
                    if route.is_some_and(|r| is_in_route(u, v, r, self.is_directed)) {
                        write!(f, " [color=red]")?;
                    }
                    writeln!(f)?;
                }
            }
        }
        for i in 0..self.n as usize {
            if display_visited && visited.is_some_and(|vis| vis[i]) {
                writeln!(f, "\"{:p}\" [label=\"{}\"] [color=red]", &self.nodes[i], self.nodes[i].name)?;
            } else {
                writeln!(f, "\"{:p}\" [label=\"{}\"] ", &self.nodes[i], self.nodes[i].name)?;
            }
        }
        writeln!(f, "}}")?;
        f.flush()
    }
}

/// Test whether edge u-->v (or v-->u in an undirected graph) is in the route[]
fn is_in_route(u: i64, v: i64, route: &[i64], is_directed: bool) -> bool {
    let n = route.len();
    for i in 0..n {
        let u2v = route[i] == u && route[(i + 1) % n] == v;
        let v2u = route[i] == v && route[(i + 1) % n] == u;
        if is_directed && u2v {
            return true;
        }
        if !is_directed && (u2v || v2u) {
            return true;
        }
    }
    false
}
