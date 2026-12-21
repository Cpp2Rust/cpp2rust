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
pub unsafe fn test_0() {
    let mut x: i32 = 1;
    let plain: *mut i32 = &mut x;
    let read_only: *const i32 = &x;
    (*plain) = 2;
    assert!(((*read_only) == (2)));
    assert!(((read_only) == ((&mut x as *mut i32).cast_const())));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p5_3_reference_to_rvalue_Counter {
    pub count: i32,
}
pub unsafe fn make_1(mut count: i32) -> p5_3_reference_to_rvalue_Counter {
    return p5_3_reference_to_rvalue_Counter { count: count };
}
pub unsafe fn test_2() {
    temporary!(__tmp_0: p5_3_reference_to_rvalue_Counter = ZeroInitialization::zero_init());
    let kept: *const p5_3_reference_to_rvalue_Counter = temporary!(__tmp_0 = make_1(3,));
    temporary!(__tmp_1: p5_3_reference_to_rvalue_Counter = ZeroInitialization::zero_init());
    let owned: *mut p5_3_reference_to_rvalue_Counter = temporary!(__tmp_1 = make_1(4,));
    (*owned).count += 1;
    assert!((((*kept).count) == (3)));
    assert!((((*owned).count) == (5)));
    temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
    let number: *const i32 = temporary!(__tmp_2 = 7);
    temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
    let temporary: *mut i32 = temporary!(__tmp_3 = 8);
    (*temporary) += 1;
    assert!(((*number) == (7)));
    assert!(((*temporary) == (9)));
}
pub unsafe fn which_3(_a0: LvalueRef<i32>) -> i32 {
    let _a0 = (_a0.as_ptr() as *mut i32);
    return 1;
}
pub unsafe fn which_4(_a0: LvalueRef<Const<i32>>) -> i32 {
    let _a0 = (_a0.as_ptr() as *const i32);
    return 2;
}
pub unsafe fn which_5(_a0: RvalueRef<i32>) -> i32 {
    let _a0 = (_a0.as_ptr() as *mut i32);
    return 3;
}
pub unsafe fn test_6() {
    let mut x: i32 = 0;
    let y: i32 = 0;
    assert!(((which_3(LvalueRef::bind(&mut x),)) == (1)));
    assert!(((which_4(LvalueRef::bind(&y),)) == (2)));
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_4 = 5);
                which_5(RvalueRef::bind(&mut __tmp_4))
            }) == (3))
        )
    };
    assert!(((which_5(RvalueRef::bind(&mut x),)) == (3)));
}
pub unsafe fn which_7(_a0: LvalueRef<Const<i32>>) -> i32 {
    let _a0 = (_a0.as_ptr() as *const i32);
    return 1;
}
pub unsafe fn which_8(_a0: RvalueRef<i32>) -> i32 {
    let _a0 = (_a0.as_ptr() as *mut i32);
    return 2;
}
pub unsafe fn test_9() {
    let mut x: i32 = 0;
    assert!(((which_7(LvalueRef::bind(&x),)) == (1)));
    assert!(((which_8(RvalueRef::bind(&mut x),)) == (2)));
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_5 = 3);
                which_8(RvalueRef::bind(&mut __tmp_5))
            }) == (2))
        )
    };
}
pub unsafe fn test_10() {
    let mut x: i32 = 1;
    let moved: *mut i32 = &mut x;
    (*moved) = 6;
    assert!(((x) == (6)));
    assert!(((moved) == (&mut x as *mut i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_2();
    test_6();
    test_9();
    test_10();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
