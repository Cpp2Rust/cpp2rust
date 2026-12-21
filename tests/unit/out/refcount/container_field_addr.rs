#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl S {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        field!(self, tag).write({ (*_a0.upgrade().deref()).tag });
        Constructor::construct((field_ptr!(self, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, tag).write(0_i32);
        Constructor::construct((field_ptr!(self, v)), ());
    }
}
pub fn add_0(mut v: Ptr<CxxVector<i32>>, k: i32) {
    let k: Value<i32> = Rc::new(RefCell::new(k));
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        (k.as_pointer()).bind_lvalue_const(),
    );
}
pub fn run_1(mut h: Ptr<S>) {
    ({ add_0((field_ptr!(h, v)), h.with(|__s| __s.tag)) });
    let mut pv: Ptr<CxxVector<i32>> = (field_ptr!(h, v));
    CxxVector::push_back_rvalue(
        ((pv).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ((CxxVector::size(((pv).clone()).bind_lvalue_const())) as i32),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    assert!(
        (((CxxVector::size((field_ptr!(h, v)).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((field_ptr!(h, v)).bind_lvalue(), (0_usize)).read()) == 7))
            && ((CxxVector::element((field_ptr!(h, v)).bind_lvalue(), (1_usize)).read()) == 1))
    );
    assert!((h.with(|__s| __s.tag) == 7));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(local, S::constructor_1());
    (*local.borrow_mut()).tag = 7;
    ({ run_1((local.as_pointer())) });
    let mut heap: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        S::constructor_1(__p.clone());
        __p
    };
    field!(heap, tag).write(7);
    ({ run_1((heap).clone()) });
    {
        let __p = heap;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
