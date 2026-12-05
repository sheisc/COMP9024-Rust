mod graph;
mod queue;

use graph::Graph;
use std::process::Command;

const NUM_OF_NODES: usize = 6;

fn test_edmonds_karp_mf() {
    // Create a directed graph with 6 nodes
    let mut graph = Graph::new(NUM_OF_NODES as i64, true);

    let node_names: [&str; NUM_OF_NODES] = ["Source", "Node1", "Node2", "Node3", "Node4", "Sink"];

    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        graph.add_node(u as i64, name);
    }

    // edges: source node id, target node id, value of the edge
    let edges: [[i64; 3]; 9] = [
        [0, 1, 3],
        [0, 2, 7],
        [1, 3, 3],
        [1, 4, 4],
        [2, 1, 5],
        [2, 4, 3],
        [3, 4, 3],
        [3, 5, 2],
        [4, 5, 6],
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

    let max_flow = graph.edmonds_karp_mf(0, 5);

    println!("Max flow is {} \n", max_flow);
}

fn main() {
    println!("\n########################### TestEdmondsKarpMF() ######################\n");
    test_edmonds_karp_mf();
}
