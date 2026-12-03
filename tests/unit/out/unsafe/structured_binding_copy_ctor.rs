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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(value(i32), value(i32))]
pub struct Counted {
    pub x: i32,
    pub y: i32,
}
impl ConstructibleFromUnsafe<(i32, i32)> for Counted {
    unsafe fn constructor(this: *mut Self, (mut x, mut y): (i32, i32)) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Counted {
    unsafe fn constructor(this: *mut Self, (other,): (LvalueRefUnsafe<Const<Counted>>,)) {
        let other = (other.as_ptr() as *const Counted);
        (&raw mut (*this).x).write((((*other).x) * (2)));
        (&raw mut (*this).y).write((((*other).y) * (2)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Counted {}
impl ConvertibleToUnsafe<Counted> for LvalueRefUnsafe<Const<Counted>> {}
pub unsafe fn make_counted_1(__return: *mut Counted) {
    <Counted as ConstructibleFromUnsafe<(i32, i32)>>::constructor(__return, (5, 6));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(s, Counted, (i32, i32,), (1, 2,));
    let mut __decomp_2: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        ConvertibleToUnsafe::convert(<LvalueRefUnsafe<Const<Counted>>>::bind(&s), &raw mut __v);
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
    let mut __decomp_5: Counted = {
        let mut __v: Counted = <Counted>::zero_init();
        (unsafe { make_counted_1(&raw mut __v) });
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)));
    assert!(((__decomp_5.x) == (5)));
    assert!(((__decomp_5.y) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
