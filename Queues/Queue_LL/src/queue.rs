pub type QueueItem = i64;

// the definition of a node in a linked list
struct QueueNode {
    next: Option<Box<QueueNode>>,
    item: QueueItem,
}

// The type definition of Queue (based on a linked list)
//
// The nodes are owned through the `head` -> `next` -> ... chain of `Box`es.
// `tail` is a non-owning raw pointer to the last node (like `QueueNode *tail` in C),
// which makes QueueEnqueue() O(1). It is only dereferenced while the node it points to
// is still owned by the chain.
pub struct Queue {
    // (1) point to the first node in the queue (2) None when the queue is empty
    head: Option<Box<QueueNode>>,
    // (1) point to the last node in the queue  (2) null when the queue is empty
    tail: *mut QueueNode,
    // number of elements in the queue
    n: usize,
}

impl Queue {
    pub fn print(&self) {
        print!("Queue: ");
        let mut cur = self.head.as_deref();
        while let Some(node) = cur {
            print!("{}", node.item);
            cur = node.next.as_deref();
            if cur.is_some() {
                print!(" --> ");
            }
        }
        println!();
    }

    /*
        Create an empty queue.

                    ----------
                    head: None
                    tail: NULL
                    n   :  0
                    -----------
                   struct Queue
     */
    pub fn new() -> Self {
        Queue {
            head: None,
            tail: std::ptr::null_mut(),
            n: 0,
        }
    }

    /*
        Add one node at the tail of the queue.

                    ----------            ----------         ----------         ----------
      Queue         head         ------>     next      ------>  next      .....   next: None
                    tail                     item               item              item
                    n                     ----------         ----------         ----------
                    -----------
                   struct Queue           QueueNode           QueueNode           QueueNode
                                                                                  ^
                                                                                  ^
                                                                                  ^
                                                                                  self.tail


                                                                    ----------
                                                    node  ---->     next  None
                                                                    item
                                                                    ----------
                                                                    QueueNode
     */
    pub fn enqueue(&mut self, item: QueueItem) {
        // The new node is inserted as the last node in the queue
        let mut node = Box::new(QueueNode { next: None, item });
        let raw: *mut QueueNode = &mut *node;
        // Test whether the queue is empty
        if self.is_empty() {
            self.head = Some(node);
        } else {
            // SAFETY: the queue is not empty, so `tail` points to the last node,
            // which is owned by the chain starting at `head` and is still alive.
            unsafe {
                (*self.tail).next = Some(node);
            }
        }
        // moving the Box does not move the heap node, so `raw` stays valid
        self.tail = raw;
        // increase the number of nodes by 1
        self.n += 1;
    }

    /*
        Remove the first node from the queue.

                    ----------            ----------         ----------         ----------
      Queue         head         ------>     next      ------>  next      .....   next: None
                    tail                     item               item              item
                    n                     ----------         ----------         ----------
                    -----------
                   struct Queue           QueueNode           QueueNode           QueueNode
                                           ^                                        ^
                                           ^                                        ^
                                           ^                                       self.tail
                                           node
     */
    pub fn dequeue(&mut self) -> QueueItem {
        assert!(!self.is_empty());
        // take the first node out of the queue
        let node = self.head.take().expect("non-empty queue");
        // its successor becomes the first node
        self.head = node.next;
        // If the queue becomes empty after dequeue(),
        // we also need to set tail to be NULL
        if self.head.is_none() {
            self.tail = std::ptr::null_mut();
        }
        // decrease the number of nodes by 1
        self.n -= 1;
        // the node's heap space is freed when `node` goes out of scope
        node.item
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    pub fn peek(&self) -> QueueItem {
        assert!(!self.is_empty());
        self.head.as_ref().expect("non-empty queue").item
    }
}

/*
    Release the heap space occupied by the queue.

    Free the nodes iteratively (rather than via the default recursive drop of the Box chain),
    just like ReleaseQueue() in C.
 */
impl Drop for Queue {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
        self.tail = std::ptr::null_mut();
    }
}
