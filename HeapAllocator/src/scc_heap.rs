/***************************************************************************************
                A customized heap allocator.

  (1) Based on a free memory-block list (i.e., a singly linked list)

  (2) Some low-level pointer arithmetic involved.

  (3) fn our_malloc(&mut self, size: HeapSize) -> *mut u8

  (4) fn our_free(&mut self, addr: *mut u8)

  (5) Please complete the code in Q1-Q10.

  (6) Refer to the comments in main.rs for an overview.

  The whole point of this program is low-level memory management, so raw pointers and
  `unsafe` are used deliberately inside this module. All pointers handed out point into
  the private `heap` array, which lives as long as the SccHeap object.
                                                                COMP9024
 ***************************************************************************************/
use std::ptr;

pub type HeapSize = u64;

const HEAP_SIZE: usize = 4 * 1024;

const RESIDUE: HeapSize = 8;

const ALIGN: u32 = 3;
// Round s up to a multiple of 8 (1 << ALIGN)
const fn round(s: HeapSize) -> HeapSize {
    (((1 << ALIGN) - 1) + s) & !((1 << ALIGN) - 1)
}

const SIZE_OF_HEAP_SIZE: usize = std::mem::size_of::<HeapSize>();

// The heap space used via our_malloc() and our_free(), 8-byte aligned like `static char heap[]` in C.
#[repr(C, align(8))]
struct HeapArea([u8; HEAP_SIZE]);

// Represents a free memory block in the linked list.
#[repr(C)]
struct HeapMemBlock {
    // The size of the memory block managed, including the 'next' field, but excluding the 'size' field.
    size: HeapSize,
    // Pointing to its successor
    next: *mut HeapMemBlock,
}

pub struct SccHeap {
    // use it as heap space (owned; obtained via Box::into_raw and freed in Drop)
    heap: *mut HeapArea,
    // head of the free memory-block list (sorted by ascending addresses)
    first: *mut HeapMemBlock,
}

impl SccHeap {
    // Initialize the heap allocator
    pub fn new() -> Self {
        let heap = Box::into_raw(Box::new(HeapArea([0; HEAP_SIZE])));
        let first = heap as *mut HeapMemBlock;
        // SAFETY: `heap` is a valid, 8-byte aligned allocation of HEAP_SIZE bytes.
        unsafe {
            // excluding the memory occupied by the 'size' field
            (*first).size = (HEAP_SIZE - SIZE_OF_HEAP_SIZE) as HeapSize;
            (*first).next = ptr::null_mut();
        }
        SccHeap { heap, first }
    }

    /*
      1. our_malloc() allocates @size bytes and returns a pointer to the allocated memory.

      2. The memory allocated is not initialized.
     */
    pub fn our_malloc(&mut self, size: HeapSize) -> *mut u8 {
        if size == 0 {
            return ptr::null_mut();
        }
        let aligned_size = round(size);

        let mut pre: *mut HeapMemBlock = ptr::null_mut();
        let mut cur = self.first;
        // SAFETY: every node in the free list lies inside `self.heap`.
        unsafe {
            while !cur.is_null() {
                if (*cur).size >= aligned_size {
                    if (*cur).size >= aligned_size + RESIDUE + SIZE_OF_HEAP_SIZE as HeapSize {
                        /*
                        When the memory block is large enough after cutting,
                            just cut (aligned_size + sizeof(HeapSize)) bytes of memory from the end of the block.

                            (1) aligned_size bytes of memory will be returned and used as heap memory.

                            (2) sizeof(HeapSize) bytes of memory will be used to
                                save the size of memory returned (i.e., aligned_size).

                                In this way, when the allocated memory is returned via our_free(addr),
                                our heap allocator can know its size (i.e., aligned_size).

                        Q1. Reset cur->size to be (cur->size - aligned_size - sizeof(HeapSize)).
                        Q2. Let p be (cur as *mut u8).add(cur->size + sizeof(HeapSize)) as *mut HeapSize,
                            i.e., skipping the HeapMemBlock managed by cur.
                        Q3. Save the value of aligned_size into the memory location pointed to by p.
                         */

                        ////////////////////////////////////////////////////////////////////////////////////
                        //
                        //    Please read the above comments first and then complete the following code.
                        //
                        ////////////////////////////////////////////////////////////////////////////////////

                        // Q1. ___________________
                        // Q2. ___________________
                        let p: *mut HeapSize = ptr::null_mut();
                        // Q3. ___________________

                        return p.wrapping_add(1) as *mut u8;
                    } else {
                        /*
                        When the memory block is not large, no cutting is performed any more.
                        Just remove cur from the linked list.

                        If pre is NULL (i.e., cur is the first node in the list),
                            reset first (i.e., the original second node now becomes the first node)
                        else
                            let cur's successor be pre's successor.
                         */
                        if pre.is_null() {
                            self.first = (*self.first).next;
                        } else {
                            (*pre).next = (*cur).next;
                        }
                        return (cur as *mut u8).add(SIZE_OF_HEAP_SIZE);
                    }
                }
                pre = cur;
                cur = (*cur).next;
            }
        }
        ptr::null_mut()
    }

