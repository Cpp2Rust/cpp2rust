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
    {
        let __tmp_1: Value<CxxVector<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            Constructor::constructor(Ptr::clone(&__tmp_1.as_pointer()), (10_usize,));
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                ((__tmp_0).clone()).bind_rvalue(),
            ),
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
