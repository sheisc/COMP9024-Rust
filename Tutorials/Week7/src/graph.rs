//! A weighted graph represented by an adjacency matrix, with Dijkstra's shortest-path algorithm.
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};

#[allow(unused_imports)]
use crate::stack::{Stack, StackItemT};

// Also see INFINITY_VALUE
pub type AdjMatrixElementTy = i64;

// INFINITY_VALUE must align with the type of AdjMatrixElementTy
pub const INFINITY_VALUE: AdjMatrixElementTy = i64::MAX;

#[allow(dead_code)]
pub const CONNECTED: AdjMatrixElementTy = 1;

// Max length of an identifier (e.g., a graph node's name)
const MAX_ID_LEN: usize = 127;

// Storing information of a graph node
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
    // nodes[0], nodes[1], ..., nodes[n-1] on Heap
    nodes: Vec<GraphNode>,
    // number of nodes
    n: i64,
    // whether it is a directed graph
    is_directed: bool,
    // Added for Dijkstra
    distances: Vec<AdjMatrixElementTy>,
}

fn print_table_line(n: i64) {
    print!("\t-----------");
    for _ in 0..n {
        print!("---------");
    }
    println!();
}

fn get_node_id_with_min_distance(distances: &[AdjMatrixElementTy], visited: &[bool]) -> i64 {
    let mut min = INFINITY_VALUE;
    let mut min_index: i64 = -1;
    for u in 0..distances.len() {
        if !visited[u] && distances[u] <= min {
            min = distances[u];
            min_index = u as i64;
        }
    }
    assert!(min_index != -1);
    min_index
}

impl Graph {
    // 0 <= u < n,  0 <= v < n
    // Element(u, v) is (n * u + v) elements away from Element(0, 0)
    fn m(&self, u: i64, v: i64) -> AdjMatrixElementTy {
        self.adj_matrix[(self.n * u + v) as usize]
    }

    fn m_set(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        let n = self.n;
        self.adj_matrix[(n * u + v) as usize] = val;
    }

    // Create a graph which can contain n nodes
    pub fn new(n: i64, is_directed: bool) -> Self {
        assert!(n > 0);
        Graph {
            adj_matrix: vec![0; (n * n) as usize],
            nodes: vec![GraphNode::default(); n as usize],
            n,
            is_directed,
            distances: vec![INFINITY_VALUE; n as usize],
        }
    }

    fn is_legal_node_num(&self, u: i64) -> bool {
        u >= 0 && u < self.n
    }

