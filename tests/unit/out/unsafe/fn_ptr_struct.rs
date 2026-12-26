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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Handler {
    pub tag: i32,
    pub cb: Option<unsafe fn(i32) -> i32>,
}
pub unsafe fn double_it_0(mut x: i32) -> i32 {
    return ((x) * (2));
}
pub unsafe fn negate_1(mut x: i32) -> i32 {
    return -x;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    __empty: u8,
}
impl S {
    pub unsafe fn pick_1(mut x: i32) -> i32 {
        return ((x) + (1));
    }
    pub unsafe fn pick_2(mut x: i64) -> i32 {
        return ((x as i32) + (2));
    }
    pub unsafe fn solo(mut x: i32) -> i32 {
        return ((x) + (3));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct MoveOnly {
    pub data_: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut data: i32) {
        (&raw mut (*this).data_).write(data);
    }
    pub unsafe fn constructor_2(this: *mut Self, x: RvalueRef<MoveOnly>) {
        let x = (x.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).data_).write((*x).data_);
        (*x).data_ = 0;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const MoveOnly);
        return (*this).data_;
    }
}
pub unsafe fn make_move_only_2(__return: *mut MoveOnly) {
    MoveOnly::constructor_1(__return, 4);
    return;
}
pub unsafe fn scale_move_only_3(__return: *mut MoveOnly, x: ParameterObject<MoveOnly>) {
    let x = (x.as_ptr() as *mut MoveOnly);
    MoveOnly::constructor_1(
        __return,
        ((MoveOnly::get(LvalueRef::bind(&raw const (*x)))) * (10)),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p1: Option<unsafe fn(i32) -> i32> = (Some(S::pick_1 as unsafe fn(i32) -> i32));
    let mut p2: Option<unsafe fn(i32) -> i32> = Some(S::solo as unsafe fn(i32) -> i32);
    assert!((((p1).unwrap()(5,)) == (6)));
    assert!((((p2).unwrap()(5,)) == (8)));
    assert!(((S::pick_2(5_i64,)) == (7)));
    let mut h3: Handler = Handler {
        tag: 3,
        cb: (Some(S::pick_1 as unsafe fn(i32) -> i32)),
    };
    assert!((((h3.cb).unwrap()(1,)) == (2)));
    let mut h1: Handler = Handler {
        tag: 1,
        cb: Some(double_it_0 as unsafe fn(i32) -> i32),
    };
    let mut h2: Handler = Handler {
        tag: 2,
        cb: Some(negate_1 as unsafe fn(i32) -> i32),
    };
    assert!((!((h1.cb).is_none())));
    assert!((((h1.cb).unwrap()(5,)) == (10)));
    assert!((((h2.cb).unwrap()(7,)) == (-7_i32)));
    (h1.cb) = Some(negate_1 as unsafe fn(i32) -> i32);
    assert!((((h1.cb).unwrap()(3,)) == (-3_i32)));
    assert!(((h1.cb) == (h2.cb)));
    let mut mk: Option<unsafe fn(*mut MoveOnly)> =
        Some(make_move_only_2 as unsafe fn(*mut MoveOnly));
    object!(m, (MoveOnly), |m| (mk).unwrap()(m,));
    assert!(((MoveOnly::get(LvalueRef::bind(&raw const m),)) == (4)));
    let mut sc: Option<unsafe fn(*mut MoveOnly, ParameterObject<MoveOnly>)> =
        Some(scale_move_only_3 as unsafe fn(*mut MoveOnly, ParameterObject<MoveOnly>));
    object!(n, (MoveOnly), |n| {
        temporary!(__tmp_0: MoveOnly = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                MoveOnly::constructor_2(&raw mut __tmp_0, RvalueRef::bind(&mut m))
            );
            (sc).unwrap()(n, ParameterObject::bind(&mut __tmp_0))
        })
    });
    assert!(((MoveOnly::get(LvalueRef::bind(&raw const n),)) == (40)));
    assert!(((MoveOnly::get(LvalueRef::bind(&raw const m),)) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
