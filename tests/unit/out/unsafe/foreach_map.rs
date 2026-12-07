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
    let mut m: UnsafeMap<i32, (i32, f64)> = UnsafeMap::new();
    {
        let mut i: i32 = 0;
        let mut k: i32 = 100;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*m.subscript(&i, || 0_f64)) = ((k as f64) / (2_f64));
            }
            {
                PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
                PrefixDecrement::prefix_decrement((&mut k).bind_lvalue())
            };
        }
    }
    let mut sum: f64 = 0_f64;
    'loop_: for i in IterRange::new(m.begin(), m.end()) {
        let i: *const (i32, f64) =
            &(*Indirection::indirection((&mut i).bind_lvalue_const()).as_ptr());
        sum += (*i).1;
    }
    'loop_: for i in IterRange::new(m.begin(), m.end()) {
        let mut i: (i32, f64) = match (
            (Indirection::indirection((&mut i).bind_lvalue_const()).as_ptr() as *const (i32, f64)),
        ) {
            (__tmp_0,) => (
                copy_constructed(&raw const (*__tmp_0).0),
                copy_constructed(&raw const (*__tmp_0).1),
            ),
        };
        sum += ((i.0) as f64);
    }
    assert!(((sum) == (7475_f64)));
    'loop_: for i in IterRange::new(m.begin(), m.end()) {
        let mut i: (i32, f64) = match (
            (Indirection::indirection((&mut i).bind_lvalue_const()).as_ptr() as *const (i32, f64)),
        ) {
            (__tmp_1,) => (
                copy_constructed(&raw const (*__tmp_1).0),
                copy_constructed(&raw const (*__tmp_1).1),
            ),
        };
        i.1 = (-1_i32 as f64);
        assert!(((i.1) == (-1_i32 as f64)));
    }
    'loop_: for i in IterRange::new(m.begin(), m.end()) {
        let i: *const (i32, f64) =
            &(*Indirection::indirection((&mut i).bind_lvalue_const()).as_ptr());
        assert!((((*i).1) != (-1_i32 as f64)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
