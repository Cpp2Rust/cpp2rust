extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Tracked >>)]
#[constructor(constructor_3, RvalueRefUnsafe<Tracked >)]
pub struct Tracked {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<Tracked>) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
pub unsafe fn chosen_overload_0(_a0: *const Tracked) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: *mut Tracked) -> Overload {
    return Overload_kRvalueOverload;
}
impl Holder {
    pub unsafe fn constructor_1_1(this: *mut Self, x: LvalueRefUnsafe<Tracked>) {
        let x = (x.as_ptr() as *mut Tracked);
        Tracked::constructor_2(&raw mut (*this).t, LvalueRefUnsafe::bind(x));
    }
}
impl Holder {
    pub unsafe fn constructor_1_2(this: *mut Self, x: RvalueRefUnsafe<Tracked>) {
        let x = (x.as_ptr() as *mut Tracked);
        Tracked::constructor_3(&raw mut (*this).t, RvalueRefUnsafe::bind(x));
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1_1, LvalueRefUnsafe<Tracked >)]
#[constructor(constructor_1_2, RvalueRefUnsafe<Tracked >)]
pub struct Holder {
    pub t: Tracked,
}
impl Holder {}
pub unsafe fn forward_once_2(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_0(x) });
}
pub unsafe fn forward_once_3(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_1(x) });
}
pub unsafe fn forward_twice_4(x: *mut Tracked) -> Overload {
    return (unsafe { forward_once_2(x) });
}
pub unsafe fn forward_twice_5(x: *mut Tracked) -> Overload {
    return (unsafe { forward_once_3(x) });
}
pub unsafe fn forward_into_ctor_6(__return: *mut Holder, x: *mut Tracked) {
    Holder::constructor_1_1(__return, LvalueRefUnsafe::bind(x));
    return;
}
pub unsafe fn forward_into_ctor_7(__return: *mut Holder, x: *mut Tracked) {
    Holder::constructor_1_2(__return, RvalueRefUnsafe::bind(x));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(lvalue, Tracked::constructor_1(7));
    assert!(
        (((unsafe { forward_once_2(&mut lvalue,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((lvalue.v) == (7)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = ZeroInitializationUnsafe::zero_init();
            Tracked::constructor_1(&raw mut _x, 8);
            forward_once_3(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object_unsafe!(relayed, Tracked::constructor_1(9));
    assert!(
        (((unsafe { forward_twice_4(&mut relayed,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((relayed.v) == (9)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = ZeroInitializationUnsafe::zero_init();
            Tracked::constructor_1(&raw mut _x, 10);
            forward_twice_5(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object_unsafe!(kept, Tracked::constructor_1(11));
    object_unsafe!(from_lvalue, Holder, |from_lvalue| (unsafe {
        forward_into_ctor_6(from_lvalue, &mut kept)
    }));
    assert!(((from_lvalue.t.v) == (11)));
    assert!(((from_lvalue.t.copies) == (1)));
    assert!(((from_lvalue.t.moves) == (0)));
    assert!(((kept.v) == (11)));
    object_unsafe!(from_rvalue, Holder, |from_rvalue| (unsafe {
        let mut _x: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_1(&raw mut _x, 12);
        forward_into_ctor_7(from_rvalue, &mut _x)
    }));
    assert!(((from_rvalue.t.v) == (12)));
    assert!(((from_rvalue.t.copies) == (0)));
    assert!(((from_rvalue.t.moves) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
