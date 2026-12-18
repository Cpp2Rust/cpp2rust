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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn set_0(ref_: ParameterObject<*mut i32>, mut val: i32) {
    let ref_ = (ref_.as_ptr() as *mut *mut i32);
    (*(*ref_)) = val;
}
pub unsafe fn read_1(ref_: ParameterObject<*mut i32>) -> i32 {
    let ref_ = (ref_.as_ptr() as *mut *mut i32);
    let r: *mut i32 = (*ref_);
    return (*r);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i1: i32 = 10;
    object!(ref_1, (*mut i32), |ref_1| (ref_1).write(&mut i1));
    (*ref_1) = 20;
    let i2: *mut i32 = ref_1;
    (*i2) += 5;
    write!((*libcc2rs::cout_unsafe()), "{:}\n", i1,);
    let mut i3: i32 = 1;
    let mut i4: i32 = 2;
    object!(ref_3, (*mut i32), |ref_3| (ref_3).write(&mut i3));
    object!(ref_4, (*mut i32), |ref_4| (ref_4).write(&mut i4));
    (*ref_3) = (*ref_4);
    write!((*libcc2rs::cout_unsafe()), "{:} {:}\n", i3, i4,);
    {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_0),
                    (ref_1).bind_lvalue_const()
                )
            );
            set_0(ParameterObject::bind(&mut __tmp_0), 99)
        })
    };
    {
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        write!(
            (*libcc2rs::cout_unsafe()),
            "{:} {:}\n",
            i1,
            ({
                temporary!(
                    __tmp_1,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_1),
                        (ref_1).bind_lvalue_const()
                    )
                );
                read_1(ParameterObject::bind(&mut __tmp_1))
            }),
        );
    };
    let mut point: Point = Point { x: 3, y: 4 };
    object!(point_ref, (*mut Point), |point_ref| (point_ref)
        .write(&mut point));
    (*point_ref).x = 30;
    (*point_ref).y = 40;
    write!((*libcc2rs::cout_unsafe()), "{:} {:}\n", point.x, point.y,);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
