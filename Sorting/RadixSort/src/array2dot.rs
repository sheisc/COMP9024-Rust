use crate::radix_sort::{RadixInfo, DEFAULT_RADIX};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

pub type ArrayElementTy = i64;

////////////////////////////// Array2Dot (for visualizing the algorithm) ///////////////////////////////////////

fn print_html_table(dot_file: &mut impl Write, radix_info: &RadixInfo) -> std::io::Result<()> {
    writeln!(
        dot_file,
        "<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> "
    )?;
    for r in 0..DEFAULT_RADIX {
        writeln!(dot_file, "<tr> ")?;
        // radix
        writeln!(dot_file, "<td width=\"50\" height=\"50\" bgcolor=\"green\">r={}</td> ", r)?;
        // put elements with the same radix in the same row
        let bucket = &radix_info.arr[r];
        for x in &bucket.elements[..bucket.count] {
            writeln!(dot_file, "<td width=\"50\" height=\"50\" bgcolor=\"white\">{}</td> ", x)?;
        }
        writeln!(dot_file, "</tr> ")?;
    }
    writeln!(dot_file, "</table> ")?;
    Ok(())
}

/*
    Dot Files
 */
pub fn array2dot(file_path: &str, graph_name: &str, radix_info: &RadixInfo) {
    if let Ok(f) = File::create(file_path) {
        let mut dot_file = BufWriter::new(f);
        let _ = (|| -> std::io::Result<()> {
            writeln!(dot_file, "digraph {} {{ ", graph_name)?;
            writeln!(dot_file, "Array [shape=none, margin=0, label=< ")?;
            print_html_table(&mut dot_file, radix_info)?;
            writeln!(dot_file, "  >]; ")?;
            writeln!(dot_file, "}} ")?;
            dot_file.flush()
        })();
    }
}

pub fn array_gen_one_image(graph_name: &str, file_name: &str, seq_no: i64, radix_info: &RadixInfo) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    array2dot(&dot_file_name, graph_name, radix_info);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);

    //println!("{}", command);

    // Execute the command in a child process (fork() + exec() on Linux), like system() in C
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}
