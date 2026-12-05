use std::fs::File;
use std::io::{self, Write};
use std::process::Command;

pub type ValueType = String;

// from '0' to 'z'
// (from 48  to  122)
const ALPHABET_SIZE: usize = 75;
const FIRST_CHAR: u8 = b'0';

pub struct TrieNode {
    // Test whether it represents the last char in a key?
    word_end: bool,
    // value for a key when wordEnd == true
    value: Option<ValueType>,
    // from '0' to 'z' in ASCII table
    kids: [Option<Box<TrieNode>>; ALPHABET_SIZE],
}

pub type Trie = Box<TrieNode>;

fn kid_index(ch: u8) -> usize {
    let i = ch as i32 - FIRST_CHAR as i32;
    assert!((0..ALPHABET_SIZE as i32).contains(&i));
    i as usize
}

/*
    Create a Trie node
 */
fn create_trie_node() -> Trie {
    Box::new(TrieNode { word_end: false, value: None, kids: std::array::from_fn(|_| None) })
}

/// Create a trie node, representing the special string prefix "", an empty string
pub fn create_trie() -> Trie {
    create_trie_node()
}

impl TrieNode {
    /*
        Insert
     */
    pub fn insert(&mut self, key: &str, value: &str) {
        let mut cur_node: &mut TrieNode = self;
        /*
            key ---> "ear"

            "ear" can be seen as:

                    "" + "e" + "a" + "r"

            We use four nodes to represent "ear" in a Trie.
         */
        for &ch in key.as_bytes() {
            let i = kid_index(ch);
            cur_node = cur_node.kids[i].get_or_insert_with(create_trie_node);
        }
        // the end of the string
        cur_node.word_end = true;
        cur_node.value = Some(value.to_string());
    }

    /*
       search_key() returns Some(value) when it finds the key in the Trie,
       and None when the key doesn't exist.
     */
    pub fn search_key(&self, key: &str) -> Option<&str> {
        let mut cur_node: &TrieNode = self;
        for &ch in key.as_bytes() {
            let i = kid_index(ch);
            match cur_node.kids[i].as_deref() {
                None => return None,
                Some(kid) => cur_node = kid,
            }
        }
        if cur_node.word_end {
            cur_node.value.as_deref()
        } else {
            None
        }
    }

    /*
       longest_prefix_match() returns Some(value) when it finds the longest prefix match in the Trie,
       and None when no prefix of the key exists.
     */
    pub fn longest_prefix_match(&self, key: &str) -> Option<&str> {
        let mut cur_node: &TrieNode = self;
        let mut value_found: Option<&str> = None;
        if self.word_end {
            value_found = self.value.as_deref();
        }
        // Try to find the longest prefix match
        for &ch in key.as_bytes() {
            let i = kid_index(ch);
            match cur_node.kids[i].as_deref() {
                None => break,
                Some(kid) => {
                    if kid.word_end {
                        value_found = kid.value.as_deref();
                    }
                    cur_node = kid;
                }
            }
        }
        value_found
    }

    //////////////////////////// Trie2Dot ////////////////////////////////////////

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.to_dot(&dot_file_name, graph_name);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux)
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }

    fn print_one_node(&self, dot: &mut impl Write, ch: char) -> io::Result<()> {
        let word_end_str = if self.word_end { "[color=red]" } else { "" };
        // the node's address is used as its unique name (like "%p" in C)
        writeln!(dot, "\"{:p}\" [label=\"{}\"] {}", self, ch, word_end_str)
    }

    fn print_trie_in_dot(&self, dot: &mut impl Write, is_root: bool) -> io::Result<()> {
        if is_root {
            self.print_one_node(dot, ' ')?;
        }
        for (i, kid) in self.kids.iter().enumerate() {
            if let Some(kid) = kid.as_deref() {
                kid.print_one_node(dot, (FIRST_CHAR + i as u8) as char)?;
                // Print one edge
                writeln!(dot, "\"{:p}\" -> {{\"{:p}\"}}", self, kid)?;
                kid.print_trie_in_dot(dot, false)?;
            }
        }
        Ok(())
    }

    /*
        digraph TrieInsert {
        "0x587a961a42a0" -> {"0x587a961a4390"}
        "0x587a961a4390" -> {"0x587a961a4480"}
        "0x587a961a4480" -> {"0x587a961a4570"}
        ...
        "0x587a961a4570" [label="r"] [color=red]
        }
     */
    pub fn to_dot(&self, file_path: &str, graph_name: &str) {
        let write = || -> io::Result<()> {
            let mut dot = io::BufWriter::new(File::create(file_path)?);
            writeln!(dot, "digraph {} {{", graph_name)?;
            self.print_trie_in_dot(&mut dot, true)?;
            writeln!(dot, "}}")?;
            dot.flush()
        };
        let _ = write();
    }
}
