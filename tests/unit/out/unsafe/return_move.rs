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
pub struct node {
    pub value: i32,
    pub next: *mut node,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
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
    let mut pp: *mut *mut node = (&raw mut n as *mut *mut node);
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
pub unsafe fn ret_vec_12(__return: *mut CxxVector<i32>, v: ParameterObject<CxxVector<i32>>) {
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    MoveConstructible::move_constructor((__return), (v).bind_rvalue());
    return;
}
pub unsafe fn ret_vec_local_13(__return: *mut CxxVector<i32>) {
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::push_back_rvalue((&raw mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    MoveConstructible::move_constructor((__return), (&raw mut v).bind_rvalue());
    return;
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
        next: (&raw mut c as *mut node),
    };
    let mut a: node = node {
        value: 1,
        next: (&raw mut b as *mut node),
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_node_0)) = (&raw mut a as *mut node);
    assert!(((id_1((&raw mut a as *mut node),)) == (&raw mut a as *mut node)));
    assert!(((local_ptr_3((&raw mut a as *mut node),)) == (&raw mut b as *mut node)));
    assert!(
        ((call_once_4(std::ptr::null_mut(), (&raw mut b as *mut node),))
            == (&raw mut b as *mut node))
    );
    assert!(((call_twice_5((&raw mut c as *mut node),)) == (&raw mut c as *mut node)));
    assert!(((next_of_6((&raw mut b as *mut node),)) == (&raw mut c as *mut node)));
    assert!(((ret_global_7()) == (&raw mut a as *mut node)));
    assert!(((address_taken_8((&raw mut a as *mut node),)) == (&raw mut a as *mut node)));
    let mut p: pair_t = ret_struct_9(4, (&raw mut a as *mut node));
    assert!(((p.a) == (4)) && ((p.n) == (&raw mut a as *mut node)));
    let mut q: pair_t = ret_struct_param_10(p);
    assert!(((q.a) == (4)) && ((q.n) == (&raw mut a as *mut node)));
    let mut r: pair_t = ret_struct_ref_11(&raw mut q);
    assert!(((r.a) == (4)) && ((r.n) == (&raw mut a as *mut node)));
    {
        temporary!(__tmp_1: CxxVector<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
        assert!(
            ((CxxVector::size(
                (temporary!(
                    __tmp_0,
                    ({
                        temporary!(__tmp_1, ret_vec_local_13(&raw mut __tmp_1,));
                        ret_vec_12(&raw mut __tmp_0, ParameterObject::bind(&raw mut __tmp_1))
                    })
                ))
                .bind_lvalue_const()
            )) == (1_usize))
        )
    };
    assert!(((ret_loop_14((&raw mut a as *mut node),)) == (&raw mut b as *mut node)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_node_0);
}
