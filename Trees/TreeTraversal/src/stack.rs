//! A stack (the C version is based on a singly linked list whose first node is the top).
//! It is used in the non-recursive tree traversals.

pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Stack<T> {
    // Create an empty stack
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    // Test whether the stack is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    // Push an item onto/at the top of the stack.
    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    // Pop the top item from the stack.
    pub fn pop(&mut self) -> T {
        assert!(!self.is_empty());
        self.items.pop().unwrap()
    }

    // Peek the top item without popping
    pub fn peek(&self) -> &T {
        assert!(!self.is_empty());
        self.items.last().unwrap()
    }
}
