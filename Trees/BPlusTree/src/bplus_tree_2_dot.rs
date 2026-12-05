use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::bplus_tree::{BPlusTree, BPlusTreeNode, NodeId, Slot, UNUSED_SLOT_KEY_VALUE};

const BPLUS_TREE_NODE_NAME_LEN: usize = 2048;

pub fn bplus_tree_gen_one_image(tree: &BPlusTree, graph_name: &str, file_name: &str, seq_no: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    bplus_tree_2_dot(tree, &dot_file_name, graph_name, true);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);

    //println!("{}", command);

    // Execute the command in a child process (like system() in C: fork() + exec() on Linux)
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}

// A unique name of a node in the dot file (its address, like "%p" in C)
fn node_id(node: &BPlusTreeNode) -> String {
    format!("{:p}", node as *const BPlusTreeNode)
}

fn get_bplus_tree_node_name(node: &BPlusTreeNode) -> String {
    let mut name = String::new();
    let last_index = if node.is_leaf { node.nk } else { node.nk - 1 };
    for i in 0..=last_index {
        let k = node.keys[i as usize];
        if k == UNUSED_SLOT_KEY_VALUE {
            continue;
        }
        if i != last_index {
            name.push_str(&format!("{}_", k));
        } else {
            name.push_str(&format!("{}", k));
        }
        if name.len() >= BPLUS_TREE_NODE_NAME_LEN - 1 {
            name.truncate(BPLUS_TREE_NODE_NAME_LEN - 1);
            break;
        }
    }
    name
}

fn print_leaf_node(dot_file: &mut impl Write, node: &BPlusTreeNode) -> std::io::Result<()> {
    write!(dot_file, "\"{}\" [shape=box] [label=< ", node_id(node))?;

    writeln!(dot_file, "<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> ")?;

    writeln!(dot_file, "<tr> ")?;
    writeln!(dot_file, "<td width=\"30\" height=\"30\" bgcolor=\"white\"> key </td> ")?;
    for i in 0..=node.nk {
        let k = node.keys[i as usize];
        let color = if i == node.nk {
            if node.next.is_some() {
                "green"
            } else {
                "orange"
            }
        } else {
            "white"
        };
        writeln!(dot_file, "<td width=\"30\" height=\"30\" bgcolor=\"{}\"> {} </td> ", color, k)?;
    }
    writeln!(dot_file, "</tr> ")?;

    writeln!(dot_file, "<tr> ")?;
    writeln!(dot_file, "<td width=\"30\" height=\"30\" bgcolor=\"white\"> value </td> ")?;
    for i in 0..=node.nk {
        let v = node.slots[i as usize].as_value();
        let color = if i == node.nk {
            if node.next.is_some() {
                "green"
            } else {
                "orange"
            }
        } else {
            "gray"
        };
        writeln!(dot_file, "<td width=\"30\" height=\"30\" bgcolor=\"{}\"> {} </td> ", color, v)?;
    }
    writeln!(dot_file, "</tr> ")?;
    writeln!(dot_file, "</table> ")?;
    writeln!(dot_file, ">]")
}

fn print_bplus_tree_node_in_dot(dot_file: &mut impl Write, tree: &BPlusTree, id: Option<NodeId>) -> std::io::Result<()> {
    if let Some(id) = id {
        let node = tree.node(id);
        // edges
        for i in 0..=node.nk {
            if !node.is_leaf {
                if let Slot::Child(c) = node.slots[i as usize] {
                    writeln!(dot_file, "\"{}\" -> {{\"{}\"}} ", node_id(node), node_id(tree.node(c)))?;
                    print_bplus_tree_node_in_dot(dot_file, tree, Some(c))?;
                }
            }
        }
        // node
        if node.is_leaf {
            print_leaf_node(dot_file, node)?;
        } else {
            writeln!(dot_file, "\"{}\" [label=\"{}\"]", node_id(node), get_bplus_tree_node_name(node))?;
        }
    }
    Ok(())
}

/*
   Convert a BPlusTree to a dot file
 */
pub fn bplus_tree_2_dot(tree: &BPlusTree, file_path: &str, graph_name: &str, _display_visited: bool) {
    if let Ok(f) = File::create(file_path) {
        let mut w = BufWriter::new(f);
        let _ = (|| -> std::io::Result<()> {
            writeln!(w, "digraph {} {{", graph_name)?;
            print_bplus_tree_node_in_dot(&mut w, tree, tree.root)?;
            writeln!(w, "}}")?;
            w.flush()
        })();
    }
}
