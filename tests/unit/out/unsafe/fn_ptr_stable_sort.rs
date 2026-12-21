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
pub struct Item {
    pub key: i32,
    pub value: i32,
}
pub unsafe fn Compare_0(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = (a.as_ptr() as *const Item);
    let b = (b.as_ptr() as *const Item);
    return (((*a).key) < ((*b).key));
}
pub unsafe fn CompareDesc_1(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = (a.as_ptr() as *const Item);
    let b = (b.as_ptr() as *const Item);
    return (((*a).key) > ((*b).key));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Item>), |v| Constructor::construct((v), ()));
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (&mut (Item { key: 3, value: 30 })).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (&mut (Item { key: 1, value: 10 })).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (&mut (Item { key: 2, value: 20 })).bind_rvalue(),
    );
    {
        temporary!(__tmp_0: RandomAccessIterator<Item> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<Item> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (&mut (Some(
                Compare_0 as unsafe fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool,
            )))
                .bind_parameter_object(),
        )
    };
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut Item)).key)
            == (1))
    );
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr() as *mut Item)).key)
            == (2))
    );
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr() as *mut Item)).key)
            == (3))
    );
    {
        temporary!(__tmp_2: RandomAccessIterator<Item> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<Item> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_3,
                (&raw mut __tmp_3).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (&mut (Some(
                CompareDesc_1 as unsafe fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool,
            )))
                .bind_parameter_object(),
        )
    };
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut Item)).key)
            == (3))
    );
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr() as *mut Item)).key)
            == (2))
    );
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr() as *mut Item)).key)
            == (1))
    );
    assert!(
        ({
            let _a: *const Item =
                &(*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr() as *mut Item));
            let _b: *const Item =
                &(*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut Item));
            (Compare_0)(LvalueRef::bind(_a), LvalueRef::bind(_b))
        })
    );
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
