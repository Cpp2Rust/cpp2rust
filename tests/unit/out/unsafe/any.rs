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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Option<Box<dyn std::any::Any>> = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<Point>::zero_init());
            <Point as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (
                    <RvalueRef<i32>>::bind(temporary!(__tmp_0 = 3)),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_1 = 4)),
                ),
            );
            Some(__value)
        }
    };
    let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((a).is_some()));
    let mut p: *mut Point = match (&mut a as *mut Option<Box<dyn std::any::Any>>)
        .as_mut()
        .and_then(|__a| __a.as_mut())
        .and_then(|__b| __b.downcast_mut::<Point>())
    {
        Some(__v) => __v as *mut Point,
        None => std::ptr::null_mut(),
    };
    assert!((!((p).is_null())));
    assert!((((*p).x) == (3)));
    assert!((((*p).y) == (4)));
    assert!(
        ((match (&mut a as *mut Option<Box<dyn std::any::Any>>)
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<i32>())
        {
            Some(__v) => __v as *mut i32,
            None => std::ptr::null_mut(),
        })
        .is_null())
    );
    let q: *mut Point = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<Point>::zero_init());
            <Point as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (
                    <RvalueRef<i32>>::bind(temporary!(__tmp_2 = 5)),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_3 = 6)),
                ),
            );
            (a) = Some(__value);
            (a).as_mut().unwrap().downcast_mut::<Point>().unwrap()
        }
    };
    assert!((((*q).x) == (5)));
    assert!(
        (((*match (&mut a as *mut Option<Box<dyn std::any::Any>>)
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<Point>())
        {
            Some(__v) => __v as *mut Point,
            None => std::ptr::null_mut(),
        })
        .y) == (6))
    );
    let mut b: Option<Box<dyn std::any::Any>> = {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_4 = 7)),),
            );
            Some(__value)
        }
    };
    let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((*match (&mut b as *mut Option<Box<dyn std::any::Any>>)
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<i32>())
        {
            Some(__v) => __v as *mut i32,
            None => std::ptr::null_mut(),
        }) == (7))
    );
    (b) = None;
    assert!((!((b).is_some())));
    assert!(
        ((match (&mut b as *mut Option<Box<dyn std::any::Any>>)
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<i32>())
        {
            Some(__v) => __v as *mut i32,
            None => std::ptr::null_mut(),
        })
        .is_null())
    );
    let mut n: *mut Option<Box<dyn std::any::Any>> = std::ptr::null_mut();
    assert!(
        ((match (n)
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<i32>())
        {
            Some(__v) => __v as *mut i32,
            None => std::ptr::null_mut(),
        })
        .is_null())
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>, RvalueRef<i32>), OrphanRuleMarker> for Point {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>, RvalueRef<i32>)) {
        let (args_1, args_2) = __args;
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Point::constructor_1(__p, (*args_1), (*args_2));
            __p
        });
    }
}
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
