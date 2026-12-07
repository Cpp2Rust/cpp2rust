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
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
pub struct S {
    pub v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub n: [i32; 2],
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write({
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, ((x as usize), (&mut x).bind()));
            __v
        });
        (&raw mut (*this).n).write([x, ((x) + (1))]);
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct T {
    pub v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl T {
    pub unsafe fn size(this: *const Self) -> i32 {
        return ((UnsafeCxxVector::size(
            (&(*this).v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind(),
        )) as i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for T {
    fn default() -> Self {
        unsafe {
            T {
                v: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
pub unsafe fn sum_0(s: *const S) -> i32 {
    return ((((UnsafeCxxVector::size(
        (&(*s).v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
    )) as i32)
        + ((*s).n[(0) as usize]))
        + ((*s).n[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!(((sum_0(&s,)) == (7)));
    assert!(((shuffle_1(3,)) == (10)));
    let mut t: T = T {
        v: {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([1, 2]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        },
    };
    assert!(((T::size(&raw const t,)) == (2)));
    return 0;
}
impl S {}
impl T {}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S, |b| <S as MoveConstructible>::move_constructor(
        b,
        RvalueRef::bind(&mut a)
    ));
    assert!(UnsafeCxxVector::empty(
        (&mut a.v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
    ));
    object!(c, S::constructor_1(1));
    assign!(c = RvalueRef(b));
    assert!(UnsafeCxxVector::empty(
        (&mut b.v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
    ));
    let mut t: T = T {
        v: {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([1]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        },
    };
    object!(u, T, |u| <T as MoveConstructible>::move_constructor(
        u,
        RvalueRef::bind(&mut t)
    ));
    let mut w: T = <T>::default();
    assign!(w = RvalueRef(u));
    assert!(
        (((T::size(&raw const t,)) == (0)) && ((T::size(&raw const u,)) == (0)))
            && ((T::size(&raw const w,)) == (1))
    );
    return sum_0(&c);
}
pub unsafe fn __cpp2rust_init_globals() {}
