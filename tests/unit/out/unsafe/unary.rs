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
        PrefixIncrement::prefix_increment(
            (&mut a[({
                let mut __v: i32 = ZeroInitialization::zero_init();
                PostfixIncrement::postfix_increment(&raw mut __v, (&mut x).bind_lvalue());
                __v
            }) as usize])
                .bind_lvalue(),
        );
    }
    let mut out: i32 = 0;
    'loop_: while (x != 0) {
        out += a[(*(PrefixDecrement::prefix_decrement((&mut x).bind_lvalue()).as_ptr() as *mut i32))
            as usize];
    }
    PrefixIncrement::prefix_increment((&mut out).bind_lvalue());
    let mut x2: i32 =
        (*(PrefixDecrement::prefix_decrement((&mut out).bind_lvalue()).as_ptr() as *mut i32));
    PrefixIncrement::prefix_increment((&mut out).bind_lvalue());
    let mut x3: i32 = {
        let mut __v: i32 = ZeroInitialization::zero_init();
        PostfixDecrement::postfix_decrement(&raw mut __v, (&mut out).bind_lvalue());
        __v
    };
    assert!(
        (((({
            let mut __v: i32 = ZeroInitialization::zero_init();
            PostfixIncrement::postfix_increment(&raw mut __v, (&mut out).bind_lvalue());
            __v
        }) + (x2))
            + (x3))
            == (19))
    );
    let mut n: i32 = x2;
    let mut d: f64 = 1.5_f64;
    assert!(((n) == (x2)));
    assert!(((d) == (1.5_f64)));
    assert!((((n) + (n)) == ((2) * (x2))));
    assert!(((a[(0) as usize]) == (a[(0) as usize])));
    let mut wide: i128 = 5_i128;
    let mut w1: i128 = {
        let mut __v: i128 = ZeroInitialization::zero_init();
        PostfixIncrement::postfix_increment(&raw mut __v, (&mut wide).bind_lvalue());
        __v
    };
    let mut w2: i128 =
        (*(PrefixIncrement::prefix_increment((&mut wide).bind_lvalue()).as_ptr() as *mut i128));
    let mut w3: i128 = {
        let mut __v: i128 = ZeroInitialization::zero_init();
        PostfixDecrement::postfix_decrement(&raw mut __v, (&mut wide).bind_lvalue());
        __v
    };
    let mut w4: i128 =
        (*(PrefixDecrement::prefix_decrement((&mut wide).bind_lvalue()).as_ptr() as *mut i128));
    assert!(
        ((((w1) == (5_i128)) && ((w2) == (7_i128))) && ((w3) == (7_i128))) && ((w4) == (5_i128))
    );
    let mut uwide: u128 = 0_u128;
    PrefixDecrement::prefix_decrement((&mut uwide).bind_lvalue());
    PrefixIncrement::prefix_increment((&mut uwide).bind_lvalue());
    assert!(((uwide) == (0_u128)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
