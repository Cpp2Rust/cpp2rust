#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn set_0(r: LvalueRef<i32>) {
    let r = (r.as_ptr() as *mut i32);
    (*r) = 7;
}
pub unsafe fn set_through_1(v: LvalueRef<Const<i32>>) {
    let v = (v.as_ptr() as *const i32);
    set_0(LvalueRef::bind((&raw const (*v) as *mut i32)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Object {
    pub f: i32,
    pub a: [i32; 2],
}
pub unsafe fn set_eleven_2(r: LvalueRef<Const<i32>>) {
    let r = (r.as_ptr() as *const i32);
    (*(&raw const (*r) as *mut i32)) = 11;
}
pub unsafe fn test_writes_through_const_3() {
    let mut x: i32 = 1;
    let c: *const i32 = &x;
    let m: *mut i32 = (&raw const (*c) as *mut i32);
    (*m) = 2;
    assert!((((*c) == (2)) && ((x) == (2))));
    let u: *mut u32 = (&raw const (*c) as *mut u32);
    (*u) = 3_u32;
    assert!(((x) == (3)));
    set_eleven_2(LvalueRef::bind(&x));
    assert!(((x) == (11)));
    let mut s: Object = Object { f: 1, a: [2, 3] };
    let cs: *const Object = &s;
    let ms: *mut Object = (&raw const (*cs) as *mut Object);
    (*ms).f = 4;
    (*(&raw const (*cs).a[(1) as usize] as *mut i32)) = 5;
    assert!((((s.f) == (4)) && ((s.a[(1) as usize]) == (5))));
    let ca: *const [i32; 2] = &s.a;
    let ma: *mut [i32; 2] = (&raw const (*ca) as *mut [i32; 2]);
    (*ma)[(0) as usize] = 6;
    assert!(((s.a[(0) as usize]) == (6)));
    let mut p: *mut i32 = (&mut x as *mut i32);
    let d: *const i32 = &(*p);
    (*(&raw const (*d) as *mut i32)) = 12;
    let mut q: *const i32 = (c);
    (*(q).cast_mut()) = 13;
    let mut w: *mut i32 = (q).cast_mut();
    (*w) += 1;
    (*(q).cast_mut().offset((0) as isize)) += 1;
    assert!(((x) == (15)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let a: i32 = 1;
    let mut p: *const i32 = (&a as *const i32);
    let mut q: *mut i32 =
        (((((p) as *const ::libc::c_void) as usize) as *mut ::libc::c_void) as *mut i32);
    assert!(((p) == ((q).cast_const())));
    let mut v: i32 = 1;
    let cr: *const i32 = &v;
    set_0(LvalueRef::bind((&raw const (*cr) as *mut i32)));
    assert!(((v) == (7)));
    v = 0;
    set_through_1(LvalueRef::bind(&v));
    assert!(((v) == (7)));
    test_writes_through_const_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
