//! A stack based on a singly linked list.
//!
//! In the C version STACK_ITEM_T is pthread_t; here it is std::thread::ThreadId.

pub type StackItemT = std::thread::ThreadId;

// the definition of a node in a linked list
struct StackNode {
    next: Option<Box<StackNode>>,
    item: StackItemT,
}

/// The type definition of our Stack (based on a linked list)
pub struct Stack {
    // the top element on stack; i.e., the first element in the linked list
    top: Option<Box<StackNode>>,
    // number of elements on stack
    n: usize,
}

impl Stack {
    /// Create an empty stack
    pub fn new() -> Self {
        Stack { top: None, n: 0 }
    }

    /// Test whether the stack is empty
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /*
        Push an item onto/at the top of the stack.

                    ----------            ----------         ----------
      pStack -----> top         ------>     next      ------>  next  ... None
                    n                       item               item
                    ----------            ----------         ----------
                      Stack               StackNode          StackNode

                             ----------
              pNode ---->     next
                              item
                             ----------
     */
    pub fn push(&mut self, item: StackItemT) {
        // Let the new node be the first node in the linked list
        let node = Box::new(StackNode { next: self.top.take(), item });
        self.top = Some(node);
        // increase the number of elements by 1
        self.n += 1;
    }

    /// Pop the top item from the stack (removing the first node of the linked list).
    pub fn pop(&mut self) -> StackItemT {
        assert!(!self.is_empty());
        let top = self.top.take().unwrap();
        self.top = top.next;
        // decrease the number of elements by 1
        self.n -= 1;
        // the Box is freed when `top` goes out of scope
        top.item
    }

    /// Peek the top item without popping
    #[allow(dead_code)]
    pub fn peek(&self) -> StackItemT {
        assert!(!self.is_empty());
        self.top.as_ref().unwrap().item
    }
}

impl Drop for Stack {
    /// Release the nodes iteratively (avoids deep recursion for long lists).
    fn drop(&mut self) {
        let mut cur = self.top.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}
