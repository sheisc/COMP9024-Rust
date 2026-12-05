use std::fs::File;
use std::io::{BufWriter, Write};

use crate::btree::BTreeNode;
use crate::queue::Queue;
use crate::rb_tree2dot::system;

pub fn btree_gen_one_image(root: Option<&BTreeNode>, graph_name: &str, file_name: &str, seq_no: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    btree2dot(root, &dot_file_name, graph_name, true);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux)
    system(&command);
}

/*
    Convert a B-tree (2-3-4 tree) to a dot file
 */
pub fn btree2dot(root: Option<&BTreeNode>, file_path: &str, graph_name: &str, _display_visited: bool) {
    if let Ok(f) = File::create(file_path) {
        let mut out = BufWriter::new(f);
        let _ = write_dot(&mut out, root, graph_name);
    }
}

fn write_dot(out: &mut impl Write, root: Option<&BTreeNode>, graph_name: &str) -> std::io::Result<()> {
    let edge_connector_str = "->";
    writeln!(out, "digraph {} {{", graph_name)?;
    let mut queue: Queue<&BTreeNode> = Queue::new();
    if let Some(root) = root {
        queue.enqueue(root);
        while !queue.is_empty() {
            let cur = queue.dequeue();
            let nc = cur.number_of_children();
            let node_name = cur.node_name();
            for child in cur.children[..nc].iter().flatten() {
                writeln!(out, "\"{}\" {} {{\"{}\"}} ", node_name, edge_connector_str, child.node_name())?;
                queue.enqueue(child);
            }
            // (The C version tests root->visited here.)
            let visited_shape = if root.visited { "[shape=box]" } else { "" };
            writeln!(out, "\"{}\" {}", node_name, visited_shape)?;
        }
    }
    writeln!(out, "}}")?;
    out.flush()
}
