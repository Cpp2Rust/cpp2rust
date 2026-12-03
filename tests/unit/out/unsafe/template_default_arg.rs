extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct A {
    pub v: i32,
}
impl ConstructibleFromUnsafe<()> for A {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).v).write(1);
    }
}
impl ConstructibleFromUnsafe<(i32,)> for A {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<A> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for A {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <A as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<A> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for A {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <A as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<A> for RvalueRefUnsafe<i32> {}
impl Default for A {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: A = <A>::zero_init();
                <A as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct B {
    pub v: i32,
}
impl ConstructibleFromUnsafe<()> for B {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).v).write(2);
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: B = <B>::zero_init();
                <B as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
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
pub struct NoDefault {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for NoDefault {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<NoDefault> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for NoDefault {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <NoDefault as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<NoDefault> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for NoDefault {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <NoDefault as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<NoDefault> for RvalueRefUnsafe<i32> {}
pub unsafe fn used_0(mut x: A) -> i32 {
    return x.v;
}
pub unsafe fn used_1(mut x: B) -> i32 {
    return x.v;
}
pub unsafe fn scaled_2(mut x: A, mut n: i32) -> i32 {
    return ((x.v) * (n));
}
pub unsafe fn always_given_3(mut x: NoDefault) -> i32 {
    return x.v;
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
pub struct S_NoDefault_ {
    pub v: i32,
}
impl S_NoDefault_ {
    pub unsafe fn get(this: *const Self, mut t: NoDefault) -> i32 {
        return (((*this).v) + (t.v));
    }
}
impl ConstructibleFromUnsafe<(i32,)> for S_NoDefault_ {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<S_NoDefault_> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for S_NoDefault_ {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <S_NoDefault_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<S_NoDefault_> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for S_NoDefault_ {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <S_NoDefault_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<S_NoDefault_> for RvalueRefUnsafe<i32> {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        ((unsafe {
            used_0({
                let mut __v: A = <A>::zero_init();
                <A as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            })
        }) == (1))
    );
    assert!(
        ((unsafe {
            used_0({
                let mut __v: A = <A>::zero_init();
                <A as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (5,));
                __v
            })
        }) == (5))
    );
    assert!(
        ((unsafe {
            used_1({
                let mut __v: B = <B>::zero_init();
                <B as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            })
        }) == (2))
    );
    assert!(
        ((unsafe {
            scaled_2(
                {
                    let mut __v: A = <A>::zero_init();
                    <A as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
                    __v
                },
                (::std::mem::size_of::<A>() as i32),
            )
        }) == ((3) * (::std::mem::size_of::<A>() as i32)))
    );
    assert!(
        ((unsafe {
            scaled_2(
                {
                    let mut __v: A = <A>::zero_init();
                    <A as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
                    __v
                },
                2,
            )
        }) == (6))
    );
    assert!(
        ((unsafe {
            always_given_3({
                let mut __v: NoDefault = <NoDefault>::zero_init();
                <NoDefault as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
                __v
            })
        }) == (3))
    );
    object_unsafe!(s, S_NoDefault_, (i32,), (1,));
    assert!(
        ((unsafe {
            S_NoDefault_::get(&raw const s, {
                let mut __v: NoDefault = <NoDefault>::zero_init();
                <NoDefault as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (4,));
                __v
            })
        }) == (5))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
