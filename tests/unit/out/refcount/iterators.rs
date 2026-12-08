extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    'loop_: for c in IterRange::new(
        RandomAccessIterator::Vec(x.decay()),
        RandomAccessIterator::Vec(x.decay().to_last()),
    ) {
        let c: Ptr<i8> = c.iter_deref();
        c.with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    'loop_: for c in IterRange::new(
        RandomAccessIterator::Vec(x.decay()),
        RandomAccessIterator::Vec(x.decay().to_last()),
    ) {
        let c: Ptr<i8> = c.iter_deref();
        printf!(b"%c\n", ((c.read()) as i32));
    }
    'loop_: for c in IterRange::new(
        RandomAccessIterator::Vec(x.decay()),
        RandomAccessIterator::Vec(x.decay().to_last()),
    ) {
        let mut c: i8 = (c.iter_deref().read());
        printf!(b"%c\n", (c as i32));
    }
    object!(v, std_vector_int_ptr__std_allocator_int_ptr__, |v| {
        DefaultConstructible::default_constructor(Ptr::clone(&v.clone()))
    });
    match (Rc::new(RefCell::new(Ptr::alloc(2))).as_pointer(),) {
        (__tmp_0,) => CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ((__tmp_0).clone()).bind_rvalue(),
        ),
    };
    match (Rc::new(RefCell::new(Ptr::alloc(3))).as_pointer(),) {
        (__tmp_1,) => CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ((__tmp_1).clone()).bind_rvalue(),
        ),
    };
    'loop_: for p in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        printf!(b"%d\n", (p.read()));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
