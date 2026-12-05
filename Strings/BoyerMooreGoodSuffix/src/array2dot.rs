//! Array2Dot (for visualizing the algorithm)
use std::fs::File;
use std::io::{self, Write};
use std::process::Command;

fn print_html_table(
    dot: &mut impl Write,
    shift_table: &[i64],
    longest_bp: &[i64],
    pattern: &[u8],
    text: &[u8],
    index_pat: i64,
    start_txt: i64,
) -> io::Result<()> {
    let m = pattern.len() as i64;
    let n = text.len() as i64;
    writeln!(dot, "<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> ")?;

    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">m={}, n={}</td> ", m, n)?;
    writeln!(dot, "</tr> ")?;

    // text
    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">index i</td> ")?;
    for i in 0..n {
        writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">{}</td> ", i)?;
    }
    writeln!(dot, "</tr> ")?;

    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">text[i+j]</td> ")?;
    for i in 0..n {
        let c = text[i as usize] as char;
        let color = if index_pat < 0 {
            if i < start_txt || i >= start_txt + m { "white" } else { "yellow" }
        } else if i < start_txt + index_pat || i >= start_txt + m {
            "white"
        } else if i == start_txt + index_pat {
            "green"
        } else {
            "yellow"
        };
        writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"{}\">{}</td> ", color, c)?;
    }
    writeln!(dot, "</tr> ")?;

    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">i={}, j={}</td> ", start_txt, index_pat)?;
    writeln!(dot, "</tr> ")?;

    // pattern
    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">pattern[j]</td> ")?;
    let mut i = 0;
    while i < n {
        if i < start_txt {
            writeln!(dot, "<td border=\"0\" width=\"30\" height=\"30\" bgcolor=\"white\"> </td> ")?;
            i += 1;
        } else {
            for j in 0..m {
                let color = if j < index_pat {
                    "white"
                } else if j == index_pat {
                    "green"
                } else {
                    "yellow"
                };
                writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"{}\">{}</td> ", color, pattern[j as usize] as char)?;
            }
            break;
        }
    }
    writeln!(dot, "</tr> ")?;

    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">index j</td> ")?;
    for i in 0..n {
        if i < start_txt || i >= start_txt + m {
            writeln!(dot, "<td border=\"0\" width=\"30\" height=\"30\" bgcolor=\"white\"> </td> ")?;
        } else {
            writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">{}</td> ", i - start_txt)?;
        }
    }
    writeln!(dot, "</tr> ")?;

    // A row of gray cells, preceded by blank cells up to column start_txt
    let gray_row = |dot: &mut dyn Write, title: &str, vals: &mut dyn Iterator<Item = i64>| -> io::Result<()> {
        writeln!(dot, "<tr> ")?;
        writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"gray\">{}</td> ", title)?;
        if n > 0 {
            for _ in 0..start_txt.min(n) {
                writeln!(dot, "<td border=\"0\" width=\"30\" height=\"30\" bgcolor=\"white\"> </td> ")?;
            }
            if start_txt < n {
                for v in vals {
                    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"gray\"> {} </td> ", v)?;
                }
            }
        }
        writeln!(dot, "</tr> ")
    };
    // shiftTable
    gray_row(dot, "shiftTable[]", &mut shift_table[..=pattern.len()].iter().copied())?;
    gray_row(dot, "index", &mut (0..=m))?;
    // longestBP
    gray_row(dot, "longestBP[]", &mut longest_bp[..pattern.len()].iter().copied())?;

    writeln!(dot, "</table> ")?;
    Ok(())
}

/// Dot Files
pub fn array2dot(
    file_path: &str,
    graph_name: &str,
    shift_table: &[i64],
    longest_bp: &[i64],
    pattern: &[u8],
    text: &[u8],
    index_pat: i64,
    start_txt: i64,
) {
    let write = || -> io::Result<()> {
        let mut dot = io::BufWriter::new(File::create(file_path)?);
        writeln!(dot, "digraph {} {{ ", graph_name)?;
        writeln!(dot, "Array [shape=none, margin=0, label=< ")?;
        print_html_table(&mut dot, shift_table, longest_bp, pattern, text, index_pat, start_txt)?;
        writeln!(dot, "  >]; ")?;
        writeln!(dot, "}} ")?;
        dot.flush()
    };
    // Like the C version, silently ignore a failure to open the file.
    let _ = write();
}

#[allow(clippy::too_many_arguments)]
pub fn array_gen_one_image(
    graph_name: &str,
    file_name: &str,
    seq_no: i64,
    shift_table: &[i64],
    longest_bp: &[i64],
    pattern: &[u8],
    text: &[u8],
    index_pat: i64,
    start_txt: i64,
) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    array2dot(&dot_file_name, graph_name, shift_table, longest_bp, pattern, text, index_pat, start_txt);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux), like system() in C
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}
