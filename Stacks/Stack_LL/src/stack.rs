pub type StackItem = i64;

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


                             ----------
              node ---->      next
                              item
                             ----------
                            StackNode
     */
    pub fn push(&mut self, item: StackItem) {
        // save the item in the StackNode, and
        // let the node be the first node in the linked list
        let node = Box::new(StackNode {
            item,
            next: self.top.take(),
        });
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
                   Stack                  StackNode          StackNode           StackNode
                                           ^
                                           ^
                                           ^
                                          top

       (2)  After popping
                    ----------                               ----------          ----------
      stack ----->    top        ----------------------->     next        .....   next: None
                       n                                      item                item
                    ----------                               ----------          ----------
                   Stack                                     StackNode            StackNode
                                        ----------
                                         next
                                         item
                                        ----------
                                        StackNode
                                           ^
                                           ^
                                           ^
                                          top
     */
    pub fn pop(&mut self) -> StackItem {
        assert!(!self.is_empty());
        // let 'top' point to the first node in the linked list
        let top = self.top.take().expect("non-empty stack");
        // remove the first node from the linked list
        self.top = top.next;
        // decrease the number of elements by 1
        self.n -= 1;
        // the Box (heap space) of the old top node is freed when 'top' goes out of scope
        top.item
    }

    // Peek the top item without popping
    #[allow(dead_code)]
    pub fn peek(&self) -> StackItem {
        assert!(!self.is_empty());
        self.top.as_ref().expect("non-empty stack").item
    }
}

/*
    Release the heap space (iteratively, to avoid deep recursion when dropping a long list)

                ----------            ----------         ----------         ----------
  stack ----->  top         ------>     next      ------>  next      .....   next: None
                n                       item               item              item
                ----------            ----------         ----------         ----------
               Stack                  StackNode          StackNode           StackNode
                                        ^                 ^
                                        cur               tmp
 */
impl Drop for Stack {
    fn drop(&mut self) {
        let mut cur = self.top.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}
