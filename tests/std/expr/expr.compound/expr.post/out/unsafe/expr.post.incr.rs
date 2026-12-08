#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut global_counter_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Point {
    pub x: i32,
    pub y: f64,
}
pub unsafe fn take_1(mut value: i32, mut seen: *mut i32) -> i32 {
    (*seen) = value;
    return value;
}
pub unsafe fn test_2() {
    let mut x: i32 = 0;
    let mut old: i32 = TrivialPostfixIncrement::postfix_increment(&mut x);
    assert!(((old) == (0)) && ((x) == (1)));
    TrivialPostfixIncrement::postfix_increment(&mut x);
    assert!(((x) == (2)));
    let r: *mut i32 = &mut x;
    let mut via_ref: i32 = TrivialPostfixIncrement::postfix_increment(&mut (*r));
    assert!(((via_ref) == (2)) && ((x) == (3)));
    let mut px: *mut i32 = (&mut x as *mut i32);
    let mut via_ptr: i32 = TrivialPostfixIncrement::postfix_increment(&mut (*px));
    assert!(((via_ptr) == (3)) && ((x) == (4)));
    let mut u: u32 = !0_u32;
    let mut before: u32 = TrivialPostfixIncrement::postfix_increment(&mut u);
    assert!(((before) == (!0_u32)) && ((u) == (0_u32)));
    let mut c: libc::c_char = ('a' as libc::c_char);
    let mut c_old: libc::c_char = TrivialPostfixIncrement::postfix_increment(&mut c);
    assert!(
        ((c_old as i32) == (('a' as libc::c_char) as i32))
            && ((c as i32) == (('b' as libc::c_char) as i32))
    );
    let mut d: f64 = 1.5_f64;
    let mut d_old: f64 = TrivialPostfixIncrement::postfix_increment(&mut d);
    assert!(((d_old) == (1.5_f64)) && ((d) == (2.5_f64)));
    let mut g_old: i32 = TrivialPostfixIncrement::postfix_increment(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_0)),
    );
    assert!(
        ((g_old) == (10))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_0)) == (11))
    );
    let mut pt: Point = Point { x: 1, y: 0.5_f64 };
    let mut pp: *mut Point = (&mut pt as *mut Point);
    let mut field_old: i32 = TrivialPostfixIncrement::postfix_increment(&mut (*pp).x);
    assert!(((field_old) == (1)) && ((pt.x) == (2)));
    TrivialPostfixIncrement::postfix_increment(&mut pt.y);
    assert!(((pt.y) == (1.5_f64)));
    let mut a: [i32; 3] = [1, 2, 3];
    let mut i: i32 = 0;
    let mut elem_old: i32 = TrivialPostfixIncrement::postfix_increment(
        &mut a[(TrivialPostfixIncrement::postfix_increment(&mut i)) as usize],
    );
    assert!((((elem_old) == (1)) && ((a[(0) as usize]) == (2))) && ((i) == (1)));
    let mut p: *mut i32 = a.as_mut_ptr();
    let mut first: i32 = (*TrivialPostfixIncrement::postfix_increment(&mut p));
    assert!(((first) == (2)) && ((p) == (a.as_mut_ptr().offset((1) as isize))));
    (*TrivialPostfixIncrement::postfix_increment(&mut p)) = 7;
    assert!(((a[(1) as usize]) == (7)) && ((p) == (a.as_mut_ptr().offset((2) as isize))));
    let mut q: *mut i32 = a.as_mut_ptr();
    let mut qq: *mut *mut i32 = (&mut q as *mut *mut i32);
    let mut q_old: *mut i32 = TrivialPostfixIncrement::postfix_increment(&mut (*qq));
    assert!(((q_old) == (a.as_mut_ptr())) && ((q) == (a.as_mut_ptr().offset((1) as isize))));
    let mut seen: i32 = 0;
    let mut passed: i32 = take_1(
        TrivialPostfixIncrement::postfix_increment(&mut x),
        (&mut seen as *mut i32),
    );
    assert!((((passed) == (4)) && ((seen) == (4))) && ((x) == (5)));
    let mut sum: i32 = 0;
    {
        let mut k: usize = 0_usize;
        'loop_: while ((k) < (3_usize)) {
            'for_body: {
                sum += (k as i32);
            }
            TrivialPostfixIncrement::postfix_increment(&mut k);
        }
    }
    assert!(((sum) == (3)));
}
pub unsafe fn test_3() {
    let mut n: i32 = 3;
    let mut iterations: i32 = 0;
    'loop_: while (TrivialPostfixDecrement::postfix_decrement(&mut n) != 0) {
        TrivialPrefixIncrement::prefix_increment(&mut iterations);
    }
    assert!(((iterations) == (3)) && ((n) == (-1_i32)));
    let mut u: u32 = 0_u32;
    let mut u_old: u32 = TrivialPostfixDecrement::postfix_decrement(&mut u);
    assert!(((u_old) == (0_u32)) && ((u) == (!0_u32)));
    let mut d: f64 = 0.5_f64;
    let mut d_old: f64 = TrivialPostfixDecrement::postfix_decrement(&mut d);
    assert!(((d_old) == (0.5_f64)) && ((d) == (-0.5_f64)));
    let mut g_old: i32 = TrivialPostfixDecrement::postfix_decrement(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_0)),
    );
    assert!(
        ((g_old) == (11))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_0)) == (10))
    );
    let mut pt: Point = Point { x: 5, y: 2_f64 };
    let mut pp: *mut Point = (&mut pt as *mut Point);
    let mut field_old: i32 = TrivialPostfixDecrement::postfix_decrement(&mut (*pp).x);
    assert!(((field_old) == (5)) && ((pt.x) == (4)));
    let mut a: [i32; 3] = [1, 2, 3];
    let mut p: *mut i32 = a.as_mut_ptr().offset((2) as isize);
    let mut last: i32 = (*TrivialPostfixDecrement::postfix_decrement(&mut p));
    assert!(((last) == (3)) && ((p) == (a.as_mut_ptr().offset((1) as isize))));
    let mut q: *mut i32 = TrivialPostfixDecrement::postfix_decrement(&mut p);
    assert!(((q) == (a.as_mut_ptr().offset((1) as isize))) && ((p) == (a.as_mut_ptr())));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_counter_0);
}
