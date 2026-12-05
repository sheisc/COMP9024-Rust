use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

pub type ArrayElementTy = i64;

const ROWS: i64 = 1;

////////////////////////////// Array2Dot (for visualizing the algorithm) ///////////////////////////////////////
/*
    For the n elements arr[0],  ...,  arr[n-1]:

    Highlight the elements arr[left], arr[left+1], ..., arr[right]

    Highlight a special element arr[index]
 */
fn print_html_table(
    dot_file: &mut impl Write,
    arr: &[ArrayElementTy],
    left: i64,
    right: i64,
    index: i64,
) -> std::io::Result<()> {
    writeln!(
        dot_file,
        "<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> "
    )?;
    for _r in 0..ROWS {
        writeln!(dot_file, "<tr> ")?;
        for (c, &val) in arr.iter().enumerate() {
            let c = c as i64;
            let color = if c == index {
                "green"
            } else if c >= left && c <= right {
                "yellow"
            } else {
                "white"
            };
            writeln!(
                dot_file,
                "<td width=\"80\" height=\"80\" bgcolor=\"{}\">[{}]={}</td> ",
                color, c, val
            )?;
        }
        writeln!(dot_file, "</tr> ")?;
    }
    writeln!(dot_file, "</table> ")?;
    Ok(())
}

/*
    Dot Files
 */
pub fn array2dot(
    file_path: &str,
    graph_name: &str,
    arr: &[ArrayElementTy],
    left: i64,
    right: i64,
    index: i64,
) {
    // Silently ignore failures to open the file (same as the C version's `if (dotFile)`)
    if let Ok(f) = File::create(file_path) {
        let mut dot_file = BufWriter::new(f);
        let _ = (|| -> std::io::Result<()> {
            writeln!(dot_file, "digraph {} {{ ", graph_name)?;
            writeln!(dot_file, "Array [shape=none, margin=0, label=< ")?;
            print_html_table(&mut dot_file, arr, left, right, index)?;
            writeln!(dot_file, "  >]; ")?;
            writeln!(dot_file, "}} ")?;
            dot_file.flush()
        })();
    }
}

/*
    Generate "<fileName>_<seqNo>.dot" and convert it into "<fileName>_<seqNo>.png" via graphviz `dot`.
 */
pub fn array_gen_one_image(
    graph_name: &str,
    file_name: &str,
    seq_no: i64,
    arr: &[ArrayElementTy],
    left: i64,
    right: i64,
    index: i64,
) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    array2dot(&dot_file_name, graph_name, arr, left, right, index);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);

    //println!("{}", command);

    // Execute the command in a child process (fork() + exec() on Linux), like system() in C
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}
