//! A vector template.
//!
//! In C, the template is emulated with macros (VectorDeclaration/VectorDefinition) that
//! paste the element type into struct and function names (longVector, longVectorAdd, ...).
//! In Rust, generics give us compile-time polymorphism with full type checking:
//! `Vector<i64>` and `Vector<f64>` are monomorphised by the compiler, just like the macro
//! expansions in C.
#![allow(dead_code)]

/// Vectors are sequence containers representing arrays that can change in size.
pub struct Vector<T: Copy + Default> {
    capacity: usize,
    count: usize,
    items: Box<[T]>,
}

impl<T: Copy + Default> Vector<T> {
    /// CreateVector(type)(): allocate a vector with `initial_size` slots
    pub fn new(initial_size: usize) -> Self {
        Vector {
            capacity: initial_size,
            count: 0,
            items: vec![T::default(); initial_size].into_boxed_slice(),
        }
    }

    /// Double the capacity, copying the old items into the new buffer.
    fn increase_capacity(&mut self) {
        let mut new_items = vec![T::default(); self.capacity * 2].into_boxed_slice();
        new_items[..self.capacity].copy_from_slice(&self.items);
        self.capacity *= 2;
        self.items = new_items;
    }

    /// Insert `element` at `index`, shifting later elements to the right.
    pub fn add(&mut self, index: usize, element: T) {
        assert!(index <= self.count);
        if self.capacity == self.count {
            self.increase_capacity();
        }
        let mut i = self.count;
        while i > index {
            self.items[i] = self.items[i - 1];
            i -= 1;
        }
        self.items[index] = element;
        self.count += 1;
    }

    pub fn append(&mut self, element: T) {
        self.add(self.count, element);
    }

    /// Remove and return the element at `index`, shifting later elements to the left.
    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.count);
        let element = self.items[index];
        for i in index + 1..self.count {
            self.items[i - 1] = self.items[i];
        }
        self.count -= 1;
        element
    }

    pub fn get(&self, index: usize) -> T {
        assert!(index < self.count);
        self.items[index]
    }

    /// Replace the element at `index`, returning the old one.
    pub fn set(&mut self, index: usize, element: T) -> T {
        assert!(index < self.count);
        std::mem::replace(&mut self.items[index], element)
    }

    pub fn size(&self) -> usize {
        self.count
    }
}

// ReleaseVector(type)() is not needed: memory is freed automatically when a Vector is dropped.

/// The C version instantiates the template with a type-specific initial size:
///     VectorDefinition(long, 64);  VectorDefinition(double, 32);
/// `vector_definition!` mirrors that by generating a named constructor per type.
macro_rules! vector_definition {
    ($name:ident, $t:ty, $initial:expr) => {
        pub fn $name() -> Vector<$t> {
            Vector::<$t>::new($initial)
        }
    };
}

vector_definition!(create_long_vector, i64, 64);
vector_definition!(create_double_vector, f64, 32);
