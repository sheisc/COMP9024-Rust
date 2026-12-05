mod graph;

use graph::Graph;
use std::process::Command;

const NUM_OF_NODES: usize = 6;

fn test_traveling_salesman(is_directed: bool) {
    // Create a graph with 6 nodes
    let mut graph = Graph::new(NUM_OF_NODES as i64, is_directed);
    let node_names: [&str; NUM_OF_NODES] = ["City0", "City1", "City2", "City3", "City4", "City5"];

    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        graph.add_node(u as i64, name);
    }
    // edges: source node id, target node id, value of the edge
    let edges: [[i64; 3]; 15] = [
        [0, 1, 2],
        [0, 2, 2],
        [0, 3, 5],
        [0, 4, 9],
        [0, 5, 3],
        [1, 2, 4],
        [1, 3, 6],
        [1, 4, 7],
        [1, 5, 8],
        [2, 3, 8],
        [2, 4, 6],
        [2, 5, 3],
        [3, 4, 4],
        [3, 5, 9],
        [4, 5, 10],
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

    graph.tsp_permute();

    graph.tsp_nearest_neighbour(0);

    //graph.tsp_nearest_neighbour(1);
}

fn main() {
    println!("\n\n\n\n\n########################### TestTravelingSalesman(undirected) ######################\n\n");
    // undirected graph
    test_traveling_salesman(false);
}
