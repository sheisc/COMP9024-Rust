use crate::queue::Queue;
use crate::random::random;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};

pub type AdjMatrixElementTy = i64;

pub const CONNECTED: AdjMatrixElementTy = 1;

// Max length of an identifier (e.g., a graph node's name)
const MAX_ID_LEN: usize = 127;

// Storing information of a graph node
#[derive(Clone, Default)]
struct GraphNode {
    name: String,
    // for topological sorting
    in_degree: i64,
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
    n: usize,
    // whether it is a directed graph
    is_directed: bool,
}

const ILLEGAL_NODE_ID: i64 = -1;

static TOPO_IMAGE_CNT: AtomicI64 = AtomicI64::new(0);

impl Graph {
    /*
        Create a graph which can contain n nodes
     */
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
    fn elem(&self, u: usize, v: usize) -> AdjMatrixElementTy {
        self.adj_matrix[self.n * u + v]
    }

    fn elem_mut(&mut self, u: usize, v: usize) -> &mut AdjMatrixElementTy {
        let n = self.n;
        &mut self.adj_matrix[n * u + v]
    }

    fn is_legal_node_num(&self, u: i64) -> bool {
        u >= 0 && (u as usize) < self.n
    }

    /*
        Add an undirected edge between u and v
     */
    pub fn add_undirected_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            *self.elem_mut(u as usize, v as usize) = val;
            *self.elem_mut(v as usize, u as usize) = val;
        }
    }

    /*
        Add a directed edge from u to v
     */
    pub fn add_directed_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_legal_node_num(u) && self.is_legal_node_num(v) {
            *self.elem_mut(u as usize, v as usize) = val;
        }
    }

    /*
        Add a directed edge from u to v, or an undirected edge between u and v
     */
    pub fn add_edge(&mut self, u: i64, v: i64, val: AdjMatrixElementTy) {
        if self.is_directed {
            self.add_directed_edge(u, v, val);
        } else {
            self.add_undirected_edge(u, v, val);
        }
    }

    pub fn add_node(&mut self, u: i64, name: &str) {
        if self.is_legal_node_num(u) {
            // like snprintf(name, MAX_ID_LEN, "%s", name): at most MAX_ID_LEN - 1 characters
            self.nodes[u as usize].name = name.chars().take(MAX_ID_LEN - 1).collect();
        }
    }

    // for debugging
    pub fn print(&self) {
        println!("**********  The Adjacency Matrix ************* ");
        for u in 0..self.n {
            for v in 0..self.n {
                print!("{} ", self.elem(u, v));
            }
            println!();
        }
        println!("\n****** Graph Nodes ********");
        for (u, node) in self.nodes.iter().enumerate() {
            println!("Graph Node {}: {}", u, node.name);
        }
        println!();
    }

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64, visited: Option<&[bool]>) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        let _ = self.to_dot(&dot_file_name, graph_name, self.is_directed, false, visited, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }

    /*
    digraph topoSort {
    "Job 0_In=0" -> {"Job 2_In=0"} [style=invis]
    "Job 0_In=0" -> {"Job 3_In=0"} [style=invis]
    ...
    "Job 5_In=0" -> {"Job 8_In=3"}
    "Job 6_In=0" -> {"Job 8_In=3"}
    "Job 7_In=0" -> {"Job 8_In=3"}
    "Job 0_In=0" [color=red]
    ...
    "Job 4_In=0" [color=red]
    "Job 5_In=0"
    ...
    "Job 8_In=3"
    }
     */
    pub fn to_dot(
        &self,
        file_path: &str,
        graph_name: &str,
        is_directed_graph: bool,
        display_label: bool,
        visited: Option<&[bool]>,
        display_visited: bool,
    ) -> io::Result<()> {
        let mut f = BufWriter::new(File::create(file_path)?);
        let edge_connector_str = if is_directed_graph {
            writeln!(f, "digraph {} {{", graph_name)?;
            "->"
        } else {
            writeln!(f, "graph {} {{", graph_name)?;
            "--"
        };
        let is_visited = |i: usize| visited.map_or(false, |vis| vis[i]);

        for u in 0..self.n {
            let v_start = if is_directed_graph { 0 } else { u };
            for v in v_start..self.n {
                let val = self.elem(u, v);
                if val != 0 {
                    let edge_style_str = if is_visited(u) { "[style=invis]" } else { "" };
                    write!(
                        f,
                        "\"{}_In={}\" {} {{\"{}_In={}\"}} {}",
                        self.nodes[u].name,
                        self.nodes[u].in_degree,
                        edge_connector_str,
                        self.nodes[v].name,
                        self.nodes[v].in_degree,
                        edge_style_str
                    )?;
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
        for (i, node) in self.nodes.iter().enumerate() {
            if display_visited && is_visited(i) {
                writeln!(f, "\"{}_In={}\" [color=red]", node.name, node.in_degree)?;
            } else {
                writeln!(f, "\"{}_In={}\"", node.name, node.in_degree)?;
            }
        }
        writeln!(f, "}}")?;
        f.flush()
    }

    pub fn get_in_degree(&self, v: usize) -> i64 {
        assert!(v < self.n);
        (0..self.n).filter(|&u| self.elem(u, v) != 0).count() as i64
    }

    pub fn topological_sort(&mut self) {
        let mut visited = vec![false; self.n];
        let mut node_ids = vec![0i64; self.n];

        for v in 0..self.n {
            self.nodes[v].in_degree = self.get_in_degree(v);
        }

        let gen = |g: &Graph, visited: &[bool]| {
            let cnt = TOPO_IMAGE_CNT.fetch_add(1, Ordering::Relaxed) + 1;
            g.gen_one_image("TopologicalSort", "images/TopologicalSort", cnt, Some(visited));
        };
        gen(self, &visited);

        let mut queue = Queue::new();

        // number of nodes waiting to be enqueued
        let mut waiting_count = 0;
        for v in 0..self.n {
            if self.nodes[v].in_degree == 0 {
                // Start from the nodes that don't have any predecessor
                node_ids[waiting_count] = v as i64;
                waiting_count += 1;
            }
        }
        // enqueue node ids randomly
        enqueue_node_ids(&mut node_ids[..waiting_count], &mut queue, true);

        // the number of nodes in the topological order list
        let mut sorted_nodes_count = 0;
        while !queue.is_empty() {
            let u = queue.dequeue() as usize;
            println!("{}", self.nodes[u].name);

            waiting_count = 0;
            for v in 0..self.n {
                if self.elem(u, v) != 0 {
                    self.nodes[v].in_degree -= 1;
                    // When in_degree of v is 0, it means all its predecessors have been visited
                    if self.nodes[v].in_degree == 0 {
                        node_ids[waiting_count] = v as i64;
                        waiting_count += 1;
                    }
                }
            }
            // enqueue node ids randomly
            enqueue_node_ids(&mut node_ids[..waiting_count], &mut queue, true);
            sorted_nodes_count += 1;
            // Generate the image
            visited[u] = true;
            gen(self, &visited);
        }

        if sorted_nodes_count != self.n {
            print!("\n\nThe graph is cyclic.\n\n");
        }
    }
}

fn enqueue_node_ids(node_ids: &mut [i64], queue: &mut Queue, randomly: bool) {
    let count = node_ids.len();
    if randomly {
        let mut n = 0;
        while n < count {
            let x = (random() % count as i64) as usize;
            // If node_ids[x] has not been processed yet
            if node_ids[x] != ILLEGAL_NODE_ID {
                queue.enqueue(node_ids[x]);
                node_ids[x] = ILLEGAL_NODE_ID;
                n += 1;
            }
        }
    } else {
        for &id in node_ids.iter() {
            queue.enqueue(id);
        }
    }
}
