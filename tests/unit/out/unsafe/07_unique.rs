#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(__return: *mut Option<Box<i32>>, u: ParameterObject<Option<Box<i32>>>) {
    let u = (u.as_ptr() as *mut Option<Box<i32>>);
    (*(*u)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = 10;
    __return.write((*u).take());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: Option<Box<i32>> = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_0 = 8)),),
            );
            Some(__value)
        }
    };
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(f)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = 9;
    let mut f_ptr1: *mut i32 = (f)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    (*f_ptr1) = 10;
    let mut f_ptr2: *mut i32 = (&mut (*(f)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
        as *mut i32);
    (*f_ptr2) = 11;
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            (f) = (*(temporary!(
                __tmp_1 = {
                    let mut __value = Box::new(<i32>::zero_init());
                    <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                        &raw mut *__value,
                        (<RvalueRef<i32>>::bind(temporary!(__tmp_2 = 9)),),
                    );
                    Some(__value)
                }
            )))
            .take();
        }
    };
    {
        temporary!(__tmp_4: Option<Box<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            (f) = (*(temporary!(
                __tmp_3,
                ({
                    temporary!(__tmp_4 = (f).take());
                    fn_0(&raw mut __tmp_3, ParameterObject::bind(&mut __tmp_4))
                })
            )))
            .take();
        }
    };
    assert!(
        ((*(f)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (10))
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
