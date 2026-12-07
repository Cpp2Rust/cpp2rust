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
    let x: Value<i32> = Rc::new(RefCell::new(0));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 1, 2])));
    'loop_: while ((*x.borrow()) < 3) {
        PrefixIncrement::prefix_increment(
            (a.decay().offset({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (x.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }))
            .bind_lvalue(),
        );
    }
    let out: Value<i32> = Rc::new(RefCell::new(0));
    'loop_: while ((*x.borrow()) != 0) {
        (*out.borrow_mut()) += {
            (*a.borrow())[(PrefixDecrement::prefix_decrement((x.as_pointer()).bind_lvalue())
                .as_pointer()
                .read()) as usize]
        };
    }
    PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue());
    let mut x2: i32 = (PrefixDecrement::prefix_decrement((out.as_pointer()).bind_lvalue())
        .as_pointer()
        .read());
    PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue());
    let mut x3: i32 = {
        let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixDecrement::postfix_decrement(
            Ptr::clone(&__v.as_pointer()),
            (out.as_pointer()).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(
        ((({
            let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            PostfixIncrement::postfix_increment(
                Ptr::clone(&__v.as_pointer()),
                (out.as_pointer()).bind_lvalue(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        } + x2)
            + x3)
            == 19)
    );
    let mut n: i32 = x2;
    let mut d: f64 = 1.5_f64;
    assert!((n == x2));
    assert!((d == 1.5_f64));
    assert!(((n + n) == (2 * x2)));
    assert!(({ ((*a.borrow())[(0) as usize] == (*a.borrow())[(0) as usize]) }));
    let wide: Value<i128> = Rc::new(RefCell::new(5_i128));
    let mut w1: i128 = {
        let __v: Value<i128> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixIncrement::postfix_increment(
            Ptr::clone(&__v.as_pointer()),
            (wide.as_pointer()).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut w2: i128 = (PrefixIncrement::prefix_increment((wide.as_pointer()).bind_lvalue())
        .as_pointer()
        .read());
    let mut w3: i128 = {
        let __v: Value<i128> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixDecrement::postfix_decrement(
            Ptr::clone(&__v.as_pointer()),
            (wide.as_pointer()).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut w4: i128 = (PrefixDecrement::prefix_decrement((wide.as_pointer()).bind_lvalue())
        .as_pointer()
        .read());
    assert!((((w1 == 5_i128) && (w2 == 7_i128)) && (w3 == 7_i128)) && (w4 == 5_i128));
    let uwide: Value<u128> = Rc::new(RefCell::new(0_u128));
    PrefixDecrement::prefix_decrement((uwide.as_pointer()).bind_lvalue());
    PrefixIncrement::prefix_increment((uwide.as_pointer()).bind_lvalue());
    assert!(({ ((*uwide.borrow()) == 0_u128) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
