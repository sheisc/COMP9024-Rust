mod graph;
mod queue;
mod random;

use graph::{AdjMatrixElementTy, Graph, CONNECTED};
use std::process::Command;

const NUM_OF_NODES: usize = 9;

fn test_topological_sort(edges: &[[AdjMatrixElementTy; 3]]) {
    // directed graph
    print!("########################### TestTopologicalSort() ######################\n\n\n");

    let mut graph = Graph::new(NUM_OF_NODES, true);

    let node_names = [
        "Course 0", "Course 1", "Course 2", "Course 3", "Course 4", "Course 5", "Course 6",
        "Course 7", "Course 8",
    ];

    // Add nodes
    for (u, name) in node_names.iter().enumerate() {
        graph.add_node(u as i64, name);
    }

    // Add edges
    for e in edges {
        graph.add_edge(e[0], e[1], e[2]);
    }

    graph.print();

    graph.topological_sort();
}

fn main() {
    random::srandom_time();

    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = Command::new("sh").arg("-c").arg("mkdir -p images").status();
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh")
        .arg("-c")
        .arg("rm -f images/*.dot images/*.png")
        .status();

    // edges: source node id, target node id, value of the edge
    let edges = [
        [0, 2, CONNECTED],
        [0, 3, CONNECTED],
        [0, 4, CONNECTED],
        [1, 3, CONNECTED],
        [1, 4, CONNECTED],
        [2, 5, CONNECTED],
        [2, 6, CONNECTED],
        [3, 2, CONNECTED],
        [3, 6, CONNECTED],
        [3, 7, CONNECTED],
        [4, 7, CONNECTED],
        [4, 8, CONNECTED],
        [5, 8, CONNECTED],
        [6, 8, CONNECTED],
        [7, 8, CONNECTED],
    ];
    test_topological_sort(&edges);

    // with cycles
    let edges2 = [
        [0, 2, CONNECTED],
        [0, 3, CONNECTED],
        [0, 4, CONNECTED],
        [1, 3, CONNECTED],
        [1, 4, CONNECTED],
        [2, 5, CONNECTED],
        [2, 6, CONNECTED],
        [3, 2, CONNECTED],
        [3, 6, CONNECTED],
        [3, 7, CONNECTED],
        [4, 8, CONNECTED],
        [5, 8, CONNECTED],
        [6, 4, CONNECTED],
        [7, 4, CONNECTED],
        [8, 7, CONNECTED],
        [8, 6, CONNECTED],
    ];
    test_topological_sort(&edges2);
}
