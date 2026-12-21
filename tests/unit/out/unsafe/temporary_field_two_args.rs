#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Inner {
    pub values: CxxVector<i32>,
}
impl Inner {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Inner>) {
        let _a0 = (_a0.as_ptr() as *mut Inner);
        Constructor::construct(
            (&raw mut (*self).values),
            ((&mut (*_a0).values).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).values), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Outer {
    pub values: CxxVector<i32>,
    pub inner: Inner,
}
impl Outer {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = (_a0.as_ptr() as *mut Outer);
        Constructor::construct(
            (&raw mut (*self).values),
            ((&mut (*_a0).values).bind_rvalue(),),
        );
        Inner::constructor_3(&raw mut (*self).inner, RvalueRef::bind(&mut (*_a0).inner));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).values), ());
        Inner::constructor_1(&raw mut (*self).inner);
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    {
        Constructor::construct(
            (&raw mut (*__return).values),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2, 3]) as *const i32), 3)))
                    .bind_parameter_object(),
            ),
        );
        {
            Constructor::construct(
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
    return ((*CxxVector::element_const((a).bind_lvalue_const(), (0_usize)))
        + (*CxxVector::element_const((b).bind_lvalue_const(), (2_usize))));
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
