mod graph;
#[allow(dead_code)] // used by the Q1-Q5 exercise (non_recursive_dfs)
mod stack;

use graph::{Graph, CONNECTED};
use std::process::Command;

const NUM_OF_NODES: i64 = 8;

// Run a shell command, like system() in C
fn system(cmd: &str) {
    let _ = Command::new("sh").arg("-c").arg(cmd).status();
}

fn main() {
    // Create a directed graph with 8 nodes
    let mut graph = Graph::new(NUM_OF_NODES, true);

    //let node_names = ["A", "B", "C", "D", "E", "F", "G", "H"];
    let node_names = ["0", "1", "2", "3", "4", "5", "6", "7"];

    // Add nodes
    for u in 0..NUM_OF_NODES {
        graph.add_node(u, node_names[u as usize]);
    }
    // edges: source node id, target node id, value of the edge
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
    system("mkdir -p images");
    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    let u = 3;

    println!("RecursiveDFS() starting from node {}:\n", u);
    graph.recursive_dfs(u);

    println!("\n\nNonRecursiveDFS() starting from node {}:", u);
    println!(
        "After completing the code in Q1-Q5 (graph.rs), please also uncomment line {} in {}:\n",
        line!() + 3,
        file!()
    );
    //graph.non_recursive_dfs(u);
}
