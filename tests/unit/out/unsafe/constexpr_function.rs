extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn runtime_only_0(mut x: i32) -> i32 {
    return ((x) * (2));
}
pub unsafe fn first_1(mut p: *const i32) -> i32 {
    return (*p);
}
pub unsafe fn scaled_2(mut x: i32) -> i32 {
    if ((x) < (0)) {
        return (unsafe { runtime_only_0(-x) });
    }
    return x;
}
pub unsafe fn half_3(mut x: f64) -> f64 {
    return ((x) / (2_f64));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(conversion_function_1, bool, const_lvalue_ref, explicit)]
pub struct Flag {
    pub v: i32,
}
impl Flag {
    pub unsafe fn conversion_function_1(this: LvalueRefUnsafe<Const<Flag>>, __return: *mut bool) {
        let this = this.as_ptr() as *mut Flag;
        __return.write((((*this).v) != (0)));
        return;
    }
}
pub unsafe fn use_4(mut f: Flag) -> i32 {
    assert!({
        let mut __v: bool = ZeroInitializationUnsafe::zero_init();
        Flag::conversion_function_1(<LvalueRefUnsafe<Const<Flag>>>::bind(&mut f), &raw mut __v);
        __v
    });
    return f.v;
}
pub unsafe fn checked_5(mut x: i32) -> i32 {
    assert!(((x) > (0)));
    return ((x) + (1));
}
pub unsafe fn in_constant_context_6() -> bool {
    {}
    return ((unsafe { runtime_only_0(1) }) == (0));
}
const _: () = assert!(true, "in_constant_context()");
pub unsafe fn imm_7(mut b: bool) -> bool {
    return b;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct P {
    pub v: i32,
}
impl P {
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*this).v;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut runtime_context: bool = (unsafe { in_constant_context_6() });
    assert!(!(runtime_context));
    let mut arr: [i32; 2] = [7, 8];
    assert!(((unsafe { first_1((arr.as_mut_ptr()).cast_const(),) }) == (7)));
    assert!(((unsafe { first_1((arr.as_mut_ptr().offset((1) as isize)).cast_const(),) }) == (8)));
    assert!(((unsafe { scaled_2(3,) }) == (3)));
    assert!(((unsafe { scaled_2(-3_i32,) }) == (6)));
    assert!(((unsafe { half_3(5_f64,) }) == (2.5_f64)));
    assert!(((unsafe { checked_5(1,) }) == (2)));
    let c: i32 = (unsafe { checked_5(4) });
    assert!(((c) == (5)));
    assert!(((unsafe { use_4(Flag { v: 2 },) }) == (2)));
    let u: i32 = (unsafe { use_4(Flag { v: 3 }) });
    assert!(((u) == (3)));
    let mut ptr: *mut i32 = arr.as_mut_ptr();
    assert!(!(ptr).is_null());
    let mut p: P = P { v: 9 };
    assert!(((unsafe { P::get(&raw const p,) }) == (9)));
    let k: i32 = (unsafe { scaled_2(4) });
    assert!(((k) == (4)));
    let ce: bool = true;
    assert!(ce);
    let n: i32 = if true { 13 } else { 17 };
    assert!(((n) == (13)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut s_8)));
    let mut rt: bool = false;
    assert!(!(rt));
    let mut b: bool = (unsafe { imm_7(true) });
    assert!(b);
    return 0;
}
static mut s_8: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn __cpp2rust_init_globals() {}
