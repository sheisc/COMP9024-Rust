use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::red_black_tree::{NodeColor, NodeId, RBTree};

/// The C version uses the node's address ("%p") as its name in the dot file.
/// Here a pseudo address is derived from the node's arena index.
fn node_addr(id: NodeId) -> String {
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

fn print_rb_tree_in_dot(out: &mut impl Write, tree: &RBTree, root: Option<NodeId>, hidden_node_id: &mut i64) -> std::io::Result<()> {
    if let Some(id) = root {
        let n = tree.node(id);
        let color = if n.color == NodeColor::Red { "orangered" } else { "grey" };
        writeln!(out, "\"{}\" [color={}] [style=filled] [label=\"{}_H={}\"] ", node_addr(id), color, n.k, tree.black_height(Some(id)))?;
        if n.left.is_none() && n.right.is_none() {
            return Ok(());
        }
        if let Some(l) = n.left {
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"L\"]", node_addr(id), node_addr(l))?;
        } else {
            *hidden_node_id += 1;
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"L\"] [style=invis]", node_addr(id), hidden_addr(*hidden_node_id))?;
            writeln!(out, "\"{}\" [style=invis]", hidden_addr(*hidden_node_id))?;
        }
        if let Some(r) = n.right {
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"R\"]", node_addr(id), node_addr(r))?;
        } else {
            *hidden_node_id += 1;
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"R\"] [style=invis]", node_addr(id), hidden_addr(*hidden_node_id))?;
            writeln!(out, "\"{}\" [style=invis]", hidden_addr(*hidden_node_id))?;
        }
        print_rb_tree_in_dot(out, tree, n.left, hidden_node_id)?;
        print_rb_tree_in_dot(out, tree, n.right, hidden_node_id)?;
    }
    Ok(())
}

/*
    Convert a red-black tree to a dot file
 */
pub fn red_black_tree2dot(tree: &RBTree, file_path: &str, graph_name: &str, _display_visited: bool) {
    let mut hidden_node_id = 0;
    if let Ok(f) = File::create(file_path) {
        let mut out = BufWriter::new(f);
        let _ = writeln!(out, "digraph {} {{", graph_name)
            .and_then(|_| print_rb_tree_in_dot(&mut out, tree, tree.root(), &mut hidden_node_id))
            .and_then(|_| writeln!(out, "}}"))
            .and_then(|_| out.flush());
    }
}

pub fn rb_tree_gen_one_image(tree: &RBTree, graph_name: &str, file_name: &str, seq_no: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    red_black_tree2dot(tree, &dot_file_name, graph_name, true);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux)
    system(&command);
}
