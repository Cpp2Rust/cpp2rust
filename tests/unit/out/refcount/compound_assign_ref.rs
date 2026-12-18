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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(10))).as_pointer()).bind_rvalue(),
    );
    {
        (CxxVector::front((v.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 5)
    };
    assert!(
        (((CxxVector::front((v.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 15)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
