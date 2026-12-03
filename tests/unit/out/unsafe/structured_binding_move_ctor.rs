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
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(value(i32), value(i32))]
pub struct Movable {
    pub x: i32,
    pub y: i32,
}
impl ConstructibleFromUnsafe<(i32, i32)> for Movable {
    unsafe fn constructor(this: *mut Self, (mut x, mut y): (i32, i32)) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Movable {
    unsafe fn constructor(this: *mut Self, (other,): (LvalueRefUnsafe<Const<Movable>>,)) {
        let other = (other.as_ptr() as *const Movable);
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Movable {}
impl ConvertibleToUnsafe<Movable> for LvalueRefUnsafe<Const<Movable>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Movable {
    unsafe fn constructor(this: *mut Self, (other,): (RvalueRefUnsafe<Movable>,)) {
        let other = (other.as_ptr() as *mut Movable);
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*other).x = 0;
        (*other).y = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Movable {}
impl ConvertibleToUnsafe<Movable> for RvalueRefUnsafe<Movable> {}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Holder {
    pub xs: Vec<i32>,
    pub ys: Vec<i32>,
}
impl Holder {
    pub unsafe fn extract(this: *mut Self, __return: *mut Holder) {
        __return.write(Holder {
            xs: std::mem::take(&mut (*this).xs),
            ys: std::mem::take(&mut (*this).ys),
        });
        return;
    }
}
impl ConstructibleFromUnsafe<()> for Holder {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).xs).write(Vec::new());
        (&raw mut (*this).ys).write(Vec::new());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(m, Movable, (i32, i32,), (3, 4,));
    let mut __decomp_2: Movable = {
        let mut __v: Movable = <Movable>::zero_init();
        ConvertibleToUnsafe::convert(<RvalueRefUnsafe<Movable>>::bind(&mut m), &raw mut __v);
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
    let mut __decomp_3: Holder = {
        let mut __v: Holder = <Holder>::zero_init();
        (unsafe { Holder::extract(&raw mut h, &raw mut __v) });
        __v
    };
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
