//! A FIFO queue (the C version is based on a singly linked list with head/tail pointers).
//! It is used in a breadth-first tree traversal when generating *.dot files.

use std::collections::VecDeque;

pub struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
impl<T> Queue<T> {
    /// Create an empty queue.
    pub fn new() -> Self {
        Queue { items: VecDeque::new() }
    }

    /// Add one item at the tail of the queue.
    pub fn enqueue(&mut self, item: T) {
        self.items.push_back(item);
    }

    /// Remove the first item from the queue.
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
}
