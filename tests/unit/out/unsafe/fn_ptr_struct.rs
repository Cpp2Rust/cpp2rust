extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct S {}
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
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct MoveOnly {
    pub data_: i32,
}
impl MoveOnly {
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*this).data_;
    }
}
impl ConstructibleFromUnsafe<(i32,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (mut data,): (i32,)) {
        (&raw mut (*this).data_).write(data);
    }
}
impl ConvertibleToUnsafe<MoveOnly> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<MoveOnly> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<MoveOnly> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (x,): (RvalueRefUnsafe<MoveOnly>,)) {
        let x = (x.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).data_).write((*x).data_);
        (*x).data_ = 0;
    }
}
impl MoveConstructibleUnsafe for MoveOnly {}
impl ConvertibleToUnsafe<MoveOnly> for RvalueRefUnsafe<MoveOnly> {}
pub unsafe fn make_move_only_2(__return: *mut MoveOnly) {
    ConvertibleToUnsafe::convert(4, __return);
    return;
}
pub unsafe fn scale_move_only_3(__return: *mut MoveOnly, x: *mut MoveOnly) {
    ConvertibleToUnsafe::convert(
        ((unsafe { MoveOnly::get(&raw const (*x)) }) * (10)),
        __return,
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
    let mut p1: Option<unsafe fn(i32) -> i32> = (Some(S::pick_1));
    let mut p2: Option<unsafe fn(i32) -> i32> = Some(S::solo);
    assert!(((unsafe { (p1).unwrap()(5,) }) == (6)));
    assert!(((unsafe { (p2).unwrap()(5,) }) == (8)));
    assert!(((unsafe { S::pick_2(5_i64,) }) == (7)));
    let mut h3: Handler = Handler {
        tag: 3,
        cb: (Some(S::pick_1)),
    };
    assert!(((unsafe { (h3.cb).unwrap()(1,) }) == (2)));
    let mut h1: Handler = Handler {
        tag: 1,
        cb: Some(double_it_0),
    };
    let mut h2: Handler = Handler {
        tag: 2,
        cb: Some(negate_1),
    };
    assert!(!((h1.cb).is_none()));
    assert!(((unsafe { (h1.cb).unwrap()(5,) }) == (10)));
    assert!(((unsafe { (h2.cb).unwrap()(7,) }) == (-7_i32)));
    (h1.cb) = Some(negate_1);
    assert!(((unsafe { (h1.cb).unwrap()(3,) }) == (-3_i32)));
    assert!(((h1.cb) == (h2.cb)));
    let mut mk: Option<unsafe fn(*mut MoveOnly)> = Some(make_move_only_2);
    object_unsafe!(m, MoveOnly, |m| (unsafe { (mk).unwrap()(m,) }));
    assert!(((unsafe { MoveOnly::get(&raw const m,) }) == (4)));
    let mut sc: Option<unsafe fn(*mut MoveOnly, *mut MoveOnly)> = Some(scale_move_only_3);
    object_unsafe!(n, MoveOnly, |n| (unsafe {
        let mut _arg0: MoveOnly = <MoveOnly>::zero_init();
        <MoveOnly as ConstructibleFromUnsafe<(RvalueRefUnsafe<MoveOnly>,)>>::constructor(
            &raw mut _arg0,
            (RvalueRefUnsafe::bind(&mut m),),
        );
        (sc).unwrap()(n, &mut _arg0)
    }));
    assert!(((unsafe { MoveOnly::get(&raw const n,) }) == (40)));
    assert!(((unsafe { MoveOnly::get(&raw const m,) }) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
