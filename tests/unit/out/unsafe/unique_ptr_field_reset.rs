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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Data {
    pub v: i32,
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(move_constructor, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(move)]
#[constructor(constructor_1)]
pub struct Holder {
    pub data: Option<Box<Data>>,
    pub n: i32,
}
impl Holder {
    pub unsafe fn set(this: *mut Self, mut p: *mut Data) {
        (*this).data = if p.is_null() {
            None
        } else {
            Some(Box::from_raw(p))
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        unsafe {
            Holder {
                data: None,
                n: 0_i32,
            }
        }
    }
}
pub static mut trace_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn pick_holder_1(mut h: *mut Holder) -> *mut Holder {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut trace_0)) =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut trace_0)) * (10)) + (1));
    return h;
}
pub unsafe fn make_data_2(mut v: i32) -> *mut Data {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut trace_0)) =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut trace_0)) * (10)) + (2));
    return (Box::leak(Box::new(Data { v: v })) as *mut Data);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut h: Holder = <Holder>::default();
    h.n = 1;
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    {
        let mut __tmp_0 = { (Box::leak(Box::new(Data { v: 3 })) as *mut Data) };
        (*hp).data = if __tmp_0.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_0))
        }
    };
    assert!(
        (((*h
            .data
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
        .v) == (3))
    );
    (unsafe {
        Holder::set(
            &raw mut h,
            (Box::leak(Box::new(Data { v: 4 })) as *mut Data),
        )
    });
    assert!(
        (((*(*hp)
            .data
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
        .v) == (4))
    );
    (*(*hp)
        .data
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
    .v += (*hp).n;
    assert!(
        (((*h
            .data
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
        .v) == (5))
    );
    match (
        (&mut (*(unsafe { pick_holder_1(hp) })).data as *mut Option<Box<Data>>),
        { (unsafe { make_data_2(6) }) },
    ) {
        (__tmp_1, mut __tmp_2) => {
            (*__tmp_1) = if __tmp_2.is_null() {
                None
            } else {
                Some(Box::from_raw(__tmp_2))
            }
        }
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut trace_0)) == (12))
            && (((*h
                .data
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
            .v) == (6))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const trace_0);
}
