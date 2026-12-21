#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn change_0(p: LvalueRef<Option<Box<i32>>>) {
    let p = (p.as_ptr() as *mut Option<Box<i32>>);
    let mut q: Option<Box<i32>> = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_0 = 7)),),
            );
            Some(__value)
        }
    };
    let _dtor_q = std::mem::DropGuard::new(&raw mut q, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        (*p) = (q).take();
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Option<Box<i32>> = {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_1 = 5)),),
            );
            Some(__value)
        }
    };
    let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    change_0(LvalueRef::bind(&mut a));
    assert!(
        ((*(a)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (7))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    unsafe fn construct_from(p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
