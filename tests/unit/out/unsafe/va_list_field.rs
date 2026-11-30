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
    let mut guard: Guard_1 = {
        let mut __v: Guard_1 = <Guard_1>::zero_init();
        Guard_1::construct(&mut __v, { &mut ap });
        __v
    };
    let _dtor_guard = std::mem::DropGuard::new(&raw mut guard, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(*const VaArg , construct, mut_ptr)]
pub struct Guard_1 {
    pub ap: *mut *const VaArg,
    pub active: bool,
}
impl Guard_1 {
    pub unsafe fn construct(&mut self, val: *mut *const VaArg) {
        (&raw mut self.ap).write(val);
        (&raw mut self.active).write(true);
    }
    pub unsafe fn destructor(&mut self) {
        if self.active {}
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
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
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
