//! A graph represented by an adjacency matrix, with recursive depth-first search.
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};

#[allow(unused_imports)]
use crate::stack::{Stack, StackItemT};

pub type AdjMatrixElementTy = i64;

pub const CONNECTED: AdjMatrixElementTy = 1;

// Max length of an identifier (e.g., a graph node's name)
const MAX_ID_LEN: usize = 127;

// Storing information of a graph node
#[derive(Clone, Default)]
struct GraphNode {
    name: String,
    onstack: bool,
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

        self.to_dot(&dot_file_name, graph_name, self.is_directed, false, visited, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(command).status();
    }

    /*
        Please complete the code in Q1-Q5 (then remove the comment markers
        and uncomment the call in main.rs):

        Q1:  create a data stack
        Q2:  push u onto the data stack
        Q3:  test whether the data stack is empty
        Q4:  push v onto the data stack
        Q5:  free the heap space occupied by the data stack
             (in Rust: drop(stack), or simply let it go out of scope)

    pub fn non_recursive_dfs(&self, u: i64) {
        assert!(self.is_legal_node_num(u));
        static CNT: AtomicI64 = AtomicI64::new(0);

        let mut visited = vec![false; self.n as usize];
        let mut stack = ______Q1______;

        self.gen_one_image("dfs", "images/NonRecursiveDFS", CNT.load(Ordering::Relaxed), Some(&visited));
        println!("\n\t\t\t\tpush {}", u);
        ______Q2______;

        while ______Q3______ {
            println!();
            stack.print();
            let cur_node_id = stack.pop();
            println!("\t\t\t\tpop {}", cur_node_id);
            if !visited[cur_node_id as usize] {
                visited[cur_node_id as usize] = true;
                println!("\t\t\t\t\t\tvisiting {}", self.nodes[cur_node_id as usize].name);

                let cnt = CNT.fetch_add(1, Ordering::Relaxed) + 1;
                self.gen_one_image("dfs", "images/NonRecursiveDFS", cnt, Some(&visited));

                //for v in 0..self.n {
                for v in (0..self.n).rev() {
                    if self.m(cur_node_id, v) == CONNECTED && !visited[v as usize] {
                        ______Q4______;
                        println!("\t\t\t\tpush {}", v);
                    }
                }
            }
        }
        println!();
        ______Q5______;
    }
    */

    fn depth_first_search(&mut self, u: i64, visited: &mut [bool]) {
        static I: AtomicI64 = AtomicI64::new(0);

        visited[u as usize] = true;
        self.nodes[u as usize].onstack = true;
        println!("visiting {}", self.nodes[u as usize].name);

        let i = I.fetch_add(1, Ordering::Relaxed) + 1;
        self.gen_one_image("dfs", "images/RecursiveDFS", i, Some(visited));

        // recursively visit the adjacent nodes of u, if they have not been visited yet
        for v in 0..self.n {
            if self.m(u, v) == CONNECTED && !visited[v as usize] {
                self.depth_first_search(v, visited);
            }
        }
        self.nodes[u as usize].onstack = false;
    }

    pub fn recursive_dfs(&mut self, u: i64) {
        let mut visited = vec![false; self.n as usize];
        for node in self.nodes.iter_mut() {
            node.onstack = false;
        }
        self.gen_one_image("dfs", "images/RecursiveDFS", 0, Some(&visited));
        self.depth_first_search(u, &mut visited);
        println!();
    }

    /*
        Dot Files

    1.  Directed graph with labels

        digraph ShortestGraph {
        "3" -> {"0"} [label="4"]
        "3" -> {"4"} [label="2"]
        ...
        }

    2. Undirected graph without labels

        graph DfsGraph {
        "3" -- {"0"}
        "0" -- {"2"}
        ...
        }

    3.  Once we get a dot file, we can convert it into a png file.

    Week5$ dot -T png images/RecursiveDFS_0000.dot -o images/RecursiveDFS_0000.png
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
                        "\"{}\" {} {{\"{}\"}}",
                        self.nodes[u as usize].name, edge_connector_str, self.nodes[v as usize].name
                    );
                    if display_label {
                        let _ = write!(f, " [label=\"{}\"]", val);
                    }
                    let _ = writeln!(f);
                }
            }
        }
        // "0" [color=red]
        for (i, node) in self.nodes.iter().enumerate() {
            let is_visited = display_visited && visited.is_some_and(|v| v[i]);
            let _ = match (is_visited, node.onstack) {
                (true, true) => writeln!(f, "\"{}\" [color=red] [shape=box]", node.name),
                (true, false) => writeln!(f, "\"{}\" [color=red]", node.name),
                (false, true) => writeln!(f, "\"{}\"  [shape=box]", node.name),
                (false, false) => writeln!(f, "\"{}\"", node.name),
            };
        }
        let _ = writeln!(f, "}}");
    }
}
