mod disjoint_sets;
mod graph;

use graph::Graph;
use std::process::Command;

const NUM_OF_NODES: usize = 8;

fn test_kruskal_mst() {
    // Create an undirected graph with 8 nodes
    let mut graph = Graph::new(NUM_OF_NODES as i64, false);

    //let node_names = ["A", "B", "C", "D", "E", "F", "G", "H"];
    let node_names: [&str; NUM_OF_NODES] = ["0", "1", "2", "3", "4", "5", "6", "7"];

    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        graph.add_node(u as i64, name);
    }
    // edges: source node id, target node id, value of the edge
    let edges: [[i64; 3]; 8] = [
        [3, 0, 4],
        [3, 4, 2],
        [0, 4, 4],
        [2, 5, 1],
        [1, 2, 2],
        [1, 5, 2],
        [6, 5, 5],
        [6, 7, 3],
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

    graph.kruskal_mst();
}

fn main() {
    println!("\n########################### TestKruskalMST() ######################\n");
    test_kruskal_mst();
}
