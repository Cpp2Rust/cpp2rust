#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type color = u32;
pub const color_RED: color = 0;
pub const color_GREEN: color = 1;
pub const color_BLUE: color = 2;
pub const color_COLOR_LAST: color = 3;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut count: i32 = 0;
    {
        let mut c: color = color_RED;
        'loop_: while ((c as u32) < ((color_COLOR_LAST as i32) as u32)) {
            'for_body: {
                TrivialPostfixIncrement::postfix_increment(&mut count);
            }
            TrivialPostfixIncrement::postfix_increment(&mut c);
        }
    }
    assert!(((count) == (3)));
    let mut c: color = color_RED;
    assert!(
        ((TrivialPostfixIncrement::postfix_increment(&mut c) as u32)
            == ((color_RED as i32) as u32))
    );
    assert!(
        ((TrivialPrefixIncrement::prefix_increment(&mut c) as u32) == ((color_BLUE as i32) as u32))
    );
    assert!(
        ((TrivialPostfixDecrement::postfix_decrement(&mut c) as u32)
            == ((color_BLUE as i32) as u32))
    );
    assert!(
        ((TrivialPrefixDecrement::prefix_decrement(&mut c) as u32) == ((color_RED as i32) as u32))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
