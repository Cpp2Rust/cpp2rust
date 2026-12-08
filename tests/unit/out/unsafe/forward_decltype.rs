#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Tracked >>)]
#[constructor(constructor_3, RvalueRef<Tracked >)]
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
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Tracked>) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl IsNothrowMoveConstructible for Tracked {
    type Type = FalseType;
}
impl IsCopyConstructible for Tracked {
    type Type = TrueType;
}
pub unsafe fn chosen_overload_0(_a0: *const Tracked) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: *mut Tracked) -> Overload {
    return Overload_kRvalueOverload;
}
pub unsafe fn forward_by_decltype_2(x: *mut Tracked) -> Overload {
    return chosen_overload_0(x);
}
pub unsafe fn forward_by_decltype_3(x: *mut Tracked) -> Overload {
    return chosen_overload_1(x);
}
pub unsafe fn forward_abbreviated_4(x: *mut Tracked) -> Overload {
    return chosen_overload_0(x);
}
pub unsafe fn forward_abbreviated_5(x: *mut Tracked) -> Overload {
    return chosen_overload_1(x);
}
pub unsafe fn forward_abbreviated_pack_6(args_0: *mut Tracked, args_1: *mut Tracked) -> i32 {
    return ((chosen_overload_0(args_0) as i32) + (chosen_overload_1(args_1) as i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Tracked::constructor_1(3));
    assert!(((forward_by_decltype_2(&mut a,) as i32) == (Overload_kLvalueOverload as i32)));
    assert!(((a.v) == (3)));
    assert!(
        ((forward_by_decltype_3(temporary!(Tracked::constructor_1(4)),) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(b, Tracked::constructor_1(5));
    assert!(((forward_abbreviated_4(&mut b,) as i32) == (Overload_kLvalueOverload as i32)));
    assert!(((b.v) == (5)));
    assert!(
        ((forward_abbreviated_5(temporary!(Tracked::constructor_1(6)),) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object!(c, Tracked::constructor_1(7));
    assert!(
        ((forward_abbreviated_pack_6(&mut c, temporary!(Tracked::constructor_1(8)),))
            == ((Overload_kLvalueOverload as i32) + (Overload_kRvalueOverload as i32)))
    );
    assert!(((c.v) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
