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
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
pub struct Tracked {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl Tracked {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write(0);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Tracked {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<Tracked>>,)) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl CopyConstructibleUnsafe for Tracked {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Tracked {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<Tracked>,)) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for Tracked {}
pub unsafe fn chosen_overload_0(_a0: *const Tracked) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: *mut Tracked) -> Overload {
    return Overload_kRvalueOverload;
}
impl Holder {
    pub unsafe fn construct_1(&mut self, x: *mut Tracked) {
        <Tracked as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Tracked>>,)>>::constructor(
            &mut self.t,
            (LvalueRefUnsafe::bind(x),),
        );
    }
}
impl Holder {
    pub unsafe fn construct_2(&mut self, x: *mut Tracked) {
        <Tracked as ConstructibleFromUnsafe<(RvalueRefUnsafe<Tracked>,)>>::constructor(
            &mut self.t,
            (RvalueRefUnsafe::bind(x),),
        );
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor)]
#[constructible_from(Tracked, construct_1, mut_ptr)]
#[constructible_from_move(Tracked, construct_2, ptr)]
pub struct Holder {
    pub t: Tracked,
}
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
pub unsafe fn forward_into_ctor_6(this: *mut Holder, x: *mut Tracked) {
    Holder::construct_1(&mut *this, x);
    return;
}
pub unsafe fn forward_into_ctor_7(this: *mut Holder, x: *mut Tracked) {
    Holder::construct_2(&mut *this, x);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(lvalue, Tracked(7));
    assert!(
        (((unsafe { forward_once_2(&mut lvalue,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((lvalue.v) == (7)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = <Tracked>::zero_init();
            Tracked::construct(&mut _x, 8);
            forward_once_3(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object_unsafe!(relayed, Tracked(9));
    assert!(
        (((unsafe { forward_twice_4(&mut relayed,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((relayed.v) == (9)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = <Tracked>::zero_init();
            Tracked::construct(&mut _x, 10);
            forward_twice_5(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    object_unsafe!(kept, Tracked(11));
    object_unsafe!(from_lvalue, Holder, |from_lvalue| (unsafe {
        forward_into_ctor_6(from_lvalue, &mut kept)
    }));
    assert!(((from_lvalue.t.v) == (11)));
    assert!(((from_lvalue.t.copies) == (1)));
    assert!(((from_lvalue.t.moves) == (0)));
    assert!(((kept.v) == (11)));
    object_unsafe!(from_rvalue, Holder, |from_rvalue| (unsafe {
        let mut _x: Tracked = <Tracked>::zero_init();
        Tracked::construct(&mut _x, 12);
        forward_into_ctor_7(from_rvalue, &mut _x)
    }));
    assert!(((from_rvalue.t.v) == (12)));
    assert!(((from_rvalue.t.copies) == (0)));
    assert!(((from_rvalue.t.moves) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
