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
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, v)), ());
    }
}
pub fn write_through_0(mut p: Ptr<i32>) {
    p.write(42);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        ()
    ));
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), (10));
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), (20));
    let mut p: Ptr<CxxVector<i32>> = (v.as_pointer());
    let mut a: i32 = (({ (*p.upgrade().deref()).element((0_usize)) }).read());
    ({ (*p.upgrade().deref()).element((1_usize)) }).write(30);
    object!(h, Holder::constructor_1());
    CxxVector::push_back((field_ptr!(h.as_pointer(), v)).bind_lvalue(), (40));
    CxxVector::push_back((field_ptr!(h.as_pointer(), v)).bind_lvalue(), (50));
    let mut hp: Ptr<Holder> = (h.as_pointer());
    let mut b: i32 = (({ ((*hp.upgrade().deref()).v).element((0_usize)) }).read());
    ({ ((*hp.upgrade().deref()).v).element((1_usize)) }).write(60);
    assert!((a == 10));
    assert!(((({ (*p.upgrade().deref()).element((1_usize)) }).read()) == 30));
    assert!((b == 40));
    assert!(((({ ((*hp.upgrade().deref()).v).element((1_usize)) }).read()) == 60));
    ({ write_through_0(({ (*p.upgrade().deref()).at((0_usize)) })) });
    assert!(((({ (*p.upgrade().deref()).element((0_usize)) }).read()) == 42));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
