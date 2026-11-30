extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Counted {
    pub x: i32,
    pub y: i32,
}
impl Counted {
    pub unsafe fn construct(&mut self, mut x: i32, mut y: i32) {
        (&raw mut self.x).write(x);
        (&raw mut self.y).write(y);
    }
}
impl CopyConstructibleUnsafe for Counted {
    unsafe fn copy_constructor(&mut self, other: *const Counted) {
        (&raw mut self.x).write((((*other).x) * (2)));
        (&raw mut self.y).write((((*other).y) * (2)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Counted {
    unsafe fn copy_assign(&mut self, _a0: *const Counted) -> *mut Counted {
        self.x = (*_a0).x;
        self.y = (*_a0).y;
        return &mut (*(self as *mut Counted));
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Counted = <Counted>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Counted);
            __v
        }
    }
}
pub unsafe fn make_counted_1() -> Counted {
    return {
        let mut __v: Counted = <Counted>::zero_init();
        Counted::construct(&mut __v, { 5 }, { 6 });
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        Counted::construct(&mut __v, { 1 }, { 2 });
        __v
    };
    let mut __decomp_2: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &s });
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!(((__decomp_2.x) == (2)));
    assert!(((__decomp_2.y) == (4)));
    let __decomp_3: *mut Counted = &mut s;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!((((*__decomp_3).x) == (1)));
    assert!((((*__decomp_3).y) == (2)));
    let __decomp_4: *const Counted = &s;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!((((*__decomp_4).x) == (1)));
    let mut __decomp_5: Counted = (unsafe { make_counted_1() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!(((__decomp_5.x) == (5)));
    assert!(((__decomp_5.y) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
