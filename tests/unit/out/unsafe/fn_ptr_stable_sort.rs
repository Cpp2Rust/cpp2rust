#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Item {
    pub key: i32,
    pub value: i32,
}
pub unsafe fn Compare_0(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = (a.as_ptr() as *const Item);
    let b = (b.as_ptr() as *const Item);
    return (((*a).key) < ((*b).key));
}
pub unsafe fn CompareDesc_1(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = (a.as_ptr() as *const Item);
    let b = (b.as_ptr() as *const Item);
    return (((*a).key) > ((*b).key));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Item>), |v| Constructor::construct((v), ()));
    CxxVector::push_back((&mut v).bind_lvalue(), (Item { key: 3, value: 30 }));
    CxxVector::push_back((&mut v).bind_lvalue(), (Item { key: 1, value: 10 }));
    CxxVector::push_back((&mut v).bind_lvalue(), (Item { key: 2, value: 20 }));
    stable_sort(
        (&mut ((v).begin())).bind_parameter_object(),
        (&mut ((v).end())).bind_parameter_object(),
        (&mut (Some(
            Compare_0 as unsafe fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool,
        )))
            .bind_parameter_object(),
    );
    assert!((((*(v).element((0_usize))).key) == (1)));
    assert!((((*(v).element((1_usize))).key) == (2)));
    assert!((((*(v).element((2_usize))).key) == (3)));
    stable_sort(
        (&mut ((v).begin())).bind_parameter_object(),
        (&mut ((v).end())).bind_parameter_object(),
        (&mut (Some(
            CompareDesc_1 as unsafe fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool,
        )))
            .bind_parameter_object(),
    );
    assert!((((*(v).element((0_usize))).key) == (3)));
    assert!((((*(v).element((1_usize))).key) == (2)));
    assert!((((*(v).element((2_usize))).key) == (1)));
    assert!(
        ({
            let _a: *const Item = &(*(v).element((2_usize)));
            let _b: *const Item = &(*(v).element((0_usize)));
            (Compare_0)(LvalueRef::bind(_a), LvalueRef::bind(_b))
        })
    );
    return 0;
}
impl IsNothrowMoveConstructible for Item {
    type Type = TrueType;
}
impl IsCopyConstructible for Item {
    type Type = TrueType;
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
