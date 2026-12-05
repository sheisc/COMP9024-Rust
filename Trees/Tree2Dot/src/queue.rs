use std::collections::VecDeque;

/*
    A FIFO queue, used in a breadth-first tree traversal when generating *.dot files.

    The C version implements the queue with a singly linked list (head/tail pointers
    and a counter n). In Rust, std::collections::VecDeque (a growable ring buffer)
    provides the same O(1) enqueue/dequeue operations, so we simply wrap it.
 */
pub struct Queue<T> {
    items: VecDeque<T>,
}

#[allow(dead_code)]
impl<T> Queue<T> {
    // Create an empty queue.
    pub fn new() -> Self {
        Queue { items: VecDeque::new() }
    }

    // Append an item at the tail of the queue
    pub fn enqueue(&mut self, item: T) {
        self.items.push_back(item);
    }

    // Remove the first item from the queue
    pub fn dequeue(&mut self) -> T {
        assert!(!self.is_empty());
        self.items.pop_front().unwrap()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn peek(&self) -> &T {
        assert!(!self.is_empty());
        self.items.front().unwrap()
    }

    // for debugging
    pub fn print_queue(&self)
    where
        T: std::fmt::Debug,
    {
        let s: Vec<String> = self.items.iter().map(|x| format!("{:?}", x)).collect();
        println!("Queue: {}", s.join(" --> "));
    }
}
