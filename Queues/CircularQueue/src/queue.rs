use std::fmt::Write as _;
use std::fs;
use std::process::Command;

pub type QueueItem = i64;

// number of items, not in bytes, INITIAL_QUEUE_SIZE  >= 2
const INITIAL_QUEUE_SIZE: usize = 2;

// The type definition of Circular Queue (based on an array)
pub struct Queue {
    // The index of the first element in the queue
    head: usize,
    // The index of the next available slot
    tail: usize,
    // The current capacity of the queue.
    // At most (size - 1) elements are used for simplifying enqueue(), is_full(), is_empty(), ...
    size: usize,
    // An array dynamically allocated on heap
    items: Vec<QueueItem>,
}

impl Queue {
    // Get the next position in the circular queue
    fn next_position(&self, cur: usize) -> usize {
        (cur + 1) % self.size
    }

    // Only (size - 1) slots are used
    fn is_full(&self) -> bool {
        self.head == self.next_position(self.tail)
        // self.head == (self.tail + 1) % self.size
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    pub fn print(&self) {
        let mut cur = self.head;
        print!(
            "Queue(head = {}, tail = {}, size = {}, len = {}): ",
            self.head,
            self.tail,
            self.size,
            self.len()
        );
        while cur != self.tail {
            print!("{} ", self.items[cur]);
            cur = self.next_position(cur);
        }
        println!();
    }

    /*
        Create an empty queue.

                      ----------                   ----------------
        Queue         head                          items[size-1]
                      tail
                                                      ...
                      size                          items[1]
                      items       --------------->  items[0]
                      -----------                  ----------------
                     struct Queue                   Array on the heap
     */
    pub fn new() -> Self {
        assert!(INITIAL_QUEUE_SIZE >= 2);
        Queue {
            head: 0,
            tail: 0,
            size: INITIAL_QUEUE_SIZE,
            items: vec![0; INITIAL_QUEUE_SIZE],
        }
    }

    // This function is used to increase the capacity of the queue when it is full.
    fn resize(&mut self) {
        assert!(self.is_full());

        let new_size = self.size * 2;
        let mut new_items: Vec<QueueItem> = vec![0; new_size];

        let head = self.head;
        let tail = self.tail;
        if tail > head {
            /*
            Items in the queue:
                                                                         (Not Used)
                items[0] items[1] items[2]  ...   items[size - 2]  items[size - 1]
                 ^                                                      ^
                 ^                                                      ^
                 |                                                      |
                 head==0                                                tail==size -1
             */
            new_items[head..tail].copy_from_slice(&self.items[head..tail]);
        } else {
            assert!(tail < head);
            /*
            Items in the queue:
                              (Not Used)
                items[0] ...  items[i] ...  items[k]  ...   items[size - 2]  items[size - 1]
                                 ^             ^
                                 ^             ^
                                 |             |
                                tail==i        head==k

                                               | .............  n2  ....................|
                |... n1  ...|

                There are n2 elements from items[head] to items[size-1].

                There are n1 elements from items[0] to items[tail - 1].
             */
            let n2 = self.size - head;
            let n1 = tail;
            new_items[head..head + n2].copy_from_slice(&self.items[head..]);
            // n1 might be 0 when tail is 0
            new_items[head + n2..head + n2 + n1].copy_from_slice(&self.items[..n1]);
            // adjust the position of tail
            self.tail = head + n1 + n2;
        }
        // the old array is freed when it is replaced
        self.size = new_size;
        self.items = new_items;
    }

    pub fn enqueue(&mut self, item: QueueItem) {
        if self.is_full() {
            self.resize();
        }
        self.items[self.tail] = item;
        // let tail point to the next available slot
        self.tail = self.next_position(self.tail);
    }

    pub fn dequeue(&mut self) -> QueueItem {
        assert!(!self.is_empty());
        // Get the first element
        let item = self.items[self.head];
        // Its successor now becomes the new first element
        self.head = self.next_position(self.head);
        item
    }

    pub fn peek(&self) -> QueueItem {
        assert!(!self.is_empty());
        self.items[self.head]
    }

    // Get the number of elements in the queue
    pub fn len(&self) -> usize {
        if self.tail >= self.head {
            self.tail - self.head
        } else {
            self.tail + self.size - self.head
        }
    }

    ////////////////////////////// Queue2Dot (for visualizing the algorithm) ///////////////////////////////////////

    fn is_legal_index(&self, i: usize) -> bool {
        let head = self.head;
        let tail = self.tail;
        if !self.is_empty() {
            if tail > head {
                i >= head && i < tail
            } else {
                // tail < head
                (i >= head && i < self.size) || i < tail
            }
        } else {
            false
        }
    }

    /*
        Dot Files

        As in the C version, addresses of the array elements are used as node ids,
        and the "pointers" (-8), (-16), (-24) as ids of pseudo nodes.
     */
    pub fn to_dot(&self, file_path: &str, graph_name: &str) {
        let pseudo = |v: i64| format!("{:#x}", v as u64);
        let mut dot = String::new();
        let _ = writeln!(dot, "digraph {} {{", graph_name);
        dot.push_str("rankdir=\"LR\";\n");

        let pseudo_queue_node = pseudo(-8);
        let _ = writeln!(dot, "\"{}\" [label=\"size={}, n={}\"]  ", pseudo_queue_node, self.size, self.len());
        let _ = writeln!(dot, "\"{}\" -> \"{:p}\" [style=invis] ", pseudo_queue_node, self.items.as_ptr());

        for cur in 0..self.size {
            let p = &self.items[cur] as *const QueueItem;
            // test whether there is a successor
            if cur + 1 < self.size {
                let _ = writeln!(dot, "\"{:p}\" -> \"{:p}\" ", p, &self.items[cur + 1]);
            }
            // draw the current node
            if self.is_legal_index(cur) {
                let _ = writeln!(dot, "\"{:p}\" [label=\"{}\"] [shape=box] ", p, self.items[cur]);
            } else {
                let _ = writeln!(dot, "\"{:p}\" [label=\" \"] [color=grey] [shape=box] [style=filled] ", p);
            }
            // draw the head index
            if cur == self.head {
                let h = pseudo(-16);
                let _ = writeln!(dot, "\"{}\" -> {{\"{:p}\"}}  [color=orange]", h, p);
                let _ = writeln!(dot, "\"{}\" [label=\"head={}\"] [shape=hexagon]", h, cur);
            }
            // draw the tail index
            if cur == self.tail {
                let t = pseudo(-24);
                let _ = writeln!(dot, "\"{}\" -> {{\"{:p}\"}}  [color=blue]", t, p);
                let _ = writeln!(dot, "\"{}\" [label=\"tail={}\"] [shape=hexagon]", t, cur);
            }
        }
        dot.push_str("}\n");
        let _ = fs::write(file_path, dot);
    }

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.to_dot(&dot_file_name, graph_name);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system() in C
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }
}
