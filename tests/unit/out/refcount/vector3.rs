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
    object!(v, std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int____, |v| DefaultConstructible::default_constructor(Ptr::clone(&v.clone())) );
    CxxVector::resize((v.as_pointer()).bind_lvalue(), 2_usize);
    CxxVector::resize(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    );
    CxxVector::resize(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        1_usize,
    );
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )
    .write(1);
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )
    .write(5);
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        0_usize,
    )
    .write(6);
    'loop_: for v2 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let v2: Ptr<CxxVector<i32>> = v2.iter_deref();
        'loop_: for i in IterRange::new(
            CxxVector::begin(((v2).clone()).bind_lvalue()),
            CxxVector::end(((v2).clone()).bind_lvalue()),
        ) {
            let i: Ptr<i32> = i.iter_deref();
            i.with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    'loop_: for v2 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        let v2: Ptr<CxxVector<i32>> = v2.iter_deref();
        'loop_: for i in IterRange::new(
            CxxVector::begin(((v2).clone()).bind_lvalue()),
            CxxVector::end(((v2).clone()).bind_lvalue()),
        ) {
            let mut i: i32 = (i.iter_deref().read());
            printf!(b"%d\n", (i + 3));
        }
    }
    'loop_: for v2 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind_lvalue()),
        CxxVector::end((v.as_pointer()).bind_lvalue()),
    ) {
        object!(v2, std_vector_int__std_allocator_int__, |v2| {
            CopyConstructible::copy_constructor(
                Ptr::clone(&v2.clone()),
                (v2.iter_deref()).bind_lvalue_const(),
            )
        });
        'loop_: for i in IterRange::new(
            CxxVector::begin((v2.as_pointer()).bind_lvalue()),
            CxxVector::end((v2.as_pointer()).bind_lvalue()),
        ) {
            let mut i: i32 = (i.iter_deref().read());
            printf!(b"%d\n", i);
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
