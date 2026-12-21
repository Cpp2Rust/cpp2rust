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
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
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
pub unsafe fn chosen_overload_2(_a0: LvalueRef<Const<i32>>) -> Overload {
    let _a0 = (_a0.as_ptr() as *const i32);
    return Overload_kIntLvalueOverload;
}
pub unsafe fn chosen_overload_3(_a0: RvalueRef<i32>) -> Overload {
    let _a0 = (_a0.as_ptr() as *mut i32);
    return Overload_kIntRvalueOverload;
}
pub unsafe fn forward_pack_4() -> i32 {
    let mut digits: i32 = 0;
    ();
    return digits;
}
pub unsafe fn forward_pack_5(args: LvalueRef<Tracked>) -> i32 {
    let args = (args.as_ptr() as *mut Tracked);
    let mut digits: i32 = 0;
    digits = (((digits) * (10)) + (chosen_overload_0(LvalueRef::bind(args)) as i32));
    return digits;
}
pub unsafe fn forward_pack_6(args: RvalueRef<Tracked>) -> i32 {
    let args = (args.as_ptr() as *mut Tracked);
    let mut digits: i32 = 0;
    digits = (((digits) * (10)) + (chosen_overload_1(RvalueRef::bind(args)) as i32));
    return digits;
}
pub unsafe fn forward_pack_7(
    args_0: LvalueRef<Tracked>,
    args_1: RvalueRef<Tracked>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let args_0 = (args_0.as_ptr() as *mut Tracked);
    let args_1 = (args_1.as_ptr() as *mut Tracked);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let mut digits: i32 = 0;
    {
        digits = (((digits) * (10)) + (chosen_overload_0(LvalueRef::bind(args_0)) as i32));
        {
            digits = (((digits) * (10)) + (chosen_overload_1(RvalueRef::bind(args_1)) as i32));
            {
                digits = (((digits) * (10)) + (chosen_overload_2(LvalueRef::bind(args_2)) as i32));
                digits = (((digits) * (10)) + (chosen_overload_3(RvalueRef::bind(args_3)) as i32))
            }
        }
    };
    return digits;
}
impl Pair {
    pub unsafe fn constructor_1_1(self: *mut Self, x: LvalueRef<Tracked>, y: RvalueRef<Tracked>) {
        let x = (x.as_ptr() as *mut Tracked);
        let y = (y.as_ptr() as *mut Tracked);
        Tracked::constructor_2(&raw mut (*self).a, LvalueRef::bind(x));
        Tracked::constructor_3(&raw mut (*self).b, RvalueRef::bind(y));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Pair {
    pub a: Tracked,
    pub b: Tracked,
}
impl Pair {
    pub unsafe fn constructor_3(self: *mut Self, _a0: LvalueRef<Const<Pair>>) {
        let _a0 = (_a0.as_ptr() as *const Pair);
        Tracked::constructor_2(&raw mut (*self).a, LvalueRef::bind(&(*_a0).a));
        Tracked::constructor_2(&raw mut (*self).b, LvalueRef::bind(&(*_a0).b));
    }
    pub unsafe fn constructor_4(self: *mut Self, _a0: RvalueRef<Pair>) {
        let _a0 = (_a0.as_ptr() as *mut Pair);
        Tracked::constructor_3(&raw mut (*self).a, RvalueRef::bind(&mut (*_a0).a));
        Tracked::constructor_3(&raw mut (*self).b, RvalueRef::bind(&mut (*_a0).b));
    }
}
pub unsafe fn forward_pack_into_ctor_8(
    __return: *mut Pair,
    args_0: LvalueRef<Tracked>,
    args_1: RvalueRef<Tracked>,
) {
    let args_0 = (args_0.as_ptr() as *mut Tracked);
    let args_1 = (args_1.as_ptr() as *mut Tracked);
    Pair::constructor_1_1(__return, LvalueRef::bind(args_0), RvalueRef::bind(args_1));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((forward_pack_4()) == (0)));
    object!(a, Tracked::constructor_1(1));
    assert!(((forward_pack_5(LvalueRef::bind(&mut a),)) == (Overload_kLvalueOverload as i32)));
    assert!(((a.v) == (1)));
    {
        temporary!(__tmp_0: Tracked = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_0, Tracked::constructor_1(&raw mut __tmp_0, 2));
                forward_pack_6(RvalueRef::bind(&mut __tmp_0))
            }) == (Overload_kRvalueOverload as i32))
        )
    };
    let mut i: i32 = 3;
    {
        temporary!(__tmp_1: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_1, Tracked::constructor_1(&raw mut __tmp_1, 4));
                temporary!(__tmp_2 = 5);
                forward_pack_7(
                    LvalueRef::bind(&mut a),
                    RvalueRef::bind(&mut __tmp_1),
                    LvalueRef::bind(&mut i),
                    RvalueRef::bind(&mut __tmp_2),
                )
            }) == (1234))
        )
    };
    assert!(((a.v) == (1)));
    assert!(((i) == (3)));
    object!(lhs, Tracked::constructor_1(6));
    object!(p, (Pair), |p| {
        temporary!(__tmp_3: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3, Tracked::constructor_1(&raw mut __tmp_3, 7));
            forward_pack_into_ctor_8(p, LvalueRef::bind(&mut lhs), RvalueRef::bind(&mut __tmp_3))
        })
    });
    assert!(((p.a.v) == (6)));
    assert!(((p.a.copies) == (1)));
    assert!(((p.b.v) == (7)));
    assert!(((p.b.copies) == (0)));
    assert!(((p.b.moves) == (1)));
    assert!(((lhs.v) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
