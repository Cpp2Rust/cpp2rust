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
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl Outer {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(self, values)),
            ((field_ptr!(_a0, values)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, values)), ());
    }
}
pub fn make_0(__return: Ptr<Outer>) {
    {
        Constructor::construct(
            (field_ptr!(__return.clone(), values)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])))).decay()),
                4,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct H {
    #[offset(0)]
    pub last: i32,
}
impl H {
    pub fn constructor_1(self: Ptr<Self>, values: LvalueRef<Const<CxxVector<i32>>>) {
        let values = values.as_pointer();
        field!(self, last).write(
            (CxxVector::element_const(((values).clone()).bind_lvalue_const(), (3_usize)).read()),
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(h, (H), |h| {
        temporary!(__tmp_1: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        H::constructor_1(
            h.clone(),
            LvalueRef::bind(
                (match temporary!(__tmp_1, ({ make_0(__tmp_1.as_pointer(),) })) {
                    __tmp_0 => field_ptr!(__tmp_0, values),
                }),
            ),
        )
    });
    printf!(b"%d\n", { (*h.borrow()).last });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
