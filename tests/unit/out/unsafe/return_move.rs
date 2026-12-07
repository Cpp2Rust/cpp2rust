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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct node {
    pub value: i32,
    pub next: *mut node,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct pair_t {
    pub a: i32,
    pub n: *mut node,
}
pub static mut global_node_0: std::cell::LazyCell<*mut node> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn id_1(mut n: *mut node) -> *mut node {
    return n;
}
pub unsafe fn pick_2(mut a: *mut node, mut b: *mut node) -> *mut node {
    return if !(a).is_null() { a } else { b };
}
pub unsafe fn local_ptr_3(mut n: *mut node) -> *mut node {
    let mut p: *mut node = (*n).next;
    return p;
}
pub unsafe fn call_once_4(mut n: *mut node, mut m: *mut node) -> *mut node {
    return pick_2(n, m);
}
pub unsafe fn call_twice_5(mut n: *mut node) -> *mut node {
    return ({
        let _a: *mut node = n;
        let _b: *mut node = n;
        pick_2(_a, _b)
    });
}
pub unsafe fn next_of_6(mut n: *mut node) -> *mut node {
    return (*n).next;
}
pub unsafe fn ret_global_7() -> *mut node {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut global_node_0));
}
pub unsafe fn address_taken_8(mut n: *mut node) -> *mut node {
    let mut pp: *mut *mut node = (&mut n as *mut *mut node);
    return if !(*pp).is_null() {
        n
    } else {
        std::ptr::null_mut()
    };
}
pub unsafe fn ret_struct_9(mut a: i32, mut n: *mut node) -> pair_t {
    let mut p: pair_t = <pair_t>::default();
    p.a = a;
    p.n = n;
    return p;
}
pub unsafe fn ret_struct_param_10(mut p: pair_t) -> pair_t {
    return p;
}
pub unsafe fn ret_struct_ref_11(p: *mut pair_t) -> pair_t {
    return (*p);
}
pub unsafe fn ret_vec_12(
    mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
) -> UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> {
    return {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        MoveConstructible::move_constructor(
            &raw mut __v,
            (&mut v).bind::<RvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        );
        __v
    };
}
pub unsafe fn ret_vec_local_13() -> UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> {
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 1).bind::<RvalueRef<i32>>(),
    );
    return {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        MoveConstructible::move_constructor(
            &raw mut __v,
            (&mut v).bind::<RvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        );
        __v
    };
}
pub unsafe fn ret_loop_14(mut n: *mut node) -> *mut node {
    'loop_: while !((*n).next).is_null() {
        if (((*n).value) == (2)) {
            return n;
        }
        n = (*n).next;
    }
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: node = node {
        value: 3,
        next: std::ptr::null_mut(),
    };
    let mut b: node = node {
        value: 2,
        next: (&mut c as *mut node),
    };
    let mut a: node = node {
        value: 1,
        next: (&mut b as *mut node),
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_node_0)) = (&mut a as *mut node);
    assert!(((id_1((&mut a as *mut node),)) == (&mut a as *mut node)));
    assert!(((local_ptr_3((&mut a as *mut node),)) == (&mut b as *mut node)));
    assert!(((call_once_4(std::ptr::null_mut(), (&mut b as *mut node),)) == (&mut b as *mut node)));
    assert!(((call_twice_5((&mut c as *mut node),)) == (&mut c as *mut node)));
    assert!(((next_of_6((&mut b as *mut node),)) == (&mut c as *mut node)));
    assert!(((ret_global_7()) == (&mut a as *mut node)));
    assert!(((address_taken_8((&mut a as *mut node),)) == (&mut a as *mut node)));
    let mut p: pair_t = ret_struct_9(4, (&mut a as *mut node));
    assert!(((p.a) == (4)) && ((p.n) == (&mut a as *mut node)));
    let mut q: pair_t = ret_struct_param_10(p);
    assert!(((q.a) == (4)) && ((q.n) == (&mut a as *mut node)));
    let mut r: pair_t = ret_struct_ref_11(&mut q);
    assert!(((r.a) == (4)) && ((r.n) == (&mut a as *mut node)));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut { ret_vec_12(ret_vec_local_13(),) })
                .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (1_usize))
    );
    assert!(((ret_loop_14((&mut a as *mut node),)) == (&mut b as *mut node)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_node_0);
}
