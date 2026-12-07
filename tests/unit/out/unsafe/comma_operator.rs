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
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
#[repr(C)]
#[derive(
    CppRecord, DefaultInitializable, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
pub struct Counted {
    pub value: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Counted>>) {
        let other = (other.as_ptr() as *const Counted);
        (&raw mut (*this).value).write((((*other).value) + (100)));
    }
}
pub unsafe fn twice_0(v: *const i64) -> i64 {
    return ((*v) * (2_i64));
}
pub unsafe fn sum_1(p: *const Pair) -> i32 {
    return (((*p).first) + ((*p).second));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 1;
    let mut y: i32 = {
        x = 2;
        ((x) + (1))
    };
    assert!(((x) == (2)));
    assert!(((y) == (3)));
    let mut z: i32 = {
        {
            1;
            2
        };
        3
    };
    assert!(((z) == (3)));
    let mut counter: i32 = 0;
    let mut w: i32 = {
        {
            counter.postfix_inc();
            counter.postfix_inc()
        };
        counter
    };
    assert!(((counter) == (2)));
    assert!(((w) == (2)));
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    if {
        {
            a = 1;
            b = 2
        };
        (((a) + (b)) > (0))
    } {
        assert!(((a) == (1)));
        assert!(((b) == (2)));
    }
    let mut v1: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1, 2]) })
                .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
        );
        __v
    };
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(
            &raw mut __v,
            ({
                a = 5;
                &mut v1
            })
            .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>(),
        );
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v2).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 3).bind::<RvalueRef<i32>>(),
    );
    assert!(((a) == (5)));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v1).bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (2_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2).bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (3_usize))
    );
    let mut p1: Pair = Pair {
        first: 1,
        second: 2,
    };
    let mut p2: Pair = {
        b = 6;
        p1
    };
    p2.first = 10;
    assert!(((p1.first) == (1)));
    assert!(((p2.first) == (10)));
    assert!(((twice_0(&mut { (a as i64) },)) == (10_i64)));
    assert!(
        ((sum_1(&{
            a = 7;
            p1
        },)) == (3))
    );
    assert!(((a) == (7)));
    object!(c, Counted, |c| {
        a = 8;
        Counted::constructor_1(c, 4)
    });
    assert!(((a) == (8)));
    assert!(((c.value) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
