/****************************************************************************************
                How to access memory (Rust port of COMP9024/C/AccessMemory)

    1.  Types

            Primary Types:
                        i8 (char), i16 (short), i32 (int), i64 (long), f64 (double), f32 (float), ...

            Aggregate Types:
                        array, struct

            Pointer Types:
                        *const T / *mut T (raw pointers), &T / &mut T (references)

    2.  Access memory via variable names (for accessing global/local variables)

         For simplicity, we only take global variables (`static mut`) as an example.

    3.  Access memory via pointer variables (for accessing global/local/heap variables)

         The object allocated on heap (e.g. via Box::new()) does not have any name.
         But the pointer variable 'ptr', which points to the heap object, has a name.

                        --------------
         ptr ------>     heap object
                        --------------

    4.  Low-level pointer arithmetic via memory_read64() and memory_write64()

         Low-level pointer arithmetic is essentially integer arithmetic,
         with the challenge lying in the type of the pointer (*T)
         and the size of T, determined by size_of::<T>().

    NOTE: Safe Rust forbids most of this. Every access to a `static mut` and every
    dereference of a raw pointer must be inside an `unsafe` block. This program
    deliberately uses `unsafe` because its whole point is to demonstrate raw memory access.
    All accesses go through raw pointers (addr_of!/addr_of_mut!) so that no references
    to mutable statics are created.

    5.  Tested on a 64-bit system (Intel x86_64).

                                                                    COMP9024
 ******************************************************************************************/
#![allow(non_upper_case_globals)]

mod memory_rw;

use memory_rw::*;
use std::mem::{offset_of, size_of};
use std::ptr::{addr_of, addr_of_mut};

const N: usize = 4;

/*************************************************************
    Primary types (Var: variable)
 *************************************************************/
static mut cVar: u8 = b'A';
static mut sVar: i16 = 28;
static mut iVar: i32 = 5;
static mut lVar: i64 = 2024;
static mut dfVar: f64 = 3.14;

/*
    Pointer variables which point to primary types

    addr_of_mut!(x) is the Rust analogue of the C address operator &x for raw pointers.

                    ---------
    pCharVar ---->   'A'
                    ---------
                    cVar
    ... (same for sVar, iVar, lVar, dfVar)
 */
static mut pCharVar: *mut u8 = addr_of_mut!(cVar);
static mut pShortVar: *mut i16 = addr_of_mut!(sVar);
static mut pIntVar: *mut i32 = addr_of_mut!(iVar);
static mut pLongVar: *mut i64 = addr_of_mut!(lVar);
static mut pDoubleVar: *mut f64 = addr_of_mut!(dfVar);

/*
    array

    Memory Layout:
            --------------------------
             Access Name     Value
            --------------------------
             arr[3]           40
             arr[2]           30
             arr[1]           20
             arr[0]           10
            ------------------------
                  [i32; 4] arr
 */
static mut arr: [i32; N] = [10, 20, 30, 40];

/*
    struct  (#[repr(C)] gives the same layout as in C)

     ------------------------
     FieldName  FieldOffset
     ------------------------
     day         0
     month       4
     year        8
     ------------------------
       struct Date
 */
#[repr(C)]
struct Date {
    day: i32,
    month: i32,
    year: i64,
}
static mut date: Date = Date { day: 28, month: 5, year: 2024 };

/*
                    -------------
                      arr[3]
                      arr[2]
                      arr[1]
    pArr -------->    arr[0]
                    -------------

                    --------------------------------
                    FieldName  FieldOffset   Value
                    --------------------------------
   pDate ----->     day         0            28
                    month       4            5
                    year        8            2024
                    --------------------------------
 */
static mut pArr: *mut i32 = addr_of_mut!(arr) as *mut i32;
static mut pDate: *mut Date = addr_of_mut!(date);

