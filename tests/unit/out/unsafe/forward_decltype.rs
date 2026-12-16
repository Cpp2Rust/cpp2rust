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
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Constructors)]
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
pub unsafe fn chosen_overload_0(_a0: LvalueRef<Const<Tracked>>) -> Overload {
    let _a0 = (_a0.as_ptr() as *const Tracked);
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: RvalueRef<Tracked>) -> Overload {
    let _a0 = (_a0.as_ptr() as *mut Tracked);
    return Overload_kRvalueOverload;
}
pub unsafe fn forward_by_decltype_2(x: LvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return chosen_overload_0(LvalueRef::bind(x));
}
pub unsafe fn forward_by_decltype_3(x: RvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return chosen_overload_1(RvalueRef::bind(x));
}
pub unsafe fn forward_abbreviated_4(x: LvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return chosen_overload_0(LvalueRef::bind(x));
}
pub unsafe fn forward_abbreviated_5(x: RvalueRef<Tracked>) -> Overload {
    let x = (x.as_ptr() as *mut Tracked);
    return chosen_overload_1(RvalueRef::bind(x));
}
pub unsafe fn forward_abbreviated_pack_6(
    args_0: LvalueRef<Tracked>,
    args_1: RvalueRef<Tracked>,
) -> i32 {
    let args_0 = (args_0.as_ptr() as *mut Tracked);
    let args_1 = (args_1.as_ptr() as *mut Tracked);
    return ((chosen_overload_0(LvalueRef::bind(args_0)) as i32)
        + (chosen_overload_1(RvalueRef::bind(args_1)) as i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Tracked::constructor_1(3));
    assert!(
        ((forward_by_decltype_2(LvalueRef::bind(&mut a),) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(((a.v) == (3)));
    {
        temporary!(__tmp_0: Tracked = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_0, Tracked::constructor_1(&raw mut __tmp_0, 4));
                forward_by_decltype_3(RvalueRef::bind(&mut __tmp_0))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(b, Tracked::constructor_1(5));
    assert!(
        ((forward_abbreviated_4(LvalueRef::bind(&mut b),) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(((b.v) == (5)));
    {
        temporary!(__tmp_1: Tracked = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_1, Tracked::constructor_1(&raw mut __tmp_1, 6));
                forward_abbreviated_5(RvalueRef::bind(&mut __tmp_1))
            }) as i32)
                == (Overload_kRvalueOverload as i32))
        )
    };
    object!(c, Tracked::constructor_1(7));
    {
        temporary!(__tmp_2: Tracked = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_2, Tracked::constructor_1(&raw mut __tmp_2, 8));
                forward_abbreviated_pack_6(LvalueRef::bind(&mut c), RvalueRef::bind(&mut __tmp_2))
            }) == ((Overload_kLvalueOverload as i32) + (Overload_kRvalueOverload as i32)))
        )
    };
    assert!(((c.v) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
