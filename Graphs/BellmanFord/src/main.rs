mod graph;

use graph::{system, Graph};

const NUM_OF_NODES: usize = 6;

fn main() {
    // Create a directed graph with 6 nodes
    let mut g = Graph::new(NUM_OF_NODES, true);

    let node_names = ["0", "1", "2", "3", "4", "5"];
    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        g.add_node(u, name);
    }
    // edges: source node id, target node id, value of the edge
    let edges: [(usize, usize, i64); 7] = [
        (5, 4, 15),
        (4, 3, 20),
        (3, 2, 15),
        (2, 1, 10),
        (1, 0, -100),
        (5, 0, 10),
        // Forming a negative cycle
        (0, 5, 20),
    ];
    // Add edges
    for &(u, v, w) in edges.iter() {
        g.add_edge(u, v, w);
    }

    g.print();

    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");
    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    let u = 5;
    println!("BellmanFord() starting from node {}:\n", u);
    if g.bellman_ford(u) {
        println!("Negative cycles detected.");
    }
}
