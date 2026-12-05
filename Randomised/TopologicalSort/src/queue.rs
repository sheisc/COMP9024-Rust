//! A FIFO queue.
//!
//! The C version is a singly linked list with 'head' and 'tail' pointers:
//!
//!                 ----------            ----------         ----------         ----------
//!   pQueue -----> head         ------>     next      ------>  next      .....   next: NULL
//!                 tail                     item               item              item
//!                 n                     ----------         ----------         ----------
//!                 -----------
//!                struct Queue           QueueNode           QueueNode           QueueNode
//!                                        ^                                        ^
//!                                       head (dequeue here)                      tail (enqueue here)
//!
//! A linked list with a tail pointer needs shared mutable aliasing, which is awkward in
//! safe Rust, so this port stores the items in std's VecDeque (a growable ring buffer)
//! while keeping the same interface and O(1) enqueue/dequeue.

use std::collections::VecDeque;

pub type QueueItem = i64;

pub struct Queue {
    items: VecDeque<QueueItem>,
}

impl Queue {
    /// Create an empty queue.
    pub fn new() -> Self {
        Queue { items: VecDeque::new() }
    }

    /// Add one item at the tail of the queue.
    pub fn enqueue(&mut self, item: QueueItem) {
        self.items.push_back(item);
    }

    /// Remove the first item from the queue.
    pub fn dequeue(&mut self) -> QueueItem {
        assert!(!self.is_empty());
        self.items.pop_front().expect("non-empty queue")
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    #[allow(dead_code)]
    pub fn peek(&self) -> QueueItem {
        assert!(!self.is_empty());
        self.items[0]
    }

    // for debugging
    #[allow(dead_code)]
    pub fn print(&self) {
        let s: Vec<String> = self.items.iter().map(|x| x.to_string()).collect();
        println!("Queue: {}", s.join(" --> "));
    }
}
