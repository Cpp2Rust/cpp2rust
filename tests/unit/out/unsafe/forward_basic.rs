#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Tracked {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        (&raw mut (*self).v).write(v);
        (&raw mut (*self).copies).write(0);
        (&raw mut (*self).moves).write(0);
    }
    pub unsafe fn constructor_2(self: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*self).v).write((*o).v);
        (&raw mut (*self).copies).write((((*o).copies) + (1)));
        (&raw mut (*self).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(self: *mut Self, o: RvalueRef<Tracked>) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*self).v).write((*o).v);
        (&raw mut (*self).copies).write((*o).copies);
        (&raw mut (*self).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
pub unsafe fn chosen_overload_0(_a0: LvalueRef<Const<Tracked>>) -> Overload {
    let _a0 = (_a0.as_ptr() as *const Tracked);
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: RvalueRef<Tracked>) -> Overload {
    let _a0 = (_a0.as_ptr() as *mut Tracked);
    return Overload_kRvalueOverload;
}
impl Holder {
    pub unsafe fn constructor_1_1(self: *mut Self, x: LvalueRef<Tracked>) {
        let x = (x.as_ptr() as *mut Tracked);
        Tracked::constructor_2(&raw mut (*self).t, LvalueRef::bind(x));
    }
}
impl Holder {
    pub unsafe fn constructor_1_2(self: *mut Self, x: RvalueRef<Tracked>) {
        let x = (x.as_ptr() as *mut Tracked);
        Tracked::constructor_3(&raw mut (*self).t, RvalueRef::bind(x));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Holder {
    pub t: Tracked,
}
impl Holder {
    pub unsafe fn constructor_3(self: *mut Self, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = (_a0.as_ptr() as *const Holder);
        Tracked::constructor_2(&raw mut (*self).t, LvalueRef::bind(&(*_a0).t));
    }
    pub unsafe fn constructor_4(self: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        Tracked::constructor_3(&raw mut (*self).t, RvalueRef::bind(&mut (*_a0).t));
    }
}
pub unsafe fn forward_once_2(x: LvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return chosen_overload_0(LvalueRef::bind(x));
}
pub unsafe fn forward_once_3(x: RvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return chosen_overload_1(RvalueRef::bind(x));
}
pub unsafe fn forward_twice_4(x: LvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return forward_once_2(LvalueRef::bind(x));
}
pub unsafe fn forward_twice_5(x: RvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return forward_once_3(RvalueRef::bind(x));
}
pub unsafe fn forward_into_ctor_6(__return: *mut Holder, x: LvalueRef<Tracked>) {
    let x = (x.as_ptr() as *mut Tracked);
    Holder::constructor_1_1(__return, LvalueRef::bind(x));
    return;
}
pub unsafe fn forward_into_ctor_7(__return: *mut Holder, x: RvalueRef<Tracked>) {
    let x = (x.as_ptr() as *mut Tracked);
    Holder::constructor_1_2(__return, RvalueRef::bind(x));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(lvalue, Tracked::constructor_1(7));
    assert!(
        ((forward_once_2(LvalueRef::bind(&mut lvalue),) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(((lvalue.v) == (7)));
    {
        temporary!(__tmp_0: Tracked = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_0, Tracked::constructor_1(&raw mut __tmp_0, 8));
                forward_once_3(RvalueRef::bind(&mut __tmp_0))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(relayed, Tracked::constructor_1(9));
    assert!(
        ((forward_twice_4(LvalueRef::bind(&mut relayed),) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(((relayed.v) == (9)));
    {
        temporary!(__tmp_1: Tracked = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_1, Tracked::constructor_1(&raw mut __tmp_1, 10));
                forward_twice_5(RvalueRef::bind(&mut __tmp_1))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(kept, Tracked::constructor_1(11));
    object!(from_lvalue, (Holder), |from_lvalue| forward_into_ctor_6(
        from_lvalue,
        LvalueRef::bind(&mut kept),
    ));
    assert!(((from_lvalue.t.v) == (11)));
    assert!(((from_lvalue.t.copies) == (1)));
    assert!(((from_lvalue.t.moves) == (0)));
    assert!(((kept.v) == (11)));
    object!(from_rvalue, (Holder), |from_rvalue| {
        temporary!(__tmp_2: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2, Tracked::constructor_1(&raw mut __tmp_2, 12));
            forward_into_ctor_7(from_rvalue, RvalueRef::bind(&mut __tmp_2))
        })
    });
    assert!(((from_rvalue.t.v) == (12)));
    assert!(((from_rvalue.t.copies) == (0)));
    assert!(((from_rvalue.t.moves) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
