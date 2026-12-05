use std::fs::File;
use std::io::{self, Write};
use std::process::Command;

// ASCII table
const SIZE_OF_ALPHABET: usize = 256;

// the charValue of an internal node
const INTERNAL_NODE_CHARVAL: i64 = SIZE_OF_ALPHABET as i64 + 1;

// when the text is "aaaa", only one kind of character
const SPECIAL_CASE_ENCODED_CHAR: u8 = b'0';

#[derive(Clone, Copy, Default)]
struct NodeValue {
    frequency: i64,
    char_value: i64,
}

/// A node of the Huffman tree.
/// Children are referred to by their index in HuffmanInfo::nodes (instead of C pointers).
#[derive(Clone, Copy, Default)]
struct BiTreeNode {
    value: NodeValue,
    // left subtree
    left_child: Option<usize>,
    // right subtree
    right_child: Option<usize>,
    // whether this node has been visited
    #[allow(dead_code)]
    visited: bool,
    // Whether it is a root node
    is_root: bool,
}

pub struct HuffmanInfo {
    /*
        Huffman tree is a full binary tree, with (numOfLeaves + numOfInternalNodes) nodes

        nodes is an array of binary tree nodes.
     */
    nodes: Vec<BiTreeNode>,
    // the number of leaves
    num_of_leaves: usize,
    // the number of internal nodes
    num_of_internal_nodes: usize,
    // current number of nodes, for visualizing the algorithm
    n: usize,
    /*
        For a character with the value charVal,

        convertTable[charVal] is its string representation in Huffman encoding.
     */
    convert_table: Vec<String>,
    // for visualizing the algorithm (static variables in the C version)
    img_count: i64,
    hidden_node_id: u64,
}

fn init_binary_tree_node(
    nodes: &mut [BiTreeNode],
    idx: usize,
    char_value: i64,
    frequency: i64,
    left: Option<usize>,
    right: Option<usize>,
) {
    nodes[idx] = BiTreeNode {
        value: NodeValue { frequency, char_value },
        left_child: left,
        right_child: right,
        // for visualizing the algorithm
        visited: false,
        is_root: true,
    };
    if let Some(l) = left {
        nodes[l].is_root = false;
    }
    if let Some(r) = right {
        nodes[r].is_root = false;
    }
}

/*
    There are n elements in nodes[0 .. n-1],
    the first numOfSorted elements nodes[0 .. numOfSorted-1] are sorted.
 */
fn insertion_sort(nodes: &mut [BiTreeNode], num_of_sorted: usize, n: usize) {
    for i in num_of_sorted..n {
        let node = nodes[i];
        let mut j = i as i64 - 1;
        while j >= 0 && nodes[j as usize].value.frequency > node.value.frequency {
            nodes[(j + 1) as usize] = nodes[j as usize];
            j -= 1;
        }
        nodes[(j + 1) as usize] = node;
    }
}

impl HuffmanInfo {
    fn get_huffman_tree(&self) -> usize {
        self.num_of_internal_nodes + self.num_of_leaves - 1
    }

    fn is_leaf_node(&self, idx: usize) -> bool {
        let node = &self.nodes[idx];
        node.left_child.is_none() && node.right_child.is_none()
    }

    /*
        When the text is "aaaa",
        the root node of a Huffman tree is not a node with the INTERNAL_NODE_CHARVAL
     */
    fn build_huffman_tree(&mut self) -> usize {
        let mut node_count = self.num_of_leaves;
        // base plays the role of the pointer pNode (pNode == nodes + base)
        let mut base = 0usize;

        insertion_sort(&mut self.nodes[base..], 1, node_count);
        while node_count > 1 {
            self.gen_image();

            let sum = self.nodes[base].value.frequency + self.nodes[base + 1].value.frequency;
            // pNode[nodeCount] is used as an internal node
            init_binary_tree_node(
                &mut self.nodes,
                base + node_count,
                INTERNAL_NODE_CHARVAL,
                sum,
                Some(base),
                Some(base + 1),
            );
            // skip the first two nodes
            base += 2;
            // Two leaf nodes removed, but one internal node added
            node_count -= 1;
            self.n += 1;

            self.gen_image();

            // The first (nodeCount-1) elements are sorted
            insertion_sort(&mut self.nodes[base..], node_count - 1, node_count);
        }

        self.gen_image();
        base
    }

    fn gen_image(&mut self) {
        let seq = self.img_count;
        self.gen_one_image("Huffman", "images/Huffman", seq, "");
        self.img_count += 1;
    }

    fn generate_convert_table(&mut self, root: Option<usize>, trace: &mut String) {
        if let Some(r) = root {
            let node = self.nodes[r];
            if node.left_child.is_none() && node.right_child.is_none() {
                // leaf node
                self.convert_table[node.value.char_value as usize] = trace.clone();
            } else {
                trace.push('0');
                self.generate_convert_table(node.left_child, trace);
                trace.pop();

                trace.push('1');
                self.generate_convert_table(node.right_child, trace);
                trace.pop();
            }
        }
    }

    /*
        Assume the encoded string is legal.
        Returns the decoded byte and advances *pos, or None (ILLEGAL_HUFFMAN_CODE).
     */
    fn decode_one_char(&self, root: usize, encoded: &[u8], pos: &mut usize) -> Option<u8> {
        // Special case: "aaaa"
        if self.num_of_leaves == 1 {
            if encoded.get(*pos) == Some(&SPECIAL_CASE_ENCODED_CHAR) {
                *pos += 1;
                return Some(self.nodes[root].value.char_value as u8);
            } else {
                return None;
            }
        }
        let mut cur = root;
        while !self.is_leaf_node(cur) && *pos < encoded.len() {
            let ch = encoded[*pos];
            if ch == b'0' {
                cur = self.nodes[cur].left_child.expect("left child");
            } else {
                assert!(ch == b'1');
                cur = self.nodes[cur].right_child.expect("right child");
            }
            // points to the next encoded char
            *pos += 1;
        }
        if self.is_leaf_node(cur) {
            Some(self.nodes[cur].value.char_value as u8)
        } else {
            None
        }
    }

