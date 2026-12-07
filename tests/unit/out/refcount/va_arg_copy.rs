extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn sum_with_copy_0(count: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let count: Value<i32> = Rc::new(RefCell::new(count));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    let aq: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    (*aq.borrow_mut()) = (*ap.borrow_mut()).clone();
    let mut sum1: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*count.borrow())) {
            'for_body: {
                sum1 += (*ap.borrow_mut()).arg::<i32>();
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    };
    let mut sum2: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*count.borrow())) {
            'for_body: {
                sum2 += (*aq.borrow_mut()).arg::<i32>();
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    };
    assert!((sum1 == sum2));
    return (sum1 + sum2);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ sum_with_copy_0(3, Box::new([(10).into(), (20).into(), (30).into(),])) }) == 120));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