    /*
        If the two nodes are adjacent,
          merge them into one node.

        SAFETY: both pointers must be valid nodes inside the heap.
     */
    unsafe fn merge_if_adjacent(mut one: *mut HeapMemBlock, mut two: *mut HeapMemBlock) {
        if one > two {
            std::mem::swap(&mut one, &mut two);
        }
        let cptr = one as *mut u8;
        if cptr.add((*one).size as usize + SIZE_OF_HEAP_SIZE) == two as *mut u8 {
            /*
                When @two is merged into @one,
                sizeof(HeapSize) bytes of memory space occupied by its field 'size'
                can be released and used as heap space.

                So, we have
                    one->size += two->size + sizeof(heap_size_t);
             */
            (*one).size += (*two).size + SIZE_OF_HEAP_SIZE as HeapSize;
            (*one).next = (*two).next;
        }
    }

    /*
      our_free() frees the memory space pointed to by @addr,
      which must have been returned by a previous call to our_malloc().

      If addr is NULL, no operation is performed.
     */
    pub fn our_free(&mut self, addr: *mut u8) {
        if addr.is_null() {
            return;
        }
        // SAFETY: addr was returned by our_malloc(), so it is preceded by its 'size' field
        // and lies inside `self.heap`.
        unsafe {
            let p = addr as *mut HeapSize;
            // Let freed_node point to the memory block
            let freed_node = p.sub(1) as *mut HeapMemBlock;
            // Initialize its next field to be NULL.
            (*freed_node).next = ptr::null_mut();
            /*
                        WARNING

                The field freed_node->size has already been set to 'aligned_size' in our_malloc()
                and it will be used in merge_if_adjacent().
             */

            // If the free memory block list is empty, then just need to insert the node
            if self.first.is_null() {
                self.first = freed_node;
                return;
            }
            /*
            1. When the control flow gets here, we are sure that 'first' is not NULL

            2. The linked list is sorted by ascending memory block addresses (from low to high).

            3. The following loop tries to insert the freed_node into the linked list.
             */
            let mut pre: *mut HeapMemBlock = ptr::null_mut();
            let mut cur = self.first;
            while !cur.is_null() {
                if cur > freed_node {
                    // The insert point found
                    if pre.is_null() {
                        /*
                        When pre is NULL (no predecessor node),
                            cur is the first node in the list.

                        Q4. Let the freed_node be the new first node.
                        Q5. Let cur be the successor of freed_node
                        Q6. Merge freed_node and cur if they are adjacent
                         */
                        ////////////////////////////////////////////////////////////////////////////////////
                        //
                        //    Please read the above comments first and then complete the following code (Q4-Q6).
                        //
                        ////////////////////////////////////////////////////////////////////////////////////

                        // Q4. ___________________
                        // Q5. ___________________
                        // Q6. ___________________
                    } else {
                        /*
                        When pre is not NULL,
                            cur is not the first node in the list.

                        Let us insert freed_node into the position between pre and cur.

                        Q7. Let freed_node be the successor of pre
                        Q8. Let cur be the successor of freed_node
                        Q9. Merge freed_node and cur if they are adjacent
                        Q10. Merge pre and freed_node if they are adjacent
                         */
                        ////////////////////////////////////////////////////////////////////////////////////
                        //
                        //    Please read the above comments first and then complete the following code (Q7-Q10).
                        //
                        ////////////////////////////////////////////////////////////////////////////////////

                        // Q7. ___________________
                        // Q8. ___________________
                        // Q9. ___________________
                        // Q10. __________________
                    }
                    return;
                }
                pre = cur;
                cur = (*cur).next;
            }
            /*
                1. When the control flow reaches here, it means that
                no insert point has been found in the above loop.

                2. It also means the freed_node should be inserted at the end of the linked list.
                (i.e., its memory address is larger than that of any node in the list).

                3. The pointer variable 'pre' must point to the last node of the linked list
                after the above loop.
             */
            assert!(!pre.is_null());
            (*pre).next = freed_node;
            Self::merge_if_adjacent(pre, freed_node);
        }
    }

    /*
      For testing.
     */
    pub fn print_list(&self) {
        let mut cur = self.first;
        // SAFETY: every node in the free list lies inside `self.heap`.
        unsafe {
            while !cur.is_null() {
                print!("[{:p},{}]", cur, (*cur).size);
                if !(*cur).next.is_null() {
                    print!("-->");
                } else {
                    println!();
                }
                cur = (*cur).next;
            }
        }
    }

    // In the C version, the macro USE_OUR_MALLOC_FREE selects OurMalloc()/OurFree()
    // instead of malloc()/free() in the C library. Only our own allocator is used here.
    pub fn scc_malloc(&mut self, size: HeapSize) -> *mut u8 {
        self.our_malloc(size)
    }

    pub fn scc_free(&mut self, addr: *mut u8) {
        self.our_free(addr)
    }
}

impl Drop for SccHeap {
    fn drop(&mut self) {
        // SAFETY: `heap` was created by Box::into_raw() in new() and is released only once.
        unsafe { drop(Box::from_raw(self.heap)) };
    }
}
