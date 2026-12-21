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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Holder {
    pub val: Option<Box<i32>>,
}
impl Holder {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        (&raw mut (*this).val).write(((*_a0).val).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).val).write(None);
    }
}
pub unsafe fn read_val_0(mut h: *const Holder) -> i32 {
    return (*((*h).val)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32));
}
pub unsafe fn write_val_1(mut h: *const Holder, mut v: i32) {
    (*((*h).val)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(h, Holder::constructor_1());
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_0: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            (h.val) = (*(temporary!(
                __tmp_0 = {
                    let mut __value = Box::new(<i32>::zero_init());
                    <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                        &raw mut *__value,
                        (<RvalueRef<i32>>::bind(temporary!(__tmp_1 = 10)),),
                    );
                    Some(__value)
                }
            )))
            .take();
        }
    };
    write_val_1((&mut h as *mut Holder).cast_const(), 42);
    assert!(((read_val_0((&mut h as *mut Holder).cast_const(),)) == (42)));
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
