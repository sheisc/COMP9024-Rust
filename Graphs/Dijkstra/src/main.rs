mod graph;

use graph::{system, Graph};

const NUM_OF_NODES: usize = 8;

fn test_dijkstra(is_directed: bool) {
    // Create a graph with 8 nodes
    let mut g = Graph::new(NUM_OF_NODES, is_directed);

    let node_names = ["0", "1", "2", "3", "4", "5", "6", "7"];
    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        g.add_node(u, name);
    }
    // edges: source node id, target node id, value of the edge
    let edges: [(usize, usize, i64); 11] = [
        (3, 0, 4),
        (3, 4, 2),
        (0, 2, 3),
        (0, 4, 4),
        (4, 2, 4),
        (4, 6, 5),
        (2, 5, 5),
        (1, 2, 2),
        (1, 5, 2),
        (6, 5, 5),
        (6, 7, 3),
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

    let u = 3;
    println!("Dijkstra() starting from node {}:\n", u);
    g.dijkstra(u);
}

fn main() {
    // directed graph
    println!("########################### TestDijkstra(directed) ######################\n\n");
    test_dijkstra(true);
    println!("\n\n\n\n\n########################### TestDijkstra(undirected) ######################\n\n");
    // undirected graph
    test_dijkstra(false);
}
