extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn sum_0(n: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    object!(guard, Guard_1, (Ptr<Ptr<VaArg>>,), (ap.as_pointer(),));
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < (*n.borrow())) {
            'for_body: {
                total += { (*guard.borrow()).ap.clone() }.with_mut(|__v| __v.arg::<i32>());
            }
            i.prefix_inc();
        }
    }
    return total;
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    Copyable,
    Conversions,
)]
#[conversions(copy)]
#[byte_size(16)]
pub struct Guard_1 {
    #[offset(0)]
    #[byte_size(8)]
    pub ap: Ptr<Ptr<VaArg>>,
    #[offset(8)]
    pub active: bool,
}
impl ConstructibleFrom<(Ptr<Ptr<VaArg>>,)> for Guard_1 {
    fn constructor(this: Ptr<Self>, (val,): (Ptr<Ptr<VaArg>>,)) {
        field!(this, ap).write((val).clone());
        field!(this, active).write(true);
    }
}
impl ConvertibleTo<Guard_1> for Ptr<Ptr<VaArg>> {}
impl Destructible for Guard_1 {
    fn destroy(this: Ptr<Self>) {
        if this.with(|__s| __s.active) {}
    }
}
pub fn sum_ptr_2(n: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut cursor: Cursor_3 = Cursor_3 {
        ap: (ap.as_pointer()),
    };
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < (*n.borrow())) {
            'for_body: {
                total += cursor.ap.with_mut(|__v| __v.arg::<i32>());
            }
            i.prefix_inc();
        }
    };
    return total;
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Cursor_3 {
    #[offset(0)]
    #[byte_size(8)]
    pub ap: Ptr<Ptr<VaArg>>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ sum_0(3, Box::new([(1).into(), (2).into(), (3).into(),])) }) == 6));
    assert!((({ sum_ptr_2(2, Box::new([(4).into(), (5).into(),])) }) == 9));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
