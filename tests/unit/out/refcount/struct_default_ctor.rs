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
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: bool,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(11);
        field!(this, b).write(true);
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Declared {
    #[offset(0)]
    pub v: i32,
}
impl Declared {}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable, Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(16)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub items: Box<[S]>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, items).write(Box::new(std::array::from_fn::<_, 2, _>(|_| {
            let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })));
    }
}
thread_local!(
    pub static kInit_0: Value<i32> = Rc::new(RefCell::new(3));
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct FromStatic {
    #[offset(0)]
    pub v: i32,
}
impl FromStatic {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(kInit_0.with(|rc| *rc.borrow()));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut d: Ptr<Declared> = Ptr::<Declared>::null();
    assert!((d).is_null());
    object!(s, S::constructor_1());
    assert!(({ (*s.borrow()).a } == 11));
    assert!((({ (*s.borrow()).b } as i32) == (true as i32)));
    let mut h: Ptr<Holder> = {
        let __n = (1_usize) as usize;
        let __p = Ptr::alloc_array(
            (0..__n)
                .map(|_| <Holder>::zero_init())
                .collect::<Box<[Holder]>>(),
        );
        for __i in 0..__n {
            Holder::constructor_1(__p.offset(__i));
        }
        __p
    };
    assert!((array_elem!(h.offset((0) as isize), items, 1).with(|__s| __s.a) == 11));
    h.delete();
    let mut fs: Ptr<FromStatic> = {
        let __n = (2_usize) as usize;
        let __p = Ptr::alloc_array(
            (0..__n)
                .map(|_| <FromStatic>::zero_init())
                .collect::<Box<[FromStatic]>>(),
        );
        for __i in 0..__n {
            FromStatic::constructor_1(__p.offset(__i));
        }
        __p
    };
    assert!((elem!(fs, 1).with(|__s| __s.v) == 3));
    fs.delete();
    return 0;
}
impl Constructor<()> for Declared {
    fn constructor(this: Ptr<Self>, _: ()) {
        unreachable!("Declared::default_constructor is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = kInit_0.with(|_| ());
}