fn access_memory_by_variable_names() {
    println!("\n\n*************** AccessMemoryByVariableNames() ***************\n\n");
    unsafe {
        // access primary types
        println!("cVar == {} ", cVar as char);
        println!("sVar == {} ", sVar);
        println!("iVar == {} ", iVar);
        println!("lVar == {} ", lVar);
        println!("dfVar == {:.6} \n", dfVar);

        // access an array
        let a = addr_of!(arr);
        let len = (*a).len();
        for i in 0..len {
            println!("arr[{}] == {}", i, (*a)[i]);
            // *(arr + i) is equivalent to arr[i]: pointer arithmetic on the first element
            println!("*(arr + {}) == {}\n", i, *(a as *const i32).add(i));
        }
        println!();

        // access each field of the struct
        println!("date.day == {} ", date.day);
        println!("date.month == {} ", date.month);
        println!("date.year == {} \n", date.year);

        println!("\n\n***** Low-level pointer arithmetic in accessing arr[i] and *(arr + i), where arr is an array *******\n\n");
        let addr_of_arr = addr_of!(arr) as MmInt64;
        // arr[0]
        let value = memory_read32(addr_of_arr);
        println!("MM_INT_64 addrOfArr = (MM_INT_64) &arr[0];");
        println!("MM_INT_32 value = MemoryRead32(addrOfArr);");
        println!("value == arr[0] == {}", value);

        println!("\n\n***** Low-level pointer arithmetic in accessing date.day, date.month, and date.year *******\n\n");
        let addr_of_date = addr_of!(date) as MmInt64;
        println!("MM_INT_64 addrOfDate = (MM_INT_64)(&date);\n");

        // date.day is at offset 0
        let mut offset = offset_of!(Date, day) as MmInt64;
        let day = memory_read32(addr_of_date + offset);
        println!("date.day: MemoryRead32(addrOfDate + {}) == {} ", offset, day);
        // addrOfDate + 4
        offset = offset_of!(Date, month) as MmInt64;
        let month = memory_read32(addr_of_date + offset);
        println!("date.month: MemoryRead32(addrOfDate + {}) == {} ", offset, month);
        // addrOfDate + 8
        offset = offset_of!(Date, year) as MmInt64;
        let year = memory_read64(addr_of_date + offset);
        println!("date.year: MemoryRead64(addrOfDate + {}) == {} ", offset, year);
    }
}

fn access_memory_by_pointer_variables() {
    println!("\n\n*************** AccessMemoryByPointerVariables() ***************\n\n");
    unsafe {
        // access primary types
        println!("cVar == *pCharVar == {} ", *pCharVar as char);
        println!("sVar == *pShortVar == {} ", *pShortVar);
        println!("iVar == *pIntVar == {} ", *pIntVar);
        println!("lVar == *pLongVar == {} ", *pLongVar);
        println!("dfVar == *pDoubleVar == {:.6} \n", *pDoubleVar);

        // access an array
        for i in 0..N {
            // pArr[i] is equivalent to *(pArr + i), where pArr is a pointer variable.
            println!("pArr[{}] == {}", i, *pArr.add(i));
            println!("*(pArr + {}) == {}\n", i, *pArr.add(i));
        }
        println!();

        // access each field of the struct
        println!("pDate->day == {} ", (*pDate).day);
        println!("pDate->month == {} ", (*pDate).month);
        println!("pDate->year == {} \n", (*pDate).year);

        println!("\n\n***** Low-level pointer arithmetic in accessing *(pArr + i) and pArr[i], where pArr is a pointer variable *******\n\n");
        let addr_of_p_arr = addr_of!(pArr) as MmInt64;
        // Read the value of 'pArr', i.e., the address of 'arr'
        let addr_of_arr = memory_read64(addr_of_p_arr);
        // arr[0]
        let value = memory_read32(addr_of_arr);
        println!("MM_INT_64 addrOfpArr = (MM_INT_64) (&pArr);");
        println!("MM_INT_64 addrOfArr = MemoryRead64(addrOfpArr);");
        println!("MM_INT_32 value = MemoryRead32(addrOfArr);");
        println!("value == arr[0] == {}", value);

        println!("\n\n***** Low-level pointer arithmetic in accessing pDate->day, pDate->month and pDate->year *******\n\n");
        let addr_of_p_date = addr_of!(pDate) as MmInt64;
        // Read the value of pDate from memory, i.e., the address of 'date'
        let addr_of_date = memory_read64(addr_of_p_date);
        println!("MM_INT_64 addrOfpDate = (MM_INT_64) (&pDate);");
        println!("MM_INT_64 addrOfDate = MemoryRead64(addrOfpDate);\n");

        let mut offset = offset_of!(Date, day) as MmInt64;
        let day = memory_read32(addr_of_date + offset);
        println!("pDate->day: MemoryRead32(addrOfDate + {}) == {} ", offset, day);
        offset = offset_of!(Date, month) as MmInt64;
        let month = memory_read32(addr_of_date + offset);
        println!("pDate->month: MemoryRead32(addrOfDate + {}) == {} ", offset, month);
        offset = offset_of!(Date, year) as MmInt64;
        let year = memory_read64(addr_of_date + offset);
        println!("pDate->year: MemoryRead64(addrOfDate + {}) == {} ", offset, year);
    }
}

