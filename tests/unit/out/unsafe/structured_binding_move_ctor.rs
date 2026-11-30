extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Movable {
    pub x: i32,
    pub y: i32,
}
impl Movable {
    pub unsafe fn construct(&mut self, mut x: i32, mut y: i32) {
        (&raw mut self.x).write(x);
        (&raw mut self.y).write(y);
    }
}
impl CopyConstructibleUnsafe for Movable {
    unsafe fn copy_constructor(&mut self, other: *const Movable) {
        (&raw mut self.x).write((*other).x);
        (&raw mut self.y).write((*other).y);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Movable {
    unsafe fn move_constructor(&mut self, other: *mut Movable) {
        (&raw mut self.x).write((*other).x);
        (&raw mut self.y).write((*other).y);
        (*other).x = 0;
        (*other).y = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
impl Clone for Movable {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Movable = <Movable>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Movable);
            __v
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Holder {
    pub xs: Vec<i32>,
    pub ys: Vec<i32>,
}
impl Holder {
    pub unsafe fn extract(&mut self) -> Holder {
        return Holder {
            xs: std::mem::take(&mut self.xs),
            ys: std::mem::take(&mut self.ys),
        };
    }
}
impl MoveConstructibleUnsafe for Holder {
    unsafe fn move_constructor(&mut self, _a0: *mut Holder) {
        (&raw mut self.xs).write(std::mem::take(&mut (*_a0).xs));
        (&raw mut self.ys).write(std::mem::take(&mut (*_a0).ys));
    }
}
impl MoveAssignableUnsafe for Holder {
    unsafe fn move_assign(&mut self, _a0: *mut Holder) -> *mut Holder {
        {
            self.xs = std::mem::take(&mut (*_a0).xs);
        };
        {
            self.ys = std::mem::take(&mut (*_a0).ys);
        };
        return &mut (*(self as *mut Holder));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: Movable = {
        let mut __v: Movable = <Movable>::zero_init();
        Movable::construct(&mut __v, { 3 }, { 4 });
        __v
    };
    let mut __decomp_2: Movable = {
        let mut __v: Movable = <Movable>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut m });
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    assert!(((__decomp_2.x) == (3)));
    assert!(((__decomp_2.y) == (4)));
    assert!(((m.x) == (0)));
    assert!(((m.y) == (0)));
    let mut h: Holder = Holder {
        xs: Vec::from([1, 2, 3]),
        ys: Vec::from([4, 5]),
    };
    let mut __decomp_3: Holder = (unsafe { Holder::extract(&mut h) });
    assert!(((__decomp_3.xs.len()) == (3_usize)));
    assert!(((__decomp_3.ys.len()) == (2_usize)));
    assert!(((__decomp_3.xs[(2_usize)]) == (3)));
    assert!(((__decomp_3.ys[(0_usize)]) == (4)));
    assert!(h.xs.is_empty());
    assert!(h.ys.is_empty());
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
