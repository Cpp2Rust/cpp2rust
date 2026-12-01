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
impl CopyConstructibleUnsafe for Tracked {
    unsafe fn copy_constructor(&mut self, o: *const Tracked) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl MoveConstructibleUnsafe for Tracked {
    unsafe fn move_constructor(&mut self, o: *mut Tracked) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Tracked = <Tracked>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Tracked);
            __v
        }
    }
}
pub unsafe fn chosen_overload_0(_a0: *const Tracked) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: *mut Tracked) -> Overload {
    return Overload_kRvalueOverload;
}
impl Holder {
    pub unsafe fn construct_1(&mut self, x: *mut Tracked) {
        (&raw mut self.t).write({
            let mut __v: Tracked = <Tracked>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, { x });
            __v
        });
    }
}
impl Holder {
    pub unsafe fn construct_2(&mut self, x: *mut Tracked) {
        (&raw mut self.t).write({
            let mut __v: Tracked = <Tracked>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { x });
            __v
        });
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(Tracked, construct_1, mut_ptr)]
#[cpp_from_move(Tracked, construct_2, ptr)]
pub struct Holder {
    pub t: Tracked,
}
impl MoveConstructibleUnsafe for Holder {
    unsafe fn move_constructor(&mut self, _a0: *mut Holder) {
        (&raw mut self.t).write({
            let mut __v: Tracked = <Tracked>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).t });
            __v
        });
    }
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
pub unsafe fn forward_into_ctor_6(x: *mut Tracked) -> Holder {
    return {
        let mut __v: Holder = <Holder>::zero_init();
        Holder::construct_1(&mut __v, { x });
        __v
    };
}
pub unsafe fn forward_into_ctor_7(x: *mut Tracked) -> Holder {
    return {
        let mut __v: Holder = <Holder>::zero_init();
        Holder::construct_2(&mut __v, { x });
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
    let mut lvalue: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct(&mut __v, { 7 });
        __v
    };
    assert!(
        (((unsafe { forward_once_2(&mut lvalue,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((lvalue.v) == (7)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct(&mut __v, { 8 });
                __v
            };
            forward_once_3(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut relayed: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct(&mut __v, { 9 });
        __v
    };
    assert!(
        (((unsafe { forward_twice_4(&mut relayed,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((relayed.v) == (9)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct(&mut __v, { 10 });
                __v
            };
            forward_twice_5(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut kept: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct(&mut __v, { 11 });
        __v
    };
    let mut from_lvalue: Holder = (unsafe { forward_into_ctor_6(&mut kept) });
    assert!(((from_lvalue.t.v) == (11)));
    assert!(((from_lvalue.t.copies) == (1)));
    assert!(((from_lvalue.t.moves) == (0)));
    assert!(((kept.v) == (11)));
    let mut from_rvalue: Holder = (unsafe {
        let mut _x: Tracked = {
            let mut __v: Tracked = <Tracked>::zero_init();
            Tracked::construct(&mut __v, { 12 });
            __v
        };
        forward_into_ctor_7(&mut _x)
    });
    assert!(((from_rvalue.t.v) == (12)));
    assert!(((from_rvalue.t.copies) == (0)));
    assert!(((from_rvalue.t.moves) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
