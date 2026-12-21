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
pub struct Pair {
    pub x1: *mut i32,
    pub x2: *mut i32,
}
pub unsafe fn mkPair_0(x1: LvalueRef<i32>, x2: LvalueRef<i32>) -> Pair {
    let x1 = (x1.as_ptr() as *mut i32);
    let x2 = (x2.as_ptr() as *mut i32);
    return Pair { x1: x1, x2: x2 };
}
pub unsafe fn fill_1(arr: LvalueRef<Option<Box<[*mut i32]>>>, n1: LvalueRef<i32>) {
    let arr = (arr.as_ptr() as *mut Option<Box<[*mut i32]>>);
    let n1 = (n1.as_ptr() as *mut i32);
    let mut n2: i32 = (*n1);
    let mut pair: Pair = mkPair_0(LvalueRef::bind(n1), LvalueRef::bind(&mut n2));
    (*(((*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
        .add((0_usize))
        .bind_lvalue())
    .as_ptr() as *mut *mut i32)) = (pair.x1);
    (*(((*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
        .add((1_usize))
        .bind_lvalue())
    .as_ptr() as *mut *mut i32)) = (pair.x2);
}
pub unsafe fn any_2(arr: LvalueRef<Option<Box<[*mut i32]>>>, n1: LvalueRef<i32>) -> bool {
    let arr = (arr.as_ptr() as *mut Option<Box<[*mut i32]>>);
    let n1 = (n1.as_ptr() as *mut i32);
    let mut out: bool = false;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*n1)) {
            'for_body: {
                out = (out)
                    || ((*((*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
                        .add((i as usize))
                        .bind_lvalue()
                        .read()))
                        == (0));
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 2;
    let mut arr: Option<Box<[*mut i32]>> = Some(
        (0..(n as usize))
            .map(|_| std::ptr::null_mut())
            .collect::<Box<[_]>>(),
    );
    let _dtor_arr = std::mem::DropGuard::new(&raw mut arr, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    fill_1(LvalueRef::bind(&mut arr), LvalueRef::bind(&mut n));
    return (any_2(LvalueRef::bind(&mut arr), LvalueRef::bind(&mut n)) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
