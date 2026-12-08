#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 0;
    let mut a: [i32; 3] = [0, 1, 2];
    'loop_: while ((x) < (3)) {
        TrivialPrefixIncrement::prefix_increment(
            &mut a[({
                let mut __v: i32 = ZeroInitialization::zero_init();
                PostfixIncrement::postfix_increment(&raw mut __v, (&mut x).bind_lvalue());
                __v
            }) as usize],
        );
    }
    let mut out: i32 = 0;
    'loop_: while (x != 0) {
        out += a[(TrivialPrefixDecrement::prefix_decrement(&mut x)) as usize];
    }
    TrivialPostfixIncrement::postfix_increment(&mut out);
    let mut x2: i32 = TrivialPrefixDecrement::prefix_decrement(&mut out);
    TrivialPrefixIncrement::prefix_increment(&mut out);
    let mut x3: i32 = TrivialPostfixDecrement::postfix_decrement(&mut out);
    assert!(((((TrivialPostfixIncrement::postfix_increment(&mut out)) + (x2)) + (x3)) == (19)));
    let mut n: i32 = x2;
    let mut d: f64 = 1.5_f64;
    assert!(((n) == (x2)));
    assert!(((d) == (1.5_f64)));
    assert!((((n) + (n)) == ((2) * (x2))));
    assert!(((a[(0) as usize]) == (a[(0) as usize])));
    let mut wide: i128 = 5_i128;
    let mut w1: i128 = TrivialPostfixIncrement::postfix_increment(&mut wide);
    let mut w2: i128 = TrivialPrefixIncrement::prefix_increment(&mut wide);
    let mut w3: i128 = TrivialPostfixDecrement::postfix_decrement(&mut wide);
    let mut w4: i128 = TrivialPrefixDecrement::prefix_decrement(&mut wide);
    assert!(
        ((((w1) == (5_i128)) && ((w2) == (7_i128))) && ((w3) == (7_i128))) && ((w4) == (5_i128))
    );
    let mut uwide: u128 = 0_u128;
    TrivialPrefixDecrement::prefix_decrement(&mut uwide);
    TrivialPostfixIncrement::postfix_increment(&mut uwide);
    assert!(((uwide) == (0_u128)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
