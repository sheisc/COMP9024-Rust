use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::splay_tree::{SplayTreeNode, SplayTreeNodePtr};

/////////////////////////////// SplayTree2Dot ///////////////////////////////////////////

/// Run a shell command, like system() in C.
pub fn system(command: &str) {
    let _ = Command::new("sh").arg("-c").arg(command).status();
}

/// The node's heap address, as printed by "%p" in C.
fn addr(node: &SplayTreeNode) -> String {
    format!("{:p}", node as *const SplayTreeNode)
}

/// Hidden (invisible) nodes are printed as "%p" of a small integer in the C version.
fn hidden_addr(id: i64) -> String {
    format!("0x{:x}", id)
}

fn print_splay_tree_in_dot(out: &mut impl Write, root: &SplayTreeNodePtr, hidden_node_id: &mut i64) -> std::io::Result<()> {
    if let Some(r) = root {
        // node
        writeln!(out, "\"{}\"  [label=\"{}\"] ", addr(r), r.k)?;

        if r.left.is_none() && r.right.is_none() {
            return Ok(());
        }
        // left edge
        if let Some(l) = &r.left {
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"L\"]", addr(r), addr(l))?;
        } else {
            *hidden_node_id += 1;
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"L\"] [style=invis]", addr(r), hidden_addr(*hidden_node_id))?;
            writeln!(out, "\"{}\" [style=invis]", hidden_addr(*hidden_node_id))?;
        }
        // right edge
        if let Some(rt) = &r.right {
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"R\"]", addr(r), addr(rt))?;
        } else {
            *hidden_node_id += 1;
            writeln!(out, "\"{}\" -> {{\"{}\"}} [label=\"R\"] [style=invis]", addr(r), hidden_addr(*hidden_node_id))?;
            writeln!(out, "\"{}\" [style=invis]", hidden_addr(*hidden_node_id))?;
        }

        print_splay_tree_in_dot(out, &r.left, hidden_node_id)?;
        print_splay_tree_in_dot(out, &r.right, hidden_node_id)?;
    }
    Ok(())
}

/*
    Convert a splay tree to a dot file
 */
pub fn splay_tree2dot(root: &SplayTreeNodePtr, file_path: &str, graph_name: &str, _display_visited: bool, comment: &str) {
    let mut hidden_node_id = 0;
    if let Ok(f) = File::create(file_path) {
        let mut out = BufWriter::new(f);
        let _ = writeln!(out, "digraph {} {{", graph_name)
            .and_then(|_| print_splay_tree_in_dot(&mut out, root, &mut hidden_node_id))
            .and_then(|_| write!(out, "\nlabel=\"\n\n{}\"\n", comment))
            .and_then(|_| writeln!(out, "}}"))
            .and_then(|_| out.flush());
    }
}

pub fn splay_tree_gen_one_image(root: &SplayTreeNodePtr, graph_name: &str, file_name: &str, seq_no: i64, comment: &str) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    splay_tree2dot(root, &dot_file_name, graph_name, true, comment);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux)
    system(&command);
}
