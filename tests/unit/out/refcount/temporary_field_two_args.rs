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
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl Inner {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Inner>) {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
}
impl Outer {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(self, values)),
            ((field_ptr!(_a0, values)).bind_rvalue(),),
        );
        Inner::constructor_3(
            field_ptr!(self, inner),
            RvalueRef::bind(field_ptr!(_a0, inner)),
        );
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, values)), ());
        Inner::constructor_1(field_ptr!(self, inner));
    }
}
pub fn make_0(__return: Ptr<Outer>) {
    {
        Constructor::construct(
            (field_ptr!(__return.clone(), values)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        {
            Constructor::construct(
                (field_ptr!(field_ptr!(__return.clone(), inner), values)),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])))).decay()),
                    3,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
        };
    };
    return;
}
pub fn two_1(a: LvalueRef<Const<CxxVector<i32>>>, b: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ (CxxVector::element_const(((a).clone()).bind_lvalue_const(), (0_usize)).read()) }
        + { (CxxVector::element_const(((b).clone()).bind_lvalue_const(), (2_usize)).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_1: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                two_1(
                    LvalueRef::bind(
                        (match temporary!(__tmp_1, ({ make_0(__tmp_1.as_pointer(),) })) {
                            __tmp_0 => field_ptr!(__tmp_0, values),
                        }),
                    ),
                    LvalueRef::bind(
                        (match temporary!(__tmp_3, ({ make_0(__tmp_3.as_pointer(),) })) {
                            __tmp_2 => field_ptr!(field_ptr!(__tmp_2, inner), values),
                        }),
                    ),
                )
            })
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
