//! A FIFO queue based on a singly linked list.
//!
//! ```text
//!                 ----------            ----------         ----------         ----------
//!   pQueue -----> head         ------>     next      ------>  next      .....   next: None
//!                 tail                     item               item              item
//!                 n                     ----------         ----------         ----------
//!                 -----------
//!                struct Queue           QueueNode           QueueNode           QueueNode
//! ```
//!
//! In C, `tail` is a raw pointer to the last node, which makes enqueueing O(1).
//! In safe Rust, a linked list with both an owning `head` and an aliasing `tail`
//! is awkward, so the nodes are stored in a `VecDeque`, which offers the same
//! O(1) enqueue at the tail and O(1) dequeue at the head.

#![allow(dead_code)]

use std::collections::VecDeque;

pub type QueueItem = i64;

#[derive(Default)]
pub struct Queue {
    items: VecDeque<QueueItem>,
}

impl Queue {
    /// Create an empty queue.
    pub fn new() -> Self {
        Queue {
            items: VecDeque::new(),
        }
    }

    /// Add one item at the tail of the queue.
    pub fn enqueue(&mut self, item: QueueItem) {
        self.items.push_back(item);
    }

    /// Remove the first item from the queue.
    pub fn dequeue(&mut self) -> QueueItem {
        assert!(!self.is_empty());
        self.items.pop_front().unwrap()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn peek(&self) -> QueueItem {
        assert!(!self.is_empty());
        self.items[0]
    }

    /// for debugging
    pub fn print(&self) {
        let s: Vec<String> = self.items.iter().map(|x| x.to_string()).collect();
        println!("Queue: {}", s.join(" --> "));
    }
}
