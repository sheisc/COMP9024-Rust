use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::queue::Queue;
use crate::red_black_tree::{NodeColor, NodeId, RBTree};

/// The C version uses the node's address ("%p") as its name in the dot file.
/// Here a pseudo address is derived from the node's arena index.
pub fn node_addr(id: NodeId) -> String {
    format!("0x{:x}", 0x5555_0000_0000u64 + (id as u64) * 0x30)
}

/// Hidden (invisible) nodes are printed as "%p" of a small integer in the C version.
fn hidden_addr(id: i64) -> String {
    format!("0x{:x}", id)
}

/// Run a shell command, like system() in C.
pub fn system(command: &str) {
    let _ = Command::new("sh").arg("-c").arg(command).status();
}

pub fn rb_tree_gen_one_image(tree: &RBTree, graph_name: &str, file_name: &str, seq_no: i64, comment: &str, node_key: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    red_black_tree2dot(tree, &dot_file_name, graph_name, true, comment, node_key);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux)
    system(&command);
}

fn display_visited(out: &mut impl Write, tree: &RBTree, root: Option<NodeId>) -> std::io::Result<()> {
    if let Some(id) = root {
        let n = tree.node(id);
        let visited_shape = if n.visited { "[shape=box]" } else { "" };
        if n.color == NodeColor::Red {
            writeln!(out, "\"{}\" [label=\"{}\"] [color=orangered] [style=filled] {}", node_addr(id), n.value.num_val, visited_shape)?;
        } else {
            writeln!(out, "\"{}\" [label=\"{}\"] [color=grey] [style=filled] {}", node_addr(id), n.value.num_val, visited_shape)?;
        }
        display_visited(out, tree, n.left)?;
        display_visited(out, tree, n.right)?;
    }
    Ok(())
}

/*
    Convert a red-black tree to a dot file
 */
pub fn red_black_tree2dot(tree: &RBTree, file_path: &str, graph_name: &str, _display_visited: bool, comment: &str, node_key: i64) {
    if let Ok(f) = File::create(file_path) {
        let mut out = BufWriter::new(f);
        let _ = write_dot(&mut out, tree, graph_name, comment, node_key);
    }
}

fn write_dot(out: &mut impl Write, tree: &RBTree, graph_name: &str, comment: &str, node_key: i64) -> std::io::Result<()> {
    let mut hidden_node_id: i64 = 0;
    writeln!(out, "digraph {} {{", graph_name)?;
    let mut queue = Queue::new();
    if let Some(root) = tree.root {
        queue.enqueue(root);
        while !queue.is_empty() {
            let cur = queue.dequeue();
            let n = tree.node(cur);
            if n.left.is_none() && n.right.is_none() {
                continue;
            }
            // edges
            if let Some(l) = n.left {
                writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"L\"]", node_addr(cur), node_addr(l))?;
                queue.enqueue(l);
            } else {
                hidden_node_id += 1;
                writeln!(out, "\"{}\" -> {{\"{}\"}}  [label=\"L\"] [style=invis]", node_addr(cur), hidden_addr(hidden_node_id))?;
                writeln!(out, "\"{}\" [style=invis]", hidden_addr(hidden_node_id))?;
            }
            if let Some(r) = n.right {
                writeln!(out, "\"{}\" -> {{\"{}\"}}  [label=\"R\"]", node_addr(cur), node_addr(r))?;
                queue.enqueue(r);
            } else {
                hidden_node_id += 1;
                writeln!(out, "\"{}\" -> {{\"{}\"}}  [label=\"R\"] [style=invis]", node_addr(cur), hidden_addr(hidden_node_id))?;
                writeln!(out, "\"{}\" [style=invis]", hidden_addr(hidden_node_id))?;
            }
        }
    }
    // nodes
    display_visited(out, tree, tree.root)?;
    write!(out, "\nlabel=\"\n\n{}: node {}\"\n", comment, node_key)?;
    writeln!(out, "}}")?;
    out.flush()
}
