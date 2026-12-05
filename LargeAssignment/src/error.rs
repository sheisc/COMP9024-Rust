//! Diagnostic messages.

use crate::lex::SccIoFileInfo;
use std::io::Write;

/*
    Generate diagnostic messages as follows and terminate scc:

    Reported by (src/stmt.rs, 341):   ";" expected in the input file (stdin, 8).

    Reported by (src/stmt.rs, 341):   ";" expected in the input file (tests/Demo.scc, 8).

    The message is passed as raw bytes, so that a non-UTF-8 input character can
    be echoed back unchanged (as the C version does with '%c').
 */
pub fn error(info: &SccIoFileInfo, scc_file: &str, scc_line: u32, msg: &[u8]) -> ! {
    let mut err = std::io::stderr().lock();
    let _ = write!(err, "Reported by ({}, {}):   ", scc_file, scc_line);
    let _ = err.write_all(msg);
    if info.cur_line > 0 {
        let _ = writeln!(
            err,
            " in the input file ({}, {}).",
            info.input_file_name, info.cur_line
        );
    }
    let _ = err.flush();
    std::process::exit(-1);
}
