//! A stack based on a singly linked list.

// Used to save the node id of a graph in Week7
pub type StackItemT = i64;

// the definition of a node in a linked list
struct StackNode {
    next: Option<Box<StackNode>>,
    item: StackItemT,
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

                             ----------
              node ---->      next
                              item
                             ----------
                            StackNode
     */
    pub fn push(&mut self, item: StackItemT) {
        // save the item in the StackNode, and
        // let the new node be the first node in the linked list
        let node = Box::new(StackNode { item, next: self.top.take() });
        self.top = Some(node);
        // increase the number of elements by 1
        self.n += 1;
    }

    /*
       Pop the top item from the stack.

       (1)  Before popping
                    ----------            ----------         ----------         ----------
      stack ----->  top         ------>     next      ------>  next      .....   next: None
                    n                       item               item              item
                    ----------            ----------         ----------         ----------

       (2)  After popping
                    ----------                               ----------          ----------
      stack ----->   top        ----------------------->     next        .....   next: None
                     n                                       item                item
                    ----------                               ----------          ----------
                                        ----------
                                         next
                                         item
                                        ----------
                                     (the old top, freed when dropped)
     */
    pub fn pop(&mut self) -> StackItemT {
        assert!(!self.is_empty());
        // remove the first node from the linked list
        let top = self.top.take().unwrap();
        self.top = top.next;
        // decrease the number of elements by 1
        self.n -= 1;
        // the heap space of the node is freed when `top` goes out of scope
        top.item
    }

    // Peek the top item without popping
    #[allow(dead_code)]
    pub fn peek(&self) -> StackItemT {
        assert!(!self.is_empty());
        self.top.as_ref().unwrap().item
    }

    // For debugging
    #[allow(dead_code)]
    pub fn print(&self) {
        print!("Stack: ");
        let mut cur = self.top.as_deref();
        while let Some(node) = cur {
            print!("{}", node.item);
            cur = node.next.as_deref();
            if cur.is_some() {
                print!(" --> ");
            }
        }
        println!();
    }
}

impl Drop for Stack {
    /*
        Release the heap space iteratively (avoids deep recursive drops on long lists).
                    ----------            ----------         ----------
      stack ----->  top         ------>     next      ------>  next      .....
                                            ^                 ^
                                            cur               tmp
     */
    fn drop(&mut self) {
        let mut cur = self.top.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}
