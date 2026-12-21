#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn first_0(u: LvalueRef<Const<Option<Value<CxxVector<u8>>>>>) -> Ptr<u8> {
    let u = u.as_pointer();
    return CxxVector::data(({ (*u.upgrade().deref()).as_pointer() }).bind_lvalue());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Option<Value<CxxVector<u8>>>> = Rc::new(RefCell::new(
        ({
            let __p = Ptr::alloc(<CxxVector<u8>>::zero_init());
            Constructor::construct((__p.clone()), ((3_usize),));
            __p
        })
        .to_owned_opt(),
    ));
    let _dtor_v = std::mem::DropGuard::new(v.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let mut p: Ptr<u8> = CxxVector::data(({ (*v.borrow()).as_pointer() }).bind_lvalue());
    elem!(p, 2).write(1_u8);
    elem!(({ first_0(LvalueRef::bind(v.as_pointer()),) }), 0).write(5_u8);
    assert!((((elem!(p, 0).read()) as i32) == 5));
    assert!((((elem!(({ first_0(LvalueRef::bind(v.as_pointer()),) }), 2).read()) as i32) == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
