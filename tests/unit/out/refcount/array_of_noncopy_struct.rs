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
pub struct NonCopy {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
    #[offset(24)]
    pub tag: i32,
}
impl NonCopy {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<NonCopy>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(self, data)),
            ((field_ptr!(_a0, data)).bind_rvalue(),),
        );
        field!(self, tag).write({ (*_a0.upgrade().deref()).tag });
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, data)), ());
        field!(self, tag).write(0);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[NonCopy]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_0 in 0..3 {
        NonCopy::constructor_1(arr.as_pointer().decay().offset(__tmp_0));
    }
    let _dtor_arr = std::mem::DropGuard::new(arr.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    (*arr.borrow_mut())[(0) as usize].tag = 7;
    CxxVector::push_back_rvalue(
        (field_ptr!(arr.decay().offset(1), data)).bind_lvalue(),
        ((Rc::new(RefCell::new(42))).as_pointer()).bind_rvalue(),
    );
    assert!(({ (*arr.borrow())[(0) as usize].tag } == 7));
    assert!(
        (CxxVector::size((field_ptr!(arr.decay().offset(1), data)).bind_lvalue_const()) == 1_usize)
    );
    assert!(
        ((CxxVector::element(
            (field_ptr!(arr.decay().offset(1), data)).bind_lvalue(),
            (0_usize)
        )
        .read())
            == 42)
    );
    assert!(({ (*arr.borrow())[(2) as usize].tag } == 0));
    assert!(
        (CxxVector::size((field_ptr!(arr.decay().offset(2), data)).bind_lvalue_const()) == 0_usize)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