/// C-style strlen(): count bytes until the terminating NUL ('\0').
fn strlen(s: &[u8]) -> usize {
    s.iter().position(|&c| c == 0).unwrap_or(s.len())
}

fn test_c_string() {
    println!("\n\n*************** TestCString() ***************\n\n");
    /*
    In C, strings (character arrays) are terminated by the null character '\0' (value zero).
    Rust's &str stores its length instead, so we build NUL-terminated byte strings
    explicitly to mimic C strings. In ASCII, the NUL control code has value 0 (0x00).
    */
    // str points to the first character of "Hello 9024"
    let s: &[u8] = b"Hello 9024\0";
    let str_ptr: *const u8 = s.as_ptr();
    // visit each character in "Hello 9024"
    let mut cptr = str_ptr;
    unsafe {
        while *cptr != 0 {
            print!("{}", *cptr as char);
            cptr = cptr.add(1);
        }
    }
    println!();
    let text = std::str::from_utf8(&s[..strlen(s)]).unwrap();
    // sizeof(str) in C is the size of the pointer (char *)
    println!(
        "\"{}\", sizeof(str) == {}, strlen(str) == {} ",
        text,
        size_of::<*const u8>(),
        strlen(s)
    );

    // character arrays
    let char_buf1: [u8; 9] = *b"CSE@UNSW\0";
    let char_buf2: [u8; 9] = [b'C', b'S', b'E', b'@', b'U', b'N', b'S', b'W', b'\0'];
    let t1 = std::str::from_utf8(&char_buf1[..strlen(&char_buf1)]).unwrap();
    let t2 = std::str::from_utf8(&char_buf2[..strlen(&char_buf2)]).unwrap();
    println!(
        "{}, sizeof(charBuf1) == {}, strlen(charBuf1) == {} ",
        t1,
        size_of::<[u8; 9]>(),
        strlen(&char_buf1)
    );
    println!(
        "{}, sizeof(charBuf2) == {}, strlen(charBuf2) == {}  \n",
        t2,
        size_of::<[u8; 9]>(),
        strlen(&char_buf2)
    );
}

fn test_memory_write() {
    println!("\n\n*************** TestMemoryWrite(): only for explaining low-level pointer arithmetic ***************\n\n");
    unsafe {
        let mut addr: MmInt64;

        addr = addr_of_mut!(cVar) as MmInt64;
        memory_write8(addr, b'B' as MmInt8);
        println!("cVar = {}", *addr_of!(cVar) as char);

        addr = addr_of_mut!(sVar) as MmInt64;
        memory_write16(addr, 29);
        println!("sVar = {}", *addr_of!(sVar));

        addr = addr_of_mut!(iVar) as MmInt64;
        memory_write32(addr, 6);
        println!("iVar = {}", *addr_of!(iVar));

        addr = addr_of_mut!(lVar) as MmInt64;
        memory_write64(addr, 2025);
        println!("lVar = {}", *addr_of!(lVar));
    }
}

fn main() {
    println!("Hello World");

    access_memory_by_variable_names();
    access_memory_by_pointer_variables();
    test_memory_write();
    test_c_string();
}
