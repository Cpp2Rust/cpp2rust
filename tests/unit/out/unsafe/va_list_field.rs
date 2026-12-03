extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sum_0(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    object_unsafe!(guard, Guard_1, (*mut *const VaArg,), (&mut ap,));
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                total += (*guard.ap).arg::<i32>();
            }
            i.prefix_inc();
        }
    }
    return total;
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    CopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy)]
pub struct Guard_1 {
    pub ap: *mut *const VaArg,
    pub active: bool,
}
impl ConstructibleFromUnsafe<(*mut *const VaArg,)> for Guard_1 {
    unsafe fn constructor(this: *mut Self, (val,): (*mut *const VaArg,)) {
        (&raw mut (*this).ap).write(val);
        (&raw mut (*this).active).write(true);
    }
}
impl ConvertibleToUnsafe<Guard_1> for *mut *const VaArg {}
impl DestructibleUnsafe for Guard_1 {
    unsafe fn destroy(this: *mut Self) {
        if (*this).active {}
    }
}
pub unsafe fn sum_ptr_2(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut cursor: Cursor_3 = Cursor_3 {
        ap: (&mut ap as *mut *const VaArg),
    };
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                total += (*cursor.ap).arg::<i32>();
            }
            i.prefix_inc();
        }
    };
    return total;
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
pub struct Cursor_3 {
    pub ap: *mut *const VaArg,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((unsafe { sum_0(3, Box::new([(1).into(), (2).into(), (3).into(),])) }) == (6)));
    assert!(((unsafe { sum_ptr_2(2, Box::new([(4).into(), (5).into(),])) }) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
