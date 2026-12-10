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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32, i32)]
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
        temporary!(__tmp_0: i32 );
        temporary!(__tmp_1: i32 );
        Some(Box::new({
            let mut __v: Point = ZeroInitialization::zero_init();
            Point::constructor_1(
                &raw mut __v,
                (*{
                    temporary!(__tmp_0 = 3);
                    &mut __tmp_0
                }),
                (*{
                    temporary!(__tmp_1 = 4);
                    &mut __tmp_1
                }),
            );
            __v
        }))
    };
    assert!(a.is_some());
    let mut p: *mut Point = match (&mut a as *mut Option<Box<dyn std::any::Any>>)
        .as_mut()
        .and_then(|__a| __a.as_mut())
        .and_then(|__b| __b.downcast_mut::<Point>())
    {
        Some(__v) => __v as *mut Point,
        None => std::ptr::null_mut(),
    };
    assert!(!((p).is_null()));
    assert!((((*p).x) == (3)));
    assert!((((*p).y) == (4)));
    assert!(
        (match (&mut a as *mut Option<Box<dyn std::any::Any>>)
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<i32>())
        {
            Some(__v) => __v as *mut i32,
            None => std::ptr::null_mut(),
        })
        .is_null()
    );
    let q: *mut Point = {
        temporary!(__tmp_2: i32 );
        temporary!(__tmp_3: i32 );
        {
            a = Some(Box::new({
                let mut __v: Point = ZeroInitialization::zero_init();
                Point::constructor_1(
                    &raw mut __v,
                    (*{
                        temporary!(__tmp_2 = 5);
                        &mut __tmp_2
                    }),
                    (*{
                        temporary!(__tmp_3 = 6);
                        &mut __tmp_3
                    }),
                );
                __v
            }));
            a.as_mut().unwrap().downcast_mut::<Point>().unwrap()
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
        temporary!(__tmp_4: i32 );
        Some(Box::new(
            (*{
                temporary!(__tmp_4 = 7);
                &mut __tmp_4
            }),
        ))
    };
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
    b = None;
    assert!(!(b.is_some()));
    assert!(
        (match (&mut b as *mut Option<Box<dyn std::any::Any>>)
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<i32>())
        {
            Some(__v) => __v as *mut i32,
            None => std::ptr::null_mut(),
        })
        .is_null()
    );
    let mut n: *mut Option<Box<dyn std::any::Any>> = std::ptr::null_mut();
    assert!(
        (match n
            .as_mut()
            .and_then(|__a| __a.as_mut())
            .and_then(|__b| __b.downcast_mut::<i32>())
        {
            Some(__v) => __v as *mut i32,
            None => std::ptr::null_mut(),
        })
        .is_null()
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
