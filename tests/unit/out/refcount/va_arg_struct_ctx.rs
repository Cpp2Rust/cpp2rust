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
pub struct context {
    #[offset(0)]
    pub verbose: i32,
    #[offset(4)]
    pub last_error: i32,
}
pub fn set_error_0(mut ctx: Ptr<context>, fmt: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let fmt: Value<Ptr<i8>> = Rc::new(RefCell::new(fmt));
    if (ctx.with(|__s| __s.verbose) != 0) {
        let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
        (*ap.borrow_mut()) = __args.decay();
        field!(ctx, last_error).write((*ap.borrow_mut()).arg::<i32>());
    }
}
#[derive(
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    ByteRepr,
    Clone,
    ZeroInitialization,
)]
#[byte_size(8)]
pub struct value {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl value {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn l(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
impl Default for value {
    fn default() -> Self {
        value {
            __bytes: Box::from([0u8; 8]),
        }
    }
}
pub fn pick_1(use_long: i32, __args: Box<[VaArg]>) -> i64 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let use_long: Value<i32> = Rc::new(RefCell::new(use_long));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let v: Value<value> = Rc::new(RefCell::new((*ap.borrow_mut()).arg::<value>()));
    if ((*use_long.borrow()) != 0) {
        return (value::l(v.as_pointer()).read());
    }
    return ((value::i(v.as_pointer()).read()) as i64);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let ctx: Value<context> = <Value<context>>::default();
    (*ctx.borrow_mut()).verbose = 1;
    (*ctx.borrow_mut()).last_error = 0;
    ({
        set_error_0(
            (ctx.as_pointer()),
            Ptr::<i8>::from_string_literal(b"error %d"),
            Box::new([(42).into()]),
        )
    });
    assert!(({ (*ctx.borrow()).last_error } == 42));
    (*ctx.borrow_mut()).verbose = 0;
    ({
        set_error_0(
            (ctx.as_pointer()),
            Ptr::<i8>::from_string_literal(b"error %d"),
            Box::new([(99).into()]),
        )
    });
    assert!(({ (*ctx.borrow()).last_error } == 42));
    let v: Value<value> = <Value<value>>::default();
    value::l(v.as_pointer()).write((1_i64 << 40));
    assert!(({ (({ pick_1(1, Box::new([((*v.borrow()).clone()).into(),])) }) == (1_i64 << 40)) }));
    value::i(v.as_pointer()).write(7);
    assert!(({ (({ pick_1(0, Box::new([((*v.borrow()).clone()).into(),])) }) == 7_i64) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
