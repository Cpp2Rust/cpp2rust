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
pub struct Outer {
    pub values: CxxVector<i32>,
}
impl Outer {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = (_a0.as_ptr() as *mut Outer);
        Constructor::construct(
            (&raw mut (*self).values),
            ((&mut (*_a0).values).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).values), ());
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    {
        Constructor::construct(
            (&raw mut (*__return).values),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4]) as *const i32), 4)))
                    .bind_parameter_object(),
            ),
        );
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct H {
    pub last: i32,
}
impl H {
    pub unsafe fn constructor_1(self: *mut Self, values: LvalueRef<Const<CxxVector<i32>>>) {
        let values = (values.as_ptr() as *const CxxVector<i32>);
        (&raw mut (*self).last)
            .write((*CxxVector::element_const((values).bind_lvalue_const(), (3_usize))));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(h, (H), |h| {
        temporary!(__tmp_0: Outer = ZeroInitialization::zero_init());
        H::constructor_1(
            h,
            LvalueRef::bind(&(*(temporary!(__tmp_0, make_0(&raw mut __tmp_0,)))).values),
        )
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h.last));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
