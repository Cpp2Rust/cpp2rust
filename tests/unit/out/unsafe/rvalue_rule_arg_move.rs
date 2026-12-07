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
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Elem >>)]
#[constructor(constructor_3, RvalueRef<Elem >)]
pub struct Elem {
    pub v: i32,
}
impl Elem {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Elem>>) {
        let o = (o.as_ptr() as *const Elem);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Elem>) {
        let o = (o.as_ptr() as *mut Elem);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> = {
        let mut __v: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::reserve(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>(),
        4_usize,
    );
    object!(a, Elem::constructor_1(1));
    object!(b, Elem::constructor_1(2));
    UnsafeCxxVector::insert_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>(),
        <UnsafeRandomAccessIterator<Elem>>::from(UnsafeCxxVector::end(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>(),
        )),
        (&mut a).bind::<RvalueRef<Elem>>(),
    );
    UnsafeCxxVector::insert(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>(),
        <UnsafeRandomAccessIterator<Elem>>::from(UnsafeCxxVector::end(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>(),
        )),
        (&mut b).bind::<LvalueRef<Const<Elem>>>(),
    );
    let mut ok: bool = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)))
        && (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>(),
            0_usize,
        ))
        .v) == (1)))
        && (((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>(),
            1_usize,
        ))
        .v) == (2));
    let mut pa: *mut Elem = (&mut a as *mut Elem);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)),
        ((*pa).v),
    );
    return if ok { 0 } else { 1 };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
