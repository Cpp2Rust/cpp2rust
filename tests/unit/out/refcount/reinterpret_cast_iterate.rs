extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::new([
        1125912791875585_u64,
        2251829878849541_u64,
    ])));
    let mut words: Ptr<u16> = arr.decay().reinterpret_cast::<u16>();
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 8) {
            'for_body: {
                assert!(
                    ({
                        ({ ((elem!(words, (*i.borrow())).read()) as i32) } == {
                            ((((*i.borrow()) + 1) as u16) as i32)
                        })
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
