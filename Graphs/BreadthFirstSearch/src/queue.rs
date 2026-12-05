//! A FIFO queue of node ids.
//!
//! The C version is a singly linked list with `head` and `tail` pointers:
//! enqueue appends a node at the tail, dequeue removes the node at the head.
//! Here we use std's `VecDeque` (a ring buffer), which offers the same O(1)
//! operations safely.

#![allow(dead_code)]

use std::collections::VecDeque;

pub type QueueItemT = usize;

#[derive(Default)]
pub struct Queue {
    items: VecDeque<QueueItemT>,
}

impl Queue {
    /// Create an empty queue.
    pub fn new() -> Self {
        Queue { items: VecDeque::new() }
    }

    /// Add one item at the tail of the queue.
    pub fn enqueue(&mut self, item: QueueItemT) {
        self.items.push_back(item);
    }

    /// Remove the first item from the queue (the queue must not be empty).
    pub fn dequeue(&mut self) -> QueueItemT {
        self.items.pop_front().expect("dequeue from an empty queue")
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn peek(&self) -> QueueItemT {
        *self.items.front().expect("peek on an empty queue")
    }

    /// for debugging
    pub fn print(&self) {
        let s: Vec<String> = self.items.iter().map(|x| x.to_string()).collect();
        println!("Queue: {}", s.join(" --> "));
    }
}
