//! A stack based on a linked list (same as COMP9024/Stacks/Stack_LL).
//!
//! In the C version the items are pointers to 'struct PositionInfo' in the maze;
//! here they are (row, col) indices into the maze, which avoids aliasing a
//! mutable global array.

pub type StackItem = (usize, usize);

// the definition of a node in a linked list
struct StackNode {
    next: Option<Box<StackNode>>,
    item: StackItem,
}

// The type definition of our Stack (based on a linked list)
pub struct Stack {
    // the top element on stack;
    // i.e., the first element in the linked list
    top: Option<Box<StackNode>>,
    // number of elements on stack
    n: usize,
}

impl Stack {
    // Create a stack
    pub fn new() -> Self {
        // empty stack
        Stack { top: None, n: 0 }
    }

    // Test whether the stack is empty
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /*
        Push an item onto/at the top of the stack.

                    ----------            ----------         ----------         ----------
      stack ----->  top         ------>     next      ------>  next      .....   next: None
                    n                       item               item              item
                    ----------            ----------         ----------         ----------
                   Stack                  StackNode          StackNode           StackNode
     */
    pub fn push(&mut self, item: StackItem) {
        // Let the new node be the first node in the linked list
        let node = Box::new(StackNode {
            item,
            next: self.top.take(),
        });
        self.top = Some(node);
        // increase the number of elements by 1
        self.n += 1;
    }

    // Pop the top item from the stack (the old top node is freed when it goes out of scope)
    pub fn pop(&mut self) -> StackItem {
        assert!(!self.is_empty());
        let top = self.top.take().expect("non-empty stack");
        // remove the first node from the linked list
        self.top = top.next;
        // decrease the number of elements by 1
        self.n -= 1;
        top.item
    }

    // Peek the top item without popping
    pub fn peek(&self) -> StackItem {
        assert!(!self.is_empty());
        self.top.as_ref().expect("non-empty stack").item
    }
}

// Release the heap space iteratively
impl Drop for Stack {
    fn drop(&mut self) {
        let mut cur = self.top.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}
