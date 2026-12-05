use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

pub type ArrayElementTy = i64;

/*
    Nodes are named by the address of the element (as "%p" in the C version),
    which uniquely identifies each node in the dot file.
 */
fn print_one_node(dot_file: &mut impl Write, arr: &[ArrayElementTy], i: usize, root: i64) -> std::io::Result<()> {
    if i as i64 == root {
        writeln!(dot_file, "\"{:p}\" [label=\"[{}]={}\"] [color=red] ", &arr[i], i, arr[i])
    } else {
        writeln!(dot_file, "\"{:p}\" [label=\"[{}]={}\"] ", &arr[i], i, arr[i])
    }
}

/*
    Visualize the first n elements of arr as a complete binary tree:
    the children of node i are nodes (2*i + 1) and (2*i + 2).
 */
pub fn heap2dot(arr: &[ArrayElementTy], n: usize, root: i64, file_path: &str, graph_name: &str) {
    if let Ok(f) = File::create(file_path) {
        let mut dot_file = BufWriter::new(f);
        let _ = (|| -> std::io::Result<()> {
            writeln!(dot_file, "digraph {} {{", graph_name)?;

            for i in 0..n {
                let left_index = 2 * i + 1;
                let right_index = 2 * i + 2;

                print_one_node(&mut dot_file, arr, i, root)?;

                if left_index < n {
                    writeln!(dot_file, "\"{:p}\" -> {{\"{:p}\"}} [label=\"L\"]", &arr[i], &arr[left_index])?;
                }

                if right_index < n {
                    writeln!(dot_file, "\"{:p}\" -> {{\"{:p}\"}} [label=\"R\"]", &arr[i], &arr[right_index])?;
                }
            }

            writeln!(dot_file, "}}")?;
            dot_file.flush()
        })();
    }
}

pub fn heap_gen_one_image(graph_name: &str, file_name: &str, seq_no: i64, arr: &[ArrayElementTy], n: usize, root: i64) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    heap2dot(arr, n, root, &dot_file_name, graph_name);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);

    //println!("{}", command);

    // Execute the command in a child process (fork() + exec() on Linux), like system() in C
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}
