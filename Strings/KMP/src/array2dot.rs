//! Array2Dot (for visualizing the algorithm)
use std::fs::File;
use std::io::{self, Write};
use std::process::Command;

fn print_html_table(
    dot: &mut impl Write,
    lpps_arr: &[i64],
    pattern: &[u8],
    text: &[u8],
    index_pat: i64,
    index_txt: i64,
) -> io::Result<()> {
    let m = pattern.len() as i64;
    let n = text.len() as i64;
    writeln!(dot, "<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> ")?;

    let start_txt = index_txt - index_pat;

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
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">text[{}]</td> ", index_txt)?;
    for i in 0..n {
        let color = if i >= start_txt && i < index_txt {
            "yellow"
        } else if i == index_txt && index_pat != m {
            "green"
        } else {
            "white"
        };
        writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"{}\">{}</td> ", color, text[i as usize] as char)?;
    }
    writeln!(dot, "</tr> ")?;

    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">i={}, j={}</td> ", index_txt, index_pat)?;
    writeln!(dot, "</tr> ")?;

    // pattern
    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">pattern[{}]</td> ", index_pat)?;

    let len = if start_txt + m > n { start_txt + m } else { n };

    for i in 0..len {
        if i < start_txt || i - start_txt >= m {
            writeln!(dot, "<td border=\"0\" width=\"30\" height=\"30\" bgcolor=\"white\"> </td> ")?;
        } else {
            let color = if i < index_txt {
                "yellow"
            } else if i == index_txt {
                "green"
            } else {
                "white"
            };
            writeln!(
                dot,
                "<td width=\"30\" height=\"30\" bgcolor=\"{}\">{}</td> ",
                color,
                pattern[(i - start_txt) as usize] as char
            )?;
        }
    }
    writeln!(dot, "</tr> ")?;

    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">index j</td> ")?;
    for i in 0..len {
        if i < start_txt || i >= start_txt + m {
            writeln!(dot, "<td border=\"0\" width=\"30\" height=\"30\" bgcolor=\"white\"> </td> ")?;
        } else {
            writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"white\">{}</td> ", i - start_txt)?;
        }
    }
    writeln!(dot, "</tr> ")?;

    // lppsArr
    writeln!(dot, "<tr> ")?;
    writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"gray\"> lppsArr </td> ")?;
    for i in 0..len {
        if i < start_txt {
            writeln!(dot, "<td border=\"0\" width=\"30\" height=\"30\" bgcolor=\"white\"> </td> ")?;
        } else if i - start_txt < m {
            writeln!(dot, "<td width=\"30\" height=\"30\" bgcolor=\"gray\">{}</td> ", lpps_arr[(i - start_txt) as usize])?;
        } else {
            writeln!(dot, "<td  border=\"0\"  width=\"30\" height=\"30\" bgcolor=\"white\"> </td> ")?;
        }
    }

    writeln!(dot, "</tr> ")?;

    writeln!(dot, "</table> ")?;
    Ok(())
}

/// Dot Files
pub fn array2dot(
    file_path: &str,
    graph_name: &str,
    lpps_arr: &[i64],
    pattern: &[u8],
    text: &[u8],
    index_pat: i64,
    index_txt: i64,
) {
    let write = || -> io::Result<()> {
        let mut dot = io::BufWriter::new(File::create(file_path)?);
        writeln!(dot, "digraph {} {{ ", graph_name)?;
        writeln!(dot, "Array [shape=none, margin=0, label=< ")?;
        print_html_table(&mut dot, lpps_arr, pattern, text, index_pat, index_txt)?;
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
    lpps_arr: &[i64],
    pattern: &[u8],
    text: &[u8],
    index_pat: i64,
    index_txt: i64,
) {
    let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
    let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

    array2dot(&dot_file_name, graph_name, lpps_arr, pattern, text, index_pat, index_txt);

    let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
    // Execute the command in a child process (fork() + exec() on Linux), like system() in C
    let _ = Command::new("sh").arg("-c").arg(&command).status();
}
