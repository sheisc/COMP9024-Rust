mod graph;

use graph::{Graph, CONNECTED};
use std::process::Command;

const NUM_OF_NODES: usize = 8;

fn main() {
    // Create an undirected graph with 8 nodes
    let mut graph = Graph::new(NUM_OF_NODES as i64, false);

    //let node_names = ["A", "B", "C", "D", "E", "F", "G", "H"];
    let node_names: [&str; NUM_OF_NODES] = ["0", "1", "2", "3", "4", "5", "6", "7"];

    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        graph.add_node(u as i64, name);
    }
    // edges: source node id, target/destination node id, value of the edge
    let edges: [[i64; 3]; 9] = [
        [3, 0, CONNECTED],
        [0, 2, CONNECTED],
        [0, 4, CONNECTED],
        [4, 2, CONNECTED],
        [2, 5, CONNECTED],
        [2, 1, CONNECTED],
        [2, 6, CONNECTED],
        [1, 5, CONNECTED],
        [6, 7, CONNECTED],
    ];

    // Add edges
    for e in edges.iter() {
        graph.add_edge(e[0], e[1], e[2]);
    }

    graph.print();

    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = Command::new("sh").arg("-c").arg("mkdir -p images").status();
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh").arg("-c").arg("rm -f images/*.dot images/*.png").status();

    graph.gen_one_image("OurUndirectedGraph", "images/OurUndirectedGraph", 0, None);
}
