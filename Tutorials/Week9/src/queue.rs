//! A generic queue based on a singly linked list (with head and tail pointers).
//!
//! The nodes are shared between `head`/the previous node and `tail`, so they are
//! reference-counted (Rc<RefCell<..>>) instead of raw pointers as in the C version.
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

type Link<T> = Option<Rc<RefCell<QueueNode<T>>>>;

// the definition of a node in a linked list
struct QueueNode<T> {
    next: Link<T>,
    item: Option<T>,
}

// The type definition of Queue (based on a linked list)
pub struct Queue<T> {
    // (1) point to the first node in the queue (2) None when the queue is empty
    head: Link<T>,
    // (1) point to the last node in the queue  (2) None when the queue is empty
    tail: Link<T>,
    // number of elements in the queue
    n: usize,
}

impl<T> Queue<T> {
    /*
        Create an empty queue.

                    ----------
      queue ----->  head: None
                    tail: None
                    n   :  0
                    -----------
     */
    pub fn new() -> Self {
        Queue { head: None, tail: None, n: 0 }
    }

    /*
        Add one node at the tail of the queue.

                    ----------            ----------         ----------
      queue ----->  head         ------>     next      ------>  next: None
                    tail                     item               item
                    n                     ----------         ----------
                                                                ^
                                                                queue.tail

                                                    ----------
                                    node ---->      next  None
                                                    item
                                                    ----------
     */
    pub fn enqueue(&mut self, item: T) {
        // The new node is inserted as the last node in the queue
        let node = Rc::new(RefCell::new(QueueNode { next: None, item: Some(item) }));
        // Test whether the queue is empty
        match self.tail.take() {
            None => {
                self.head = Some(node.clone());
            }
            Some(old_tail) => {
                old_tail.borrow_mut().next = Some(node.clone());
            }
        }
        self.tail = Some(node);
        // increase the number of nodes by 1
        self.n += 1;
    }

    /*
        Remove the first node from the queue.

                    ----------            ----------         ----------
      queue ----->  head         ------>     next      ------>  next: None
                    tail                     item               item
                    n                     ----------         ----------
                                           ^                    ^
                                           node                 queue.tail
     */
    pub fn dequeue(&mut self) -> T {
        assert!(!self.is_empty());
        // let node be the first node
        let node = self.head.take().unwrap();
        // remove the first node from the queue
        self.head = node.borrow_mut().next.take();
        // If the queue becomes empty after dequeue(),
        // we also need to set tail to be None
        if self.head.is_none() {
            self.tail = None;
        }
        // decrease the number of nodes by 1
        self.n -= 1;
        // take out the data; the node itself is freed when the last Rc goes away
        let item = node.borrow_mut().item.take().unwrap();
        item
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
}

impl<T: Clone> Queue<T> {
    #[allow(dead_code)]
    pub fn peek(&self) -> T {
        assert!(!self.is_empty());
        self.head.as_ref().unwrap().borrow().item.clone().unwrap()
    }
}

impl<T: fmt::Pointer> Queue<T> {
    // for debugging
    #[allow(dead_code)]
    pub fn print(&self) {
        print!("Queue: ");
        let mut cur = self.head.clone();
        while let Some(node) = cur {
            {
                let b = node.borrow();
                print!("{:p}", *b.item.as_ref().unwrap());
            }
            cur = node.borrow().next.clone();
            if cur.is_some() {
                print!(" --> ");
            }
        }
        println!();
    }
}

impl<T> Drop for Queue<T> {
    /*
        Release the heap space occupied by the queue (iteratively).
                    ----------            ----------         ----------
      queue ----->  head         ------>     next      ------>  next      .....
                                           ^                  ^
                                           cur                tmp
     */
    fn drop(&mut self) {
        self.tail = None;
        let mut cur = self.head.take();
        while let Some(node) = cur {
            cur = node.borrow_mut().next.take();
        }
    }
}
