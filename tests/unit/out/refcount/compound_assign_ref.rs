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
    object!(v, CxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        temporary!(__tmp_0: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(10)));
                __tmp_0.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        CxxVector::front((v.as_pointer()).bind_lvalue()).with_mut(|__v| *__v = *__v + 5)
    };
    assert!(((CxxVector::front((v.as_pointer()).bind_lvalue()).read()) == 15));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
