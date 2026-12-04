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
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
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
pub unsafe fn chosen_overload_2(_a0: *const i32) -> Overload {
    return Overload_kIntLvalueOverload;
}
pub unsafe fn chosen_overload_3(_a0: *mut i32) -> Overload {
    return Overload_kIntRvalueOverload;
}
pub unsafe fn copy_or_move_into_param_4(__return: *mut Tracked, t: ParameterObjectUnsafe<Tracked>) {
    let t = (t.as_ptr() as *mut Tracked);
    Tracked::constructor_3(__return, RvalueRefUnsafe::bind(t));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, Tracked::constructor_1(5));
    assert!((((unsafe { chosen_overload_0(&a,) }) as i32) == (Overload_kLvalueOverload as i32)));
    assert!(((a.v) == (5)));
    assert!(
        (((unsafe { chosen_overload_1(&mut a,) }) as i32) == (Overload_kRvalueOverload as i32))
    );
    assert!(((a.v) == (5)));
    object_unsafe!(b, Tracked::constructor_1(6));
    object_unsafe!(moved, Tracked, |moved| (unsafe {
        let mut _t: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_3(&raw mut _t, RvalueRefUnsafe::bind(&mut b));
        copy_or_move_into_param_4(moved, ParameterObjectUnsafe::bind(&mut _t))
    }));
    assert!(((moved.v) == (6)));
    assert!(((moved.copies) == (0)));
    assert!(((moved.moves) == (2)));
    assert!(((b.v) == (0)));
    object_unsafe!(c, Tracked::constructor_1(7));
    object_unsafe!(copied, Tracked, |copied| (unsafe {
        let mut _t: Tracked = ZeroInitializationUnsafe::zero_init();
        Tracked::constructor_2(&raw mut _t, LvalueRefUnsafe::bind(&c));
        copy_or_move_into_param_4(copied, ParameterObjectUnsafe::bind(&mut _t))
    }));
    assert!(((copied.v) == (7)));
    assert!(((copied.copies) == (1)));
    assert!(((copied.moves) == (1)));
    assert!(((c.v) == (7)));
    let mut i: i32 = 8;
    assert!((((unsafe { chosen_overload_2(&i,) }) as i32) == (Overload_kIntLvalueOverload as i32)));
    assert!(
        (((unsafe { chosen_overload_3(&mut i,) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(
        (((unsafe { chosen_overload_3(&mut i,) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(((i) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
