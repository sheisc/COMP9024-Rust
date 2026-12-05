mod bfs;
mod graph;
mod queue;

use graph::{system, Graph, CONNECTED};

const NUM_OF_NODES: usize = 8;

fn test_bfs(is_directed: bool) {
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

    g.bfs();
}

fn main() {
    // directed graph
    println!("########################### TestBFS(directed) ######################\n\n");
    test_bfs(true);
    println!("\n\n\n\n\n########################### TestBFS(undirected) ######################\n\n");
    // undirected graph
    test_bfs(false);
}
