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
    object!(v1, std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int____, |v1| DefaultConstructible::default_constructor(Ptr::clone(&v1.clone())) );
    object!(v2, std_vector_int__std_allocator_int__, |v2| {
        Constructor::constructor(
            Ptr::clone(&v2.clone()),
            (
                (Rc::new(RefCell::new(CxxInitializerList::new([1]))).as_pointer())
                    .bind_parameter_object(),
            ),
        )
    });
    CxxVector::push_back(
        (v1.as_pointer()).bind_lvalue(),
        (v2.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::at(
            (CxxVector::back((v1.as_pointer()).bind_lvalue())).bind_lvalue(),
            0_usize
        )
        .read())
            == 1)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
