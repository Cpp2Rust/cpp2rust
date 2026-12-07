#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct p1_result_is_updated_operand_Counter {
    pub n: i32,
}
pub unsafe fn test_0() {
    let mut x: i32 = 0;
    let r: *mut i32 =
        &mut (*(PrefixIncrement::prefix_increment((&mut x).bind_lvalue()).as_ptr() as *mut i32));
    (*r) = 5;
    assert!(((x) == (5)));
    assert!(((r) == (&mut x as *mut i32)));
    (*(PrefixIncrement::prefix_increment((&mut x).bind_lvalue()).as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    let mut y: i32 =
        (*(PrefixIncrement::prefix_increment((&mut x).bind_lvalue()).as_ptr() as *mut i32));
    assert!(((y) == (8)) && ((x) == (8)));
    let s: *mut i32 = r;
    (*(PrefixIncrement::prefix_increment((s).bind_lvalue()).as_ptr() as *mut i32)) = 1;
    assert!(((x) == (1)));
    let mut t: i32 = (*(PrefixIncrement::prefix_increment((s).bind_lvalue()).as_ptr() as *mut i32));
    assert!(((t) == (2)) && ((x) == (2)));
    let mut a: [i32; 3] = [1, 2, 3];
    let mut p: *mut i32 = a.as_mut_ptr();
    let q: *mut *mut i32 = &mut (*(PrefixIncrement::prefix_increment((&mut p).bind_lvalue())
        .as_ptr() as *mut *mut i32));
    assert!(((q) == (&mut p as *mut *mut i32)));
    assert!(((*(*q)) == (2)));
    assert!(
        ((*(*(PrefixIncrement::prefix_increment((&mut p).bind_lvalue()).as_ptr()
            as *mut *mut i32)))
            == (3))
    );
    let mut c: p1_result_is_updated_operand_Counter = p1_result_is_updated_operand_Counter { n: 0 };
    let mut pc: *mut p1_result_is_updated_operand_Counter =
        (&mut c as *mut p1_result_is_updated_operand_Counter);
    let mut v: i32 =
        (*(PrefixIncrement::prefix_increment((&mut c.n).bind_lvalue()).as_ptr() as *mut i32));
    assert!(((v) == (1)) && (((*pc).n) == (1)));
    (*(PrefixIncrement::prefix_increment((&mut c.n).bind_lvalue()).as_ptr() as *mut i32)) = 4;
    assert!((((*pc).n) == (4)));
    let mut sum: i32 = 0;
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < (3)) {
            'for_body: {
                sum += (*(PrefixIncrement::prefix_increment((&mut y).bind_lvalue()).as_ptr()
                    as *mut i32));
            }
            PrefixIncrement::prefix_increment((&mut k).bind_lvalue());
        }
    }
    assert!(((sum) == (30)) && ((y) == (11)));
}
pub unsafe fn test_1() {
    let mut counter: u32 = 0_u32;
    let pre: *mut u32 = &mut (*(PrefixDecrement::prefix_decrement((&mut counter).bind_lvalue())
        .as_ptr() as *mut u32));
    assert!(((pre) == (&mut counter as *mut u32)) && ((counter) == (!0_u32)));
    let mut x: i32 = 5;
    let r: *mut i32 = &mut x;
    PrefixDecrement::prefix_decrement((r).bind_lvalue());
    assert!(((x) == (4)));
    (*(PrefixDecrement::prefix_decrement((r).bind_lvalue()).as_ptr() as *mut i32)) = 9;
    assert!(((x) == (9)));
    let mut a: [i32; 3] = [1, 2, 3];
    let mut p: *mut i32 = a.as_mut_ptr().offset((2) as isize);
    let mut n: *mut i32 =
        (*(PrefixDecrement::prefix_decrement((&mut p).bind_lvalue()).as_ptr() as *mut *mut i32));
    assert!(((*n) == (2)) && ((n) == (p)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
