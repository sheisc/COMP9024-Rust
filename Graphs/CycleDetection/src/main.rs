mod cycle;
mod dfs;
mod graph;
mod stack;

use graph::{system, Graph, CONNECTED};

const NUM_OF_NODES: usize = 8;

fn test_cycle_detection(is_directed: bool) {
    // Create a graph with 8 nodes
    let mut g = Graph::new(NUM_OF_NODES, is_directed);

    let node_names = ["0", "1", "2", "3", "4", "5", "6", "7"];
    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        g.add_node(u, name);
    }
    // edges: source node id, target node id, value of the edge
    let edges = [
        (0, 2, CONNECTED),
        (1, 5, CONNECTED),
        (2, 1, CONNECTED),
        (2, 4, CONNECTED),
        (2, 5, CONNECTED),
        (3, 0, CONNECTED),
        (4, 0, CONNECTED),
        (4, 7, CONNECTED),
        (6, 2, CONNECTED),
        (7, 6, CONNECTED),
    ];
    // Add edges
    for &(u, v, w) in edges.iter() {
        g.add_edge(u, v, w);
    }

    g.print();

    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");
    // remove the *.dot and *.png files in the directory 'images'
    //system("rm -f images/*.dot images/*.png");

    if g.has_cycle() {
        println!("The graph is cyclic.");
    } else {
        println!("The graph is acyclic.");
    }
}

fn main() {
    stack::test_iterator();
    // directed graph
    println!("########################### TestCycleDetection(directed) ######################\n\n");
    test_cycle_detection(true);
    println!("\n\n\n\n\n########################### TestCycleDetection(undirected) ######################\n\n");
    // undirected graph
    test_cycle_detection(false);
}
