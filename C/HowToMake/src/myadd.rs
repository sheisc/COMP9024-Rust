/********************************************************************
 Modules instead of header files

   In C, declarations are shared via header files (myadd.h) and an include
   guard (#ifndef MYADD_H ...) is needed to avoid the problem of double inclusion:
   main.c includes "myadd.h" and "main.h", and main.h includes "myadd.h" again.
   Without the guard, gcc reports "redefinition of 'struct BiTree'".

   In Rust, there are no textual includes. A module is declared once (`mod myadd;`
   in main.rs) and used anywhere via `use`, so there is no double-inclusion problem
   and no need for include guards.

   Definitions of types (e.g., BiTree) and functions both live in the module.
 ********************************************************************/
#![allow(dead_code)]

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

// definitions of a type can be put in the module
pub struct BiTree {
    pub left: Option<Box<BiTree>>,
    pub right: Option<Box<BiTree>>,
    pub val: i64,
}
