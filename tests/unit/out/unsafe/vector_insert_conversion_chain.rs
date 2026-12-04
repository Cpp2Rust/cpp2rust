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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(conversion_function_1, i32, const_lvalue_ref)]
pub struct Ratio {
    pub num: i32,
}
impl Ratio {
    pub unsafe fn conversion_function_1(this: LvalueRefUnsafe<Const<Ratio>>, __return: *mut i32) {
        let this = this.as_ptr() as *mut Ratio;
        __return.write((*this).num);
        return;
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(conversion_function_1, i16, const_lvalue_ref)]
#[conversion_function(conversion_function_2, i64, const_lvalue_ref)]
pub struct Level {
    pub raw_: i32,
}
impl Level {
    pub unsafe fn conversion_function_1(this: LvalueRefUnsafe<Const<Level>>, __return: *mut i16) {
        let this = this.as_ptr() as *mut Level;
        __return.write(((*this).raw_ as i16));
        return;
    }
    pub unsafe fn conversion_function_2(this: LvalueRefUnsafe<Const<Level>>, __return: *mut i64) {
        let this = this.as_ptr() as *mut Level;
        __return.write((((*this).raw_ as i64) * (100_i64)));
        return;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ratios: [Ratio; 2] = [Ratio { num: 1 }, Ratio { num: 2 }];
    let mut longs: Vec<i64> = Vec::new();
    {
        let mut __tmp_0 = { <UnsafeRandomAccessIterator<i64>>::from(longs.end()) };
        let mut __tmp_1 = { ratios.as_mut_ptr().offset((2) as isize) };
        let __off =
            __tmp_0.iter_distance(&UnsafeRandomAccessIterator::Vec(longs.as_mut_ptr())) as usize;
        let mut __tmp: Vec<i64> = Vec::new();
        let mut __it = ratios.as_mut_ptr();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_1) {
            __tmp.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __tmp.as_mut_ptr().add(__tmp.len() - 1),
                (LvalueRefUnsafe::<Const<Ratio>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        longs.splice(__off..__off, __tmp);
        UnsafeRandomAccessIterator::Vec(longs.as_mut_ptr().add(__off))
    };
    assert!(((longs[(0_usize)]) == (1_i64)) && ((longs[(1_usize)]) == (2_i64)));
    let mut levels: [Level; 2] = [Level { raw_: 3 }, Level { raw_: 4 }];
    let mut ints: Vec<i32> = Vec::new();
    {
        let mut __tmp_2 = { <UnsafeRandomAccessIterator<i32>>::from(ints.end()) };
        let mut __tmp_3 = { levels.as_mut_ptr().offset((2) as isize) };
        let __off =
            __tmp_2.iter_distance(&UnsafeRandomAccessIterator::Vec(ints.as_mut_ptr())) as usize;
        let mut __tmp: Vec<i32> = Vec::new();
        let mut __it = levels.as_mut_ptr();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_3) {
            __tmp.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __tmp.as_mut_ptr().add(__tmp.len() - 1),
                (LvalueRefUnsafe::<Const<Level>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        ints.splice(__off..__off, __tmp);
        UnsafeRandomAccessIterator::Vec(ints.as_mut_ptr().add(__off))
    };
    assert!(((ints[(0_usize)]) == (3)) && ((ints[(1_usize)]) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
