extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a: Ptr<i32>) -> Ptr<i32> {
    return (a).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, std_vector_int__std_allocator_int__, |v| {
        Constructor::constructor(
            Ptr::clone(&v.clone()),
            (
                (Rc::new(RefCell::new(CxxInitializerList::new([1, 2]))).as_pointer())
                    .bind_parameter_object(),
            ),
        )
    });
    let b: Ptr<i32> = ({ foo_0(CxxVector::begin((v.as_pointer()).bind_lvalue()).iter_deref()) });
    CxxVector::clear((v.as_pointer()).bind_lvalue());
    return (b.read());
}
pub fn __cpp2rust_init_globals() {}
