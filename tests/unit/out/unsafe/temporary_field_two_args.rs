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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Inner {
    pub values: CxxVector<i32>,
}
impl Inner {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).values));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Outer {
    pub values: CxxVector<i32>,
    pub inner: Inner,
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).values));
        Inner::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    {
        Constructor::constructor(
            (&raw mut (*__return).values),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2, 3]) as *const i32), 3)))
                    .bind_parameter_object(),
            ),
        );
        {
            Constructor::constructor(
                (&raw mut (*&raw mut (*__return).inner).values),
                (
                    (&mut (CxxInitializerList::new((&mut ([4, 5, 6]) as *const i32), 3)))
                        .bind_parameter_object(),
                ),
            );
        };
    };
    return;
}
pub unsafe fn two_1(
    a: LvalueRef<Const<CxxVector<i32>>>,
    b: LvalueRef<Const<CxxVector<i32>>>,
) -> i32 {
    let a = (a.as_ptr() as *const CxxVector<i32>);
    let b = (b.as_ptr() as *const CxxVector<i32>);
    return ((*((CxxVector::element_const((a).bind_lvalue_const(), (0_usize)).bind_lvalue_const())
        .as_ptr() as *const i32))
        + (*((CxxVector::element_const((b).bind_lvalue_const(), (2_usize)).bind_lvalue_const())
            .as_ptr() as *const i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_0: Outer = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Outer = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let _a: *const CxxVector<i32> =
                    &(*(temporary!(__tmp_0, make_0(&raw mut __tmp_0,)))).values;
                let _b: *const CxxVector<i32> =
                    &(*(temporary!(__tmp_1, make_0(&raw mut __tmp_1,))))
                        .inner
                        .values;
                two_1(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }),
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
