extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type color = u32;
pub const color_RED: color = 0;
pub const color_GREEN: color = 1;
pub const color_BLUE: color = 2;
pub const color_COLOR_LAST: color = 3;
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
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
    assert!((count == 3));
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
pub fn __cpp2rust_init_globals() {}
