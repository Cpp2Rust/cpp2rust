extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn array_ref_0(a: *mut [u64; 3]) -> u64 {
    (*a)[(0) as usize] = ((*a)[(0) as usize]).wrapping_add(1_u64);
    return (*a)[((3_u64 as u64).wrapping_sub(1_u64)) as usize];
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct PtrCtor_unsigned_long_ {
    pub v: u64,
}
impl ConstructibleFromUnsafe<(*const u64,)> for PtrCtor_unsigned_long_ {
    unsafe fn constructor(this: *mut Self, (mut p,): (*const u64,)) {
        (&raw mut (*this).v).write((*p.offset((1) as isize)));
    }
}
impl ConvertibleToUnsafe<PtrCtor_unsigned_long_> for *const u64 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<*const u64>>,)> for PtrCtor_unsigned_long_ {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<*const u64>>,)) {
        unsafe {
            <PtrCtor_unsigned_long_ as ConstructibleFromUnsafe<(*const u64,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<PtrCtor_unsigned_long_> for LvalueRefUnsafe<Const<*const u64>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<*const u64>,)> for PtrCtor_unsigned_long_ {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<*const u64>,)) {
        unsafe {
            <PtrCtor_unsigned_long_ as ConstructibleFromUnsafe<(*const u64,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<PtrCtor_unsigned_long_> for RvalueRefUnsafe<*const u64> {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RefCtor_unsigned_long_ {
    pub v: u64,
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<u64>>,)> for RefCtor_unsigned_long_ {
    unsafe fn constructor(this: *mut Self, (x,): (LvalueRefUnsafe<Const<u64>>,)) {
        let x = (x.as_ptr() as *const u64);
        (&raw mut (*this).v).write((*x).wrapping_add(1_u64));
    }
}
impl ConvertibleToUnsafe<RefCtor_unsigned_long_> for LvalueRefUnsafe<Const<u64>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<u64>,)> for RefCtor_unsigned_long_ {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<u64>,)) {
        unsafe {
            <RefCtor_unsigned_long_ as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<u64 >>,)>>::constructor(this, (src.into(),))
        }
    }
}
impl ConvertibleToUnsafe<RefCtor_unsigned_long_> for RvalueRefUnsafe<u64> {}
pub unsafe fn neg_ll_1() -> i64 {
    return -9000000_i64;
}
pub unsafe fn neg_char_2() -> libc::c_char {
    return (b'\x80' as libc::c_char);
}
pub unsafe fn neg_int_3() -> i32 {
    return -1;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a1: [usize; 3] = [1_usize, 2_usize, 3_usize];
    assert!(((unsafe { array_ref_0(&mut *(&raw mut a1).cast::<[u64; 3]>(),) }) == (3_u64)));
    assert!(((a1[(0) as usize]) == (2_usize)));
    let mut a2: [usize; 2] = [4_usize, 5_usize];
    object_unsafe!(
        pc,
        PtrCtor_unsigned_long_,
        (*const u64,),
        (((a2.as_mut_ptr()).cast_const() as *const usize).cast::<u64>(),)
    );
    assert!(((pc.v) == (5_u64)));
    let mut v1: usize = 6_usize;
    object_unsafe!(
        rc,
        RefCtor_unsigned_long_,
        (LvalueRefUnsafe<Const<u64>>,),
        (LvalueRefUnsafe::bind(&*(&raw const v1).cast::<u64>()),)
    );
    assert!(((rc.v) == (7_u64)));
    assert!(((unsafe { neg_ll_1() }) == (-9000000_i32 as i64)));
    assert!((((unsafe { neg_char_2() }) as i32) == ((b'\x80' as libc::c_char) as i32)));
    assert!(((unsafe { neg_int_3() }) == (-1_i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
