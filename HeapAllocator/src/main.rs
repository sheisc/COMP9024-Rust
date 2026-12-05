/******************************************************************************************

1. We can run the following commands in CSE VLAB.

    HeapAllocator$ make

    HeapAllocator$ ./main


2. If everything goes well, we will see the output as follows.
   The addresses might differ due to Address Space Layout Randomization (ASLR).

[0x55797dcdc040,4088]

************** SccMalloc() *****************

void * ptr16 = SccMalloc(16)

	[0x55797dcdc040,4064]

void * ptr32 = SccMalloc(32)

	[0x55797dcdc040,4024]

void * ptr48 = SccMalloc(48)

	[0x55797dcdc040,3968]

void * ptr64 = SccMalloc(64)

	[0x55797dcdc040,3896]

void * ptr80 = SccMalloc(80)

	[0x55797dcdc040,3808]

************** SccFree() *****************

SccFree(ptr32)

	[0x55797dcdc040,3808]-->[0x55797dcdd000,32]

SccFree(ptr64)

	[0x55797dcdc040,3808]-->[0x55797dcdcf80,64]-->[0x55797dcdd000,32]

SccFree(ptr16)

	[0x55797dcdc040,3808]-->[0x55797dcdcf80,64]-->[0x55797dcdd000,56]

SccFree(ptr48)

	[0x55797dcdc040,3808]-->[0x55797dcdcf80,184]

SccFree(ptr80)

	[0x55797dcdc040,4088]

 ******************************************************************************************/
mod scc_heap;

use scc_heap::SccHeap;

/*
    The C version uses token pasting ('##') in the macros ALLOC(n) and FREE(n)
    to create variable names such as ptr16.
    Here, the variable name and the size are passed separately to macro_rules! macros.
 */
macro_rules! alloc {
    ($heap:ident, $ptr:ident, $n:expr) => {
        print!("\nvoid * ptr{} = SccMalloc({})\n\n\t", $n, $n);
        let $ptr = $heap.scc_malloc($n);
        $heap.print_list();
    };
}

macro_rules! free {
    ($heap:ident, $ptr:ident, $n:expr) => {
        print!("\nSccFree(ptr{})\n\n\t", $n);
        $heap.scc_free($ptr);
        $heap.print_list();
    };
}

fn main() {
    let mut heap = SccHeap::new();
    heap.print_list();

    print!("\n************** SccMalloc() *****************\n");
    alloc!(heap, ptr16, 16);
    alloc!(heap, ptr32, 32);
    alloc!(heap, ptr48, 48);
    alloc!(heap, ptr64, 64);
    alloc!(heap, ptr80, 80);

    print!("\n************** SccFree() *****************\n");

    free!(heap, ptr32, 32);
    free!(heap, ptr64, 64);
    free!(heap, ptr16, 16);
    free!(heap, ptr48, 48);
    free!(heap, ptr80, 80);
}
