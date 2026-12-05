use std::fmt::Write as _;
use std::fs;
use std::process::Command;

use crate::knapsack::KnapsackInfo;

////////////////////////////// Knapsack2Dot (for visualizing the algorithm) ///////////////////////////////////////
fn is_in_choice_dag(k: &KnapsackInfo, row: i64, col: i64) -> bool {
    k.visited(row, col)
}

fn print_html_table(dot: &mut String, k: &KnapsackInfo) {
    let td = "<td width=\"30\" height=\"30\" bgcolor=";
    dot.push_str("<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> \n");

    dot.push_str("<tr> \n");
    let _ = writeln!(dot, "{td}\"white\">weights</td> ");
    let _ = writeln!(dot, "{td}\"white\">values</td> ");
    let _ = writeln!(dot, "{td}\"white\">items/capacity</td> ");
    for j in 0..=k.capacity {
        let _ = writeln!(dot, "{td}\"gray\">{j}</td> ");
    }
    dot.push_str("</tr> \n");

    for i in 0..=k.num_of_items {
        dot.push_str("<tr> \n");
        if i != 0 {
            let _ = writeln!(dot, "{td}\"white\">{}</td> ", k.item_weight(i));
            let _ = writeln!(dot, "{td}\"white\">{}</td> ", k.item_value(i));
            let _ = writeln!(dot, "{td}\"gray\">{i}</td> ");
        } else {
            let _ = writeln!(dot, "{td}\"white\"> </td> ");
            let _ = writeln!(dot, "{td}\"white\"> </td> ");
            let _ = writeln!(dot, "{td}\"gray\"> 0 </td> ");
        }
        for j in 0..=k.capacity {
            let color = if is_in_choice_dag(k, i, j) { "green" } else { "white" };
            let _ = writeln!(dot, "{td}\"{color}\">{}</td> ", k.dp(i, j));
        }
        dot.push_str("</tr> \n");
    }

    dot.push_str("</table> \n");
}

fn print_choice_dag_in_dot(dot: &mut String, k: &mut KnapsackInfo, row: i64, col: i64) {
    if k.visited(row, col) {
        return;
    }
    k.set_visited(row, col, true);
    if row == 0 {
        // leaf node
        return;
    }
    if col < k.item_weight(row) {
        // Add edge (row, col) --> (row - 1, col)
        if k.dp(row - 1, col) > 0 {
            let _ = writeln!(dot, "\"({},{})\" -> {{\"({},{})\"}} ", row, col, row - 1, col);
        }
    } else {
        let w = col - k.item_weight(row);
        let included = k.item_value(row) + k.dp(row - 1, w);
        let excluded = k.dp(row - 1, col);
        // Add edge (row, col) --> (row - 1, w)
        if included >= excluded && included > 0 {
            let _ = writeln!(dot, "\"({},{})\" -> {{\"({},{})\"}} [label=\"{}\"]", row, col, row - 1, w, k.item_value(row));
            print_choice_dag_in_dot(dot, k, row - 1, w);
        }
        // Add edge (row, col) --> (row - 1, col)
        if included <= excluded && excluded > 0 {
            let _ = writeln!(dot, "\"({},{})\" -> {{\"({},{})\"}} ", row, col, row - 1, col);
            print_choice_dag_in_dot(dot, k, row - 1, col);
        }
    }
}

/*
    Dot Files
 */
pub fn knapsack2dot(file_path: &str, graph_name: &str, k: &mut KnapsackInfo, row: i64, col: i64) {
    let mut dot = String::new();
    let _ = writeln!(dot, "digraph {graph_name} {{ ");

    // dag
    dot.push_str("rankdir=\"LR\"\n");
    k.visited.iter_mut().for_each(|v| *v = false);
    print_choice_dag_in_dot(&mut dot, k, row, col);

    // table
    dot.push_str("Array [shape=none, margin=0, label=< \n");
    print_html_table(&mut dot, k);
    dot.push_str("  >]; \n");

    dot.push_str("} \n");
    // As in the C version, silently ignore failures to create the file
    let _ = fs::write(file_path, dot);
}

pub fn knapsack_gen_one_image(graph_name: &str, file_name: &str, seq_no: i64, k: &mut KnapsackInfo, n: i64, capacity: i64) {
    let dot_file_name = format!("{file_name}_{seq_no:04}.dot");
    let png_file_name = format!("{file_name}_{seq_no:04}.png");

    knapsack2dot(&dot_file_name, graph_name, k, n, capacity);

    let command = format!("dot -T png {dot_file_name} -o {png_file_name}");
    // Execute the command in a child process (fork() + exec() on Linux), like system() in C
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}
