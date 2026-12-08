extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn scan_0(mut n: i32) -> i32 {
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                let mut j: i32 = 0_i32;
                goto_block!({
                    '__entry: {
                        j = 0;
                        'loop_: while (j < 10) {
                            if (j == 5) {
                                goto!('next);
                            }
                            total += 1;
                            TrivialPostfixIncrement::postfix_increment(&mut j);
                        }
                        total += 100;
                    }
                    'next: {
                        total += 1000;
                    }
                });
            }
            TrivialPostfixIncrement::postfix_increment(&mut i);
        }
    }
    return total;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ scan_0(2,) }) == 2010));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
