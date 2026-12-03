extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn construct(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut input: [i32; 3] = [1, 2, 3];
    let mut output: [i32; 3] = [0_i32; 3];
    {
        let mut __tmp_0 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = output.as_mut_ptr();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__first, &__tmp_0) {
            *__out.iter_deref() = (*__first.iter_deref());
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    let mut widened: Vec<i64> = Vec::from_fn(3_usize, |_| copy_constructed_unsafe(&mut 0_i64));
    {
        let mut __tmp_1 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = widened.begin();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__first, &__tmp_1) {
            *__out.iter_deref() = ((*__first.iter_deref()) as i64);
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(((widened[(0_usize)]) == (1_i64)) && ((widened[(2_usize)]) == (3_i64)));
    let mut constructed: Vec<Degrees> = {
        let mut __tmp_3: Degrees = <Degrees>::zero_init();
        match (({
            Degrees::construct(&raw mut __tmp_3, 0);
            &mut __tmp_3
        } as *const Degrees),)
        {
            (__tmp_2,) => Vec::from_fn(3_usize, |_| copy_constructed_unsafe(__tmp_2)),
        }
    };
    {
        let mut __tmp_4 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = constructed.begin();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__first, &__tmp_4) {
            *__out.iter_deref() = <Degrees as CppFromUnsafe<i32>>::cpp_from(__first.iter_deref());
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(((constructed[(0_usize)].value) == (1)) && ((constructed[(2_usize)].value) == (3)));
    let mut wide: [i64; 2] = [7_i64, 8_i64];
    let mut floating: Vec<f64> = Vec::from_fn(2_usize, |_| copy_constructed_unsafe(&mut 0_f64));
    {
        let mut __tmp_5 = { wide.as_mut_ptr().offset((2) as isize) };
        let mut __first = wide.as_mut_ptr();
        let mut __out = floating.begin();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__first, &__tmp_5) {
            *__out.iter_deref() = ((*__first.iter_deref()) as f64);
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(((floating[(1_usize)]) == (8_f64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
