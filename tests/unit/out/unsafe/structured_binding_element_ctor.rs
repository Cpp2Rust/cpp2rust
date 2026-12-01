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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Elem {
    pub v: i32,
}
impl Elem {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl CopyConstructibleUnsafe for Elem {
    unsafe fn copy_constructor(&mut self, other: *const Elem) {
        (&raw mut self.v).write((((*other).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Elem {
    unsafe fn move_constructor(&mut self, other: *mut Elem) {
        (&raw mut self.v).write((((*other).v) + (1000)));
        (*other).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
impl Clone for Elem {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Elem = <Elem>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Elem);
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
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Two {
    pub a: Elem,
    pub b: Elem,
}
impl MoveConstructibleUnsafe for Two {
    unsafe fn move_constructor(&mut self, _a0: *mut Two) {
        (&raw mut self.a).write({
            let mut __v: Elem = <Elem>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).a });
            __v
        });
        (&raw mut self.b).write({
            let mut __v: Elem = <Elem>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).b });
            __v
        });
    }
}
pub unsafe fn make_two_2() -> Two {
    return Two {
        a: {
            let mut __v: Elem = <Elem>::zero_init();
            Elem::construct(&mut __v, { 1 });
            __v
        },
        b: {
            let mut __v: Elem = <Elem>::zero_init();
            Elem::construct(&mut __v, { 2 });
            __v
        },
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: Two = Two {
        a: {
            let mut __v: Elem = <Elem>::zero_init();
            Elem::construct(&mut __v, { 1 });
            __v
        },
        b: {
            let mut __v: Elem = <Elem>::zero_init();
            Elem::construct(&mut __v, { 2 });
            __v
        },
    };
    let mut base_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut base_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    let mut __decomp_3: Two = t.clone();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (base_moves)));
    assert!(((__decomp_3.a.v) == (101)));
    assert!(((__decomp_3.b.v) == (102)));
    let __decomp_4: *mut Two = &mut t;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!((((*__decomp_4).a.v) == (1)));
    (*__decomp_4).a.v = 50;
    assert!(((t.a.v) == (50)));
    let mut __decomp_5: Two = {
        let mut __v: Two = <Two>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut t });
        __v
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == ((base_moves) + (2))));
    assert!(((__decomp_5.a.v) == (1050)));
    assert!(((__decomp_5.b.v) == (1002)));
    assert!(((t.a.v) == (-1_i32)));
    let mut before_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut before_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    let mut __decomp_6: Two = (unsafe { make_two_2() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (before_copies)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (before_moves)));
    assert!(((__decomp_6.a.v) == (1)));
    let mut p: (Elem, Elem) = (
        {
            let mut __v: Elem = <Elem>::zero_init();
            Elem::construct(&mut __v, { 7 });
            __v
        },
        {
            let mut __v: Elem = <Elem>::zero_init();
            Elem::construct(&mut __v, { 8 });
            __v
        },
    );
    before_copies = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut __decomp_7: (Elem, Elem) = p.clone();
    let x: *mut Elem = &mut *__decomp_7.get_mut::<0>();
    let y: *mut Elem = &mut *__decomp_7.get_mut::<1>();
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before_copies) + (2)))
    );
    assert!((((*x).v) == ((p.0.v) + (100))));
    assert!((((*y).v) == ((p.1.v) + (100))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
