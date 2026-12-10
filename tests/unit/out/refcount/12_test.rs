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
    object!(v, CxxVector<CxxVector<i32>>, |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        let __tmp_0: Value<CxxVector<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_1: Value<CxxVector<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                {
                    Constructor::constructor((__tmp_1.as_pointer()), (10_usize,));
                };
                __tmp_0.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
