extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn first_nonnull_0(count: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let count: Value<i32> = Rc::new(RefCell::new(count));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut result: i32 = -1_i32;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*count.borrow())) {
            'for_body: {
                let mut p: Ptr<i32> = (*ap.borrow_mut()).arg::<Ptr<i32>>();
                if (!((p).is_null())) {
                    result = (p.read());
                    break 'loop_;
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    };
    return result;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(42));
    assert!(
        (({
            first_nonnull_0(
                2,
                Box::new([(AnyPtr::default()).into(), (x.as_pointer()).into()]),
            )
        }) == 42)
    );
    assert!(
        (({
            first_nonnull_0(
                3,
                Box::new([
                    (AnyPtr::default()).into(),
                    (AnyPtr::default()).into(),
                    (x.as_pointer()).into(),
                ]),
            )
        }) == 42)
    );
    assert!((({ first_nonnull_0(1, Box::new([(AnyPtr::default()).into(),])) }) == -1_i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