    // Add an undirected edge between u and v
    pub fn add_undirected_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.m_set(u, v, val);
            self.m_set(v, u, val);
        }
    }

    // Add a directed edge from u to v
    pub fn add_directed_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            self.m_set(u, v, val);
        }
    }

    // Add a directed edge from u to v, or an undirected edge between u and v
    pub fn add_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_directed {
            self.add_directed_edge(u, v, val);
        } else {
            self.add_undirected_edge(u, v, val);
        }
    }

    pub fn add_node(&mut self, u: i64, name: &str) {
        if self.is_legal_node_num(u) {
            self.nodes[u as usize].name = name.chars().take(MAX_ID_LEN - 1).collect();
        }
    }

    // for debugging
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

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64, visited: Option<&[bool]>) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.to_dot(&dot_file_name, graph_name, self.is_directed, true, visited, true);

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

    $ dot -T png images/Dijkstra_0000.dot -o images/Dijkstra_0000.png
     */
    pub fn to_dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
    ) {
        let Ok(file) = File::create(file_path) else { return };
        let mut f = BufWriter::new(file);
        let edge_connector_str = if is_directed_graph {
            let _ = writeln!(f, "digraph {} {{", graph_name);
            "->"
        } else {
            let _ = writeln!(f, "graph {} {{", graph_name);
            "--"
        };

        for u in 0..self.n {
            let v_start = if is_directed_graph { 0 } else { u };
            for v in v_start..self.n {
                let val = self.m(u, v);
                if val != 0 {
                    let _ = write!(
                        f,
                        "\"Node {}:{}\" {} {{\"Node {}:{}\"}}",
                        self.nodes[u as usize].name,
                        self.distance_str(u),
                        edge_connector_str,
                        self.nodes[v as usize].name,
                        self.distance_str(v)
                    );
                    if display_label {
                        let _ = write!(f, " [label=\"{}\"]", val);
                    }
                    let _ = writeln!(f);
                }
            }
        }
        // "0" [color=red]
        for i in 0..self.n {
            let name = &self.nodes[i as usize].name;
            let dist = self.distance_str(i);
            if display_visited && visited.is_some_and(|v| v[i as usize]) {
                let _ = writeln!(f, "\"Node {}:{}\" [color=red]", name, dist);
            } else {
                let _ = writeln!(f, "\"Node {}:{}\"", name, dist);
            }
        }
        let _ = writeln!(f, "}}");
    }

    fn print_distances_and_visited(&self, visited: &[bool], pre_node_ids: Option<&[i64]>) {
        print_table_line(self.n);

        print!("\tnode id:   ");
        for i in 0..self.n {
            print!("{:9}", i);
        }
        println!();

        print_table_line(self.n);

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

        print_table_line(self.n);

        println!();
    }

    pub fn dijkstra(&mut self, start_node_id: i64) {
        assert!(self.is_legal_node_num(start_node_id));
        static CNT: AtomicI64 = AtomicI64::new(0);
        let n = self.n as usize;

        let mut visited = vec![false; n];
        self.distances.iter_mut().for_each(|d| *d = INFINITY_VALUE);

        self.gen_one_image("Dijkstra", "images/Dijkstra", CNT.load(Ordering::Relaxed), Some(&visited));
        //
        self.distances[start_node_id as usize] = 0;
        // Find the shortest distances
        for i in 0..self.n {
            println!(
                "============================================== Step {} ==============================================\n",
                i + 1
            );
            let u = get_node_id_with_min_distance(&self.distances, &visited);
            self.print_distances_and_visited(&visited, None);

            visited[u as usize] = true;
            println!("Node {} is selected\n", u);

            let c = CNT.fetch_add(1, Ordering::Relaxed) + 1;
            self.gen_one_image("Dijkstra", "images/Dijkstra", c, Some(&visited));

            let mut changed = false;
            for v in 0..self.n {
                let du = self.distances[u as usize];
                let w = self.m(u, v);
                if !visited[v as usize] && w != 0 && du != INFINITY_VALUE && du + w < self.distances[v as usize] {
                    println!(
                        "Updating distances[{}]: {} --> ... --> {} --> {}; distance from {} to {} is {}\n",
                        v, start_node_id, u, v, u, v, w
                    );
                    self.distances[v as usize] = du + w;
                    changed = true;
                }
            }
            if changed {
                let c = CNT.fetch_add(1, Ordering::Relaxed) + 1;
                self.gen_one_image("Dijkstra", "images/Dijkstra", c, Some(&visited));
            }
            self.print_distances_and_visited(&visited, None);
        }
        // Output the shortest distances
        self.print_shortest_distances(start_node_id, None);
    }

    fn print_shortest_distances(&self, start_node_id: i64, pre_node_ids: Option<&[i64]>) {
        for v in 0..self.n {
            let d = self.distances[v as usize];
            if d == INFINITY_VALUE {
                println!(
                    "Shortest path from node {} to node {}: INF ",
                    self.nodes[start_node_id as usize].name, self.nodes[v as usize].name
                );
            } else {
                println!(
                    "Shortest path from node {} to node {}: {}",
                    self.nodes[start_node_id as usize].name, self.nodes[v as usize].name, d
                );
                if let Some(_pre) = pre_node_ids {
                    // Uncomment after completing Q1-Q5 (display_path() is commented out above)
                    // self.display_path(_pre, start_node_id, v);
                }
            }
        }
    }

    /*
        Please complete the code in Q1-Q5 (display_path() and dijkstra2()),
        then uncomment the call in main.rs.

        Q1:  test whether u and v are the same node or not
        Q2:  get v's predecessor and save the predecessor's node id in v
        Q3:  get the name of node nid
        Q4:  set node start_node_id to be the predecessor of itself
        Q5:  set node u to be the predecessor of node v
     */

    /*
        Display the path from u to v.

    fn display_path(&self, pre_node_ids: &[i64], u: i64, mut v: i64) {
        let mut stack = Stack::new();
        stack.push(v);
        while ______Q1______ {
            ______Q2______;
            stack.push(v);
        }
        print!("\t");
        while !stack.is_empty() {
            let nid: StackItemT = stack.pop();
            print!("{}", ______Q3______);
            if !stack.is_empty() {
                print!(" --> ");
            }
        }
        println!();
        // the stack is released when it goes out of scope
    }

    pub fn dijkstra2(&mut self, start_node_id: i64) {
        const NO_PRE_NODE: i64 = -1;
        assert!(self.is_legal_node_num(start_node_id));
        static CNT: AtomicI64 = AtomicI64::new(0);
        let n = self.n as usize;

        let mut visited = vec![false; n];
        let mut pre_node_ids = vec![NO_PRE_NODE; n];
        self.distances.iter_mut().for_each(|d| *d = INFINITY_VALUE);

        self.gen_one_image("Dijkstra2", "images/Dijkstra2", CNT.load(Ordering::Relaxed), Some(&visited));
        //
        self.distances[start_node_id as usize] = 0;
        ______Q4______;

        for _ in 0..self.n {
            let u = get_node_id_with_min_distance(&self.distances, &visited);
            visited[u as usize] = true;

            let c = CNT.fetch_add(1, Ordering::Relaxed) + 1;
            self.gen_one_image("Dijkstra2", "images/Dijkstra2", c, Some(&visited));

            for v in 0..self.n {
                let du = self.distances[u as usize];
                let w = self.m(u, v);
                if !visited[v as usize] && w != 0 && du != INFINITY_VALUE && du + w < self.distances[v as usize] {
                    self.distances[v as usize] = du + w;
                    ______Q5______;
                }
            }
        }

        self.print_shortest_distances(start_node_id, Some(&pre_node_ids));
    }
    */
}
