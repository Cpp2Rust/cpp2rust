#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32, i32)]
#[constructor(constructor_2, LvalueRef<Const<Movable >>)]
#[constructor(constructor_3, RvalueRef<Movable >)]
pub struct Movable {
    pub x: i32,
    pub y: i32,
}
impl Movable {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Movable>>) {
        let other = (other.as_ptr() as *const Movable);
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<Movable>) {
        let other = (other.as_ptr() as *mut Movable);
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*other).x = 0;
        (*other).y = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Holder {
    pub xs: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub ys: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl Holder {
    pub unsafe fn extract(this: *mut Self, __return: *mut Holder) {
        __return.write(Holder {
            xs: {
                let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                    ZeroInitialization::zero_init();
                MoveConstructible::move_constructor(
                    &raw mut __v,
                    (&mut (*this).xs)
                        .bind::<RvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                );
                __v
            },
            ys: {
                let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                    ZeroInitialization::zero_init();
                MoveConstructible::move_constructor(
                    &raw mut __v,
                    (&mut (*this).ys)
                        .bind::<RvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                );
                __v
            },
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        unsafe {
            Holder {
                xs: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
                ys: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, Movable::constructor_1(3, 4));
    object!(__decomp_2, Movable::constructor_3(RvalueRef::bind(&mut m)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    assert!(((__decomp_2.x) == (3)));
    assert!(((__decomp_2.y) == (4)));
    assert!(((m.x) == (0)));
    assert!(((m.y) == (0)));
    let mut h: Holder = Holder {
        xs: {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                ((&mut { UnsafeCxxInitializerList::new([1, 2, 3]) })
                    .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
            );
            __v
        },
        ys: {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                ((&mut { UnsafeCxxInitializerList::new([4, 5]) })
                    .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
            );
            __v
        },
    };
    object!(__decomp_3, Holder, |__decomp_3| Holder::extract(
        &raw mut h, __decomp_3,
    ));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut __decomp_3.xs)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (3_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut __decomp_3.ys)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (2_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut __decomp_3.xs)
                .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            2_usize
        )) == (3))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut __decomp_3.ys)
                .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize
        )) == (4))
    );
    assert!(UnsafeCxxVector::empty((&mut h.xs).bind::<LvalueRef<
        Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    >>()));
    assert!(UnsafeCxxVector::empty((&mut h.ys).bind::<LvalueRef<
        Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    >>()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
