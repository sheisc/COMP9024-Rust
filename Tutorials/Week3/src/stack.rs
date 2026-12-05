//! A stack of integers backed by a dynamically allocated (heap) array.

pub type StackItemT = i64;

// number of items, not in bytes
const INITIAL_STACK_SIZE: usize = 64;

// The type definition of our Stack
pub struct Stack {
    // the current capacity size of a stack, in the number of items, not in bytes
    size: usize,
    // the stack top position (-1 when the stack is empty)
    top: isize,
    // items points to an array dynamically allocated in heap
    items: Box<[StackItemT]>,
}

impl Stack {
    // Create a stack
    pub fn new() -> Self {
        Stack {
            size: INITIAL_STACK_SIZE,
            top: -1,
            items: vec![0; INITIAL_STACK_SIZE].into_boxed_slice(),
        }
    }

    // Test whether the stack is full
    fn is_full(&self) -> bool {
        self.top == self.size as isize - 1
    }

    // Test whether the stack is empty
    pub fn is_empty(&self) -> bool {
        self.top == -1
    }

    // Push an item onto/at the top of the stack
    pub fn push(&mut self, item: StackItemT) {
        if self.is_full() {
            /*
                Please complete the following code in Q1-Q5.

                Q1. allocate a new, larger heap array (e.g. vec![0; ...].into_boxed_slice()),
                    and save it in a variable named new_items
                Q2. copy the items in self.items to new_items
                    (see slice::copy_from_slice)
                Q3. release the unused heap memory
                    (in Rust this happens automatically when the old Box is dropped/replaced)
                Q4. double the capacity size of the stack
                Q5. let self.items be the heap space allocated in Q1

                To test the code you have completed, you can set INITIAL_STACK_SIZE to be 2
                (in stack.rs). Without Q1-Q5, pushing onto a full stack panics
                (index out of bounds) instead of corrupting memory as in C.
             */

            // Double the capacity of the stack

            // Q1. ___________________
            // Q2. ___________________
            // Q3. ___________________
            // Q4. ___________________
            // Q5. ___________________
        }

        // Now the stack is not full. Let us do the push operation.
        self.top += 1;
        self.items[self.top as usize] = item;
    }

    // Pop the top item from the stack
    pub fn pop(&mut self) -> StackItemT {
        assert!(!self.is_empty());
        let item = self.items[self.top as usize];
        self.top -= 1;
        item
    }

    // Peek the top item without popping
    #[allow(dead_code)]
    pub fn peek(&self) -> StackItemT {
        assert!(!self.is_empty());
        self.items[self.top as usize]
    }
}
