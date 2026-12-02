extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(mut list: Vec<i32>) {}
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
pub struct Pair {
    pub a: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Holder {
    pub p: Pair,
}
impl Holder {
    pub unsafe fn operator_assign_1(&mut self, o: *mut Pair) -> *mut Holder {
        self.p = (*o);
        return &mut (*(self as *mut Holder));
    }
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.p).write(Pair { a: 0, b: 0 });
    }
}
impl DefaultConstructibleUnsafe for Holder {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Holder::construct_1(&mut *self);
        }
    }
}
impl Default for Holder {
    fn default() -> Self {
        unsafe {
            Holder {
                p: Pair { a: 0, b: 0 },
            }
        }
    }
}
pub unsafe fn sum_1(p: *const Pair) -> i32 {
    return (((*p).a) + ((*p).b));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Seven {
    pub v: i32,
}
impl Seven {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.v).write(7);
    }
}
impl DefaultConstructibleUnsafe for Seven {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Seven::construct_1(&mut *self);
        }
    }
}
impl Default for Seven {
    fn default() -> Self {
        unsafe { Seven { v: 7 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i1: i32 = 3;
    let mut i2: i32 = 0_i32;
    let mut carr1: [i32; 2] = [1, 2];
    let mut carr2: [i32; 3] = [1, 0_i32, 0_i32];
    let mut arr: [i32; 3] = [1, 2, 3];
    let mut vec_: Vec<i32> = Vec::from([1, 2, 3]);
    (unsafe { f_0(Vec::from([1, 2, 3, 4])) });
    let mut p: Pair = Pair { a: 1, b: 2 };
    let mut h: Holder = <Holder>::zero_init();
    Holder::construct_1(&mut h);
    (unsafe { Holder::operator_assign_1(&mut h, &mut p) });
    assert!(((h.p.a) == (1)) && ((h.p.b) == (2)));
    assert!(((unsafe { sum_1(&p,) }) == (3)));
    let mut sevens: [Seven; 4] = [<Seven>::default(); 4];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                assert!(((sevens[(i) as usize].v) == (7)));
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
