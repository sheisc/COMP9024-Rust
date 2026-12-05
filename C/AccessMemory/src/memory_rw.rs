//! Memory Read/Write: for explaining low-level pointer arithmetic.
//!
//! An address is just an integer (MmInt64). We cast it back to a typed raw pointer
//! and dereference it. This is inherently `unsafe` in Rust: the caller must guarantee that
//! `address` is valid, properly aligned and points to an object of the given size.
#![allow(dead_code)]

// assume size_of::<i64>() == 8, ...
// With the keyword `type`, we can give a type (e.g., i8) a new name (e.g., MmInt8).
pub type MmInt8 = i8;
pub type MmInt16 = i16;
pub type MmInt32 = i32;
pub type MmInt64 = i64;

/// read one byte (8 bits) from the memory block at the specified address
pub unsafe fn memory_read8(address: MmInt64) -> MmInt8 {
    let cptr = address as *const MmInt8;
    *cptr
}

/// read two bytes (16 bits) from the memory block at the specified address
pub unsafe fn memory_read16(address: MmInt64) -> MmInt16 {
    let sptr = address as *const MmInt16;
    *sptr
}

/// read four bytes (32 bits) from the memory block at the specified address
pub unsafe fn memory_read32(address: MmInt64) -> MmInt32 {
    let iptr = address as *const MmInt32;
    *iptr
}

/// read eight bytes (64 bits) from the memory block at the specified address
pub unsafe fn memory_read64(address: MmInt64) -> MmInt64 {
    let lptr = address as *const MmInt64;
    *lptr
}

/// write the 8-bit data to the memory block at the specified address
pub unsafe fn memory_write8(address: MmInt64, val: MmInt8) {
    let cptr = address as *mut MmInt8;
    *cptr = val;
}

/// write the 16-bit data to the memory block at the specified address
pub unsafe fn memory_write16(address: MmInt64, val: MmInt16) {
    let sptr = address as *mut MmInt16;
    *sptr = val;
}

/// write the 32-bit data to the memory block at the specified address
pub unsafe fn memory_write32(address: MmInt64, val: MmInt32) {
    let iptr = address as *mut MmInt32;
    *iptr = val;
}

/// write the 64-bit data to the memory block at the specified address
pub unsafe fn memory_write64(address: MmInt64, val: MmInt64) {
    let lptr = address as *mut MmInt64;
    *lptr = val;
}
