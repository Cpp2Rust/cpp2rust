extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn mixed_args_0(count: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let count: Value<i32> = Rc::new(RefCell::new(count));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut total: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*count.borrow())) {
            'for_body: {
                let mut tag: i32 = (*ap.borrow_mut()).arg::<i32>();
                if (tag == 0) {
                    total += (*ap.borrow_mut()).arg::<i32>();
                } else {
                    let mut ptr: Ptr<i32> = (*ap.borrow_mut()).arg::<Ptr<i32>>();
                    total += (ptr.read());
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    };
    return total;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(100));
    assert!(
        (({
            mixed_args_0(
                3,
                Box::new([
                    (0).into(),
                    (10).into(),
                    (1).into(),
                    (x.as_pointer()).into(),
                    (0).into(),
                    (20).into(),
                ]),
            )
        }) == 130)
    );
    let y: Value<i32> = Rc::new(RefCell::new(50));
    assert!((({ mixed_args_0(1, Box::new([(1).into(), (y.as_pointer()).into(),])) }) == 50));
    assert!(
        (({
            mixed_args_0(
                2,
                Box::new([(0).into(), (5).into(), (0).into(), (3).into()]),
            )
        }) == 8)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
