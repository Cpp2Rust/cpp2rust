extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct pair {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn sum_mixed_0(count: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let count: Value<i32> = Rc::new(RefCell::new(count));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < (*count.borrow())) {
            'for_body: {
                let mut tag: i32 = (*ap.borrow_mut()).arg::<i32>();
                if (tag == 0) {
                    total += (*ap.borrow_mut()).arg::<i32>();
                } else if (tag == 1) {
                    total += ((*ap.borrow_mut()).arg::<f64>() as i32);
                } else if (tag == 3) {
                    let mut p: pair = (*ap.borrow_mut()).arg::<pair>();
                    total += (p.a * p.b);
                } else {
                    let mut val: i64 = (*ap.borrow_mut()).arg::<i64>();
                    total += (val as i32);
                }
            }
            i.postfix_inc();
        }
    };
    return total;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        (({
            sum_mixed_0(
                3,
                Box::new([
                    (0).into(),
                    (10).into(),
                    (1).into(),
                    (20.5_f64).into(),
                    (2).into(),
                    (30_i64).into(),
                ]),
            )
        }) == 60)
    );
    assert!((({ sum_mixed_0(1, Box::new([(0).into(), (42).into(),])) }) == 42));
    assert!(
        (({
            sum_mixed_0(
                2,
                Box::new([(1).into(), (3.7_f64).into(), (2).into(), (100_i64).into()]),
            )
        }) == 103)
    );
    let mut p: pair = pair { a: 7, b: 8 };
    assert!(
        (({
            sum_mixed_0(
                2,
                Box::new([(3).into(), (p).into(), (0).into(), (5).into()]),
            )
        }) == 61)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
