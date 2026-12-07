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
    let count: Value<i32> = Rc::new(RefCell::new(0));
    {
        let c: Value<color> = Rc::new(RefCell::new(color_RED));
        'loop_: while (((*c.borrow()) as u32) < ((color_COLOR_LAST as i32) as u32)) {
            'for_body: {
                PrefixIncrement::prefix_increment((count.as_pointer()).bind_lvalue());
            }
            PrefixIncrement::prefix_increment((c.as_pointer()).bind_lvalue());
        }
    }
    assert!(({ ((*count.borrow()) == 3) }));
    let c: Value<color> = Rc::new(RefCell::new(color_RED));
    assert!(
        (({
            let __v: Value<color> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            PostfixIncrement::postfix_increment(
                Ptr::clone(&__v.as_pointer()),
                (c.as_pointer()).bind_lvalue(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        } as u32)
            == ((color_RED as i32) as u32))
    );
    assert!(
        (((PrefixIncrement::prefix_increment((c.as_pointer()).bind_lvalue())
            .as_pointer()
            .read()) as u32)
            == ((color_BLUE as i32) as u32))
    );
    assert!(
        (({
            let __v: Value<color> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            PostfixDecrement::postfix_decrement(
                Ptr::clone(&__v.as_pointer()),
                (c.as_pointer()).bind_lvalue(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        } as u32)
            == ((color_BLUE as i32) as u32))
    );
    assert!(
        (((PrefixDecrement::prefix_decrement((c.as_pointer()).bind_lvalue())
            .as_pointer()
            .read()) as u32)
            == ((color_RED as i32) as u32))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