    pub fn decode(&self, encoded_str: &str) -> String {
        let encoded = encoded_str.as_bytes();
        assert!(!encoded.is_empty());
        let mut decoded: Vec<u8> = Vec::with_capacity(encoded.len());
        let root = self.get_huffman_tree();
        let mut pos = 0;
        while pos < encoded.len() {
            match self.decode_one_char(root, encoded, &mut pos) {
                Some(ch) => decoded.push(ch),
                None => break,
            }
        }
        String::from_utf8_lossy(&decoded).into_owned()
    }

    pub fn encode(&self, text: &str) -> String {
        assert!(!text.is_empty());
        text.bytes().map(|b| self.convert_table[b as usize].as_str()).collect()
    }

    fn print_convert_table(&self) {
        for (char_value, code) in self.convert_table.iter().enumerate() {
            if !code.is_empty() {
                println!("'{}': {}", char_value as u8 as char, code);
            }
        }
    }

    pub fn from_text(text: &str) -> Self {
        let bytes = text.as_bytes();
        assert!(!bytes.is_empty());

        let mut num_of_leaves = 0;
        let mut frequencies = [0i64; SIZE_OF_ALPHABET];
        for &b in bytes {
            if frequencies[b as usize] == 0 {
                num_of_leaves += 1;
            }
            frequencies[b as usize] += 1;
        }
        let num_of_internal_nodes = num_of_leaves - 1;

        let mut info = HuffmanInfo {
            nodes: vec![BiTreeNode::default(); num_of_leaves + num_of_internal_nodes],
            num_of_leaves,
            num_of_internal_nodes,
            n: num_of_leaves,
            convert_table: vec![String::new(); SIZE_OF_ALPHABET],
            img_count: 0,
            hidden_node_id: 0,
        };

        // Init the leaf nodes
        let mut k = 0;
        for (char_value, &f) in frequencies.iter().enumerate() {
            if f > 0 {
                init_binary_tree_node(&mut info.nodes, k, char_value as i64, f, None, None);
                k += 1;
            }
        }

        info.build_huffman_tree();
        let root = info.get_huffman_tree();

        let mut trace = String::new();
        info.generate_convert_table(Some(root), &mut trace);
        // When the text is like "aaaa", only one kind of character in the text
        if info.num_of_leaves == 1 {
            info.convert_table[bytes[0] as usize] = (SPECIAL_CASE_ENCODED_CHAR as char).to_string();
        }
        info.print_convert_table();
        info
    }

    ///////////////////  For visualizing the algorithm //////////////////////////////////////////////////

    pub fn gen_one_image(&mut self, graph_name: &str, file_name: &str, seq_no: i64, comments: &str) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.to_dot(&dot_file_name, graph_name, true, comments);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux)
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }

    // The node's address is used as its unique name in the dot file (like "%p" in C)
    fn node_id(&self, idx: usize) -> String {
        format!("{:p}", &self.nodes[idx])
    }

    fn print_binary_tree_in_dot(&mut self, dot: &mut impl Write, root: Option<usize>) -> io::Result<()> {
        let Some(r) = root else { return Ok(()) };
        let node = self.nodes[r];
        let id = self.node_id(r);
        // node
        if node.value.char_value != INTERNAL_NODE_CHARVAL {
            writeln!(
                dot,
                "\"{}\"  [label=\"'{}'_{}\"] ",
                id,
                node.value.char_value as u8 as char,
                node.value.frequency
            )?;
        } else {
            writeln!(dot, "\"{}\"  [label=\"{}\"] ", id, node.value.frequency)?;
        }

        if node.left_child.is_none() && node.right_child.is_none() {
            return Ok(());
        }
        // left edge
        if let Some(l) = node.left_child {
            writeln!(dot, "\"{}\" -> {{\"{}\"}} [label=\"0\"]", id, self.node_id(l))?;
        } else {
            self.hidden_node_id += 1;
            writeln!(dot, "\"{}\" -> {{\"{:#x}\"}} [label=\"0\"] [style=invis]", id, self.hidden_node_id)?;
            writeln!(dot, "\"{:#x}\" [style=invis]", self.hidden_node_id)?;
        }
        // right edge
        if let Some(rc) = node.right_child {
            writeln!(dot, "\"{}\" -> {{\"{}\"}} [label=\"1\"]", id, self.node_id(rc))?;
        } else {
            self.hidden_node_id += 1;
            writeln!(dot, "\"{}\" -> {{\"{:#x}\"}} [label=\"1\"] [style=invis]", id, self.hidden_node_id)?;
            writeln!(dot, "\"{:#x}\" [style=invis]", self.hidden_node_id)?;
        }

        self.print_binary_tree_in_dot(dot, node.left_child)?;
        self.print_binary_tree_in_dot(dot, node.right_child)
    }

    pub fn to_dot(&mut self, file_path: &str, graph_name: &str, _display_visited: bool, _comments: &str) {
        let Ok(file) = File::create(file_path) else { return };
        let mut dot = io::BufWriter::new(file);
        let mut write = || -> io::Result<()> {
            writeln!(dot, "digraph {} {{", graph_name)?;
            for i in 0..self.n {
                if self.nodes[i].is_root {
                    self.print_binary_tree_in_dot(&mut dot, Some(i))?;
                }
            }
            writeln!(dot, "}}")?;
            dot.flush()
        };
        let _ = write();
    }
}
