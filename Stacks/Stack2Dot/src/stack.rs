use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::Command;

pub type StackItem = i64;

// number of items, not in bytes
const INITIAL_STACK_SIZE: usize = 64;

// The type definition of our Stack (array-based)
pub struct Stack {
    // items lives in a heap-allocated buffer whose length is the current capacity
    // of the stack (in the number of items, not in bytes)
    items: Box<[StackItem]>,
    // the number of items on the stack; the top position is (n - 1).
    // (The C version stores 'top', which is -1 for an empty stack.)
    n: usize,
}

impl Stack {
    // Create a stack
    pub fn new() -> Self {
        Stack {
            items: vec![0; INITIAL_STACK_SIZE].into_boxed_slice(),
            n: 0,
        }
    }

    // the current capacity of the stack
    fn size(&self) -> usize {
        self.items.len()
    }

    // Test whether the stack is full
    fn is_full(&self) -> bool {
        self.n == self.size()
    }

    // Test whether the stack is empty
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    // Push an item onto/at the top of the stack
    pub fn push(&mut self, item: StackItem) {
        if self.is_full() {
            /*
                Please complete the following code in Q1-Q5.

                Q1. allocate a new, larger heap array (e.g. vec![0; ...].into_boxed_slice()),
                    and save it in a variable named new_items

                Q2. copy the items in self.items to new_items
                    (see slice::copy_from_slice)

                Q3. release the unused heap memory
                    (in Rust this happens automatically when the old Box is dropped/replaced)
                Q4. double the capacity size of the stack
                    (here the capacity is self.items.len(), i.e., the length of new_items)
                Q5. let self.items be the heap space allocated in Q1

                To test the code you have completed, you can set INITIAL_STACK_SIZE to be 2
                (in stack.rs). Without Q1-Q5, pushing onto a full stack panics
                (index out of bounds) instead of corrupting memory as in C.
             */

            // Double the capacity of the stack

            // Q1. ___________________
            // Q2. ___________________
            // Q3. ___________________
            // Q4. ___________________
            // Q5. ___________________
        }
        // Now the stack is not full. Let us do the push operation.
        self.items[self.n] = item;
        self.n += 1;
    }

    // Pop the top item from the stack
    pub fn pop(&mut self) -> StackItem {
        assert!(!self.is_empty());
        self.n -= 1;
        self.items[self.n]
    }

    // Peek the top item without popping
    #[allow(dead_code)]
    pub fn peek(&self) -> StackItem {
        assert!(!self.is_empty());
        self.items[self.n - 1]
    }

    ////////////////////////////// Stack2Dot (for visualizing the algorithm) ///////////////////////////////////////

    /*
        Dot Files
     */
    pub fn to_dot(&self, file_path: &str, graph_name: &str, _display_visited: bool) -> io::Result<()> {
        let mut f = BufWriter::new(File::create(file_path)?);
        writeln!(f, "digraph {} {{", graph_name)?;
        writeln!(f, "rankdir=\"LR\";")?;

        // pseudo node ids, like (STACK_ITEM_T *) (-8) and (-16) in the C version
        let pseudo_stack_node = format!("{:#x}", (-8i64) as u64);
        let pseudo_top_node = format!("{:#x}", (-16i64) as u64);
        // the address of the i-th slot, used as a unique node id
        let addr = |i: usize| -> String { format!("{:p}", &self.items[i]) };

        if self.is_empty() {
            writeln!(f, "\"{}\" [label=\"size={}, n=0\"] ", pseudo_stack_node, self.size())?;
        } else {
            writeln!(f, "\"{}\" -> \"{}\" [style=invis] ", pseudo_stack_node, addr(0))?;
            writeln!(f, "\"{}\" [label=\"size={}, n={}\"] ", pseudo_stack_node, self.size(), self.n)?;
        }

        for cur in 0..self.n {
            // test whether there is a successor
            if cur + 1 < self.n {
                writeln!(f, "\"{}\" -> \"{}\" [style=invis] ", addr(cur), addr(cur + 1))?;
            }
            // draw the current node
            writeln!(f, "\"{}\" [label=\"{}\"] [shape=box] ", addr(cur), self.items[cur])?;
            // draw the top index
            if cur == self.n - 1 {
                writeln!(f, "\"{}\" -> \"{}\" [color=orange] ", pseudo_top_node, addr(cur))?;
                writeln!(f, "\"{}\" [label=\"top={}\"] [shape=hexagon]", pseudo_top_node, cur)?;
            }
        }
        writeln!(f, "}}")?;
        f.flush()
    }

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        let _ = self.to_dot(&dot_file_name, graph_name, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }
}
