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
pub struct Inner {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Outer {
    pub inner: Option<Box<Inner>>,
}
impl Outer {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = (_a0.as_ptr() as *mut Outer);
        (&raw mut (*this).inner).write(((*_a0).inner).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).inner).write(None);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(o, (Option<Box<Outer>>), |o| {
        temporary!(__tmp_0: Outer = ZeroInitialization::zero_init());
        (o).write(Some(new_object::<Outer, _, _>((<RvalueRef<Outer>>::bind(
            temporary!(__tmp_0, {
                (&raw mut (*&raw mut __tmp_0).inner)
                    .write(Some(new_object::<Inner, _, _>(Inner { x: 10, y: 20 })));
            }),
        ),))))
    });
    (*((*(o)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Outer as *mut Outer))
    .inner)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Inner as *mut Inner))
    .x += 5;
    let mut sum: i32 = (((*((*(o)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Outer as *mut Outer))
    .inner)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Inner as *mut Inner))
    .x) + ((*((*(o)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Outer as *mut Outer))
    .inner)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Inner as *mut Inner))
    .y));
    object!(a, (Option<Box<i32>>), |a| (a).write(Some(new_object::<
        i32,
        _,
        _,
    >(100))));
    object!(b, (Option<Box<i32>>), |b| (b).write(Some(new_object::<
        i32,
        _,
        _,
    >(0))));
    (*(b)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = (*(a)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32));
    assert!(
        (((sum)
            + (*(b)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)))
            == (135))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for Outer {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Outer::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
