//! A stack of node ids, plus an iterator interface.
//!
//! The C version is a singly linked list whose first node is the top of the stack.
//! Here the elements live in a `Vec` whose last element is the top; the iterator
//! walks from the top (most recently pushed) to the bottom, just like following
//! the `next` pointers in the linked list.

#![allow(dead_code)]

pub type StackItemT = usize;

#[derive(Default)]
pub struct Stack {
    items: Vec<StackItemT>,
}

impl Stack {
    /// Create a stack
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    /// Test whether the stack is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Push an item onto/at the top of the stack.
    pub fn push(&mut self, item: StackItemT) {
        self.items.push(item);
    }

    /// Pop the top item from the stack.
    pub fn pop(&mut self) -> StackItemT {
        self.items.pop().expect("pop from an empty stack")
    }

    /// Peek the top item without popping
    pub fn peek(&self) -> StackItemT {
        *self.items.last().expect("peek on an empty stack")
    }

    /// For debugging: print from the top to the bottom
    pub fn print(&self) {
        let s: Vec<String> = self.iter().map(|x| x.to_string()).collect();
        println!("Stack: {}", s.join(" "));
    }

    /// Get an iterator of the stack
    pub fn iter(&self) -> StackIterator<'_> {
        StackIterator { stack: self, pos: self.items.len() }
    }
}

/***********************  Iterator interface for a stack ******************/
/// An iterator over the stack, from the top element to the bottom one.
/// The elements stay on the stack while being visited.
pub struct StackIterator<'a> {
    stack: &'a Stack,
    /// number of elements not visited yet (they are items[0..pos])
    pos: usize,
}

impl StackIterator<'_> {
    pub fn has_next(&self) -> bool {
        self.pos > 0
    }

    pub fn next_item(&mut self) -> StackItemT {
        assert!(self.has_next());
        self.pos -= 1;
        self.stack.items[self.pos]
    }
}

// Also implement Rust's standard Iterator trait, so that `for x in stack.iter()` works.
impl Iterator for StackIterator<'_> {
    type Item = StackItemT;
    fn next(&mut self) -> Option<StackItemT> {
        if self.has_next() {
            Some(self.next_item())
        } else {
            None
        }
    }
}

pub fn test_iterator() {
    // Create a stack
    let mut stack = Stack::new();
    // Push 20, 24, 90 in turn
    stack.push(20);
    stack.push(24);
    stack.push(90);
    // Get an iterator of the stack
    let mut it = stack.iter();
    // visit each element of the stack: 90, 24, 20
    while it.has_next() {
        let item = it.next_item();
        println!("NextItem(it) = {}", item);
    }
    // All the elements are still on the stack
    stack.print();
}
