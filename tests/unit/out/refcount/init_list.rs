extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0(list: Vec<i32>) {
    let list: Value<Vec<i32>> = Rc::new(RefCell::new(list));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Pair,
}
impl DefaultConstructible for Holder {
    fn default_constructor(this: &Ptr<Self>) {
        {
            HolderImpl::construct_1(this);
        }
    }
}
impl Default for Holder {
    fn default() -> Self {
        {
            Holder {
                p: Pair { a: 0, b: 0 },
            }
        }
    }
}
pub fn sum_1(p: Ptr<Pair>) -> i32 {
    return ({ p.with(|__s| __s.a) } + { p.with(|__s| __s.b) });
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Seven {
    #[offset(0)]
    pub v: i32,
}
impl DefaultConstructible for Seven {
    fn default_constructor(this: &Ptr<Self>) {
        {
            SevenImpl::construct_1(this);
        }
    }
}
impl Default for Seven {
    fn default() -> Self {
        { Seven { v: 7 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut i1: i32 = 3;
    let mut i2: i32 = 0_i32;
    let mut carr1: [i32; 2] = [1, 2];
    let mut carr2: [i32; 3] = [1, 0_i32, 0_i32];
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from([1, 2, 3])));
    let mut vec_: Vec<i32> = Vec::from([1, 2, 3]);
    ({ f_0(Vec::from([1, 2, 3, 4])) });
    let p: Value<Pair> = Rc::new(RefCell::new(Pair { a: 1, b: 2 }));
    let h: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
    HolderImpl::construct_1(&h.as_pointer());
    ({ HolderImpl::operator_assign_1(&h.as_pointer(), p.as_pointer()) });
    assert!(({ (*h.borrow()).p.a } == 1) && ({ (*h.borrow()).p.b } == 2));
    assert!((({ sum_1(p.as_pointer(),) }) == 3));
    let mut sevens: [Seven; 4] = [<Seven>::default(); 4];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                assert!((sevens[(i) as usize].v == 7));
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub trait HolderImpl {
    fn operator_assign_1(&self, o: Ptr<Pair>) -> Ptr<Holder>;
    fn construct_1(&self);
}
impl HolderImpl for Ptr<Holder> {
    fn operator_assign_1(&self, o: Ptr<Pair>) -> Ptr<Holder> {
        field!((*self), p).write({ (*o.upgrade().deref()) });
        return (*self).clone();
    }
    fn construct_1(&self) {
        field!((*self), p).write(Pair { a: 0, b: 0 });
    }
}
pub trait SevenImpl {
    fn construct_1(&self);
}
impl SevenImpl for Ptr<Seven> {
    fn construct_1(&self) {
        field!((*self), v).write(7);
    }
}
pub fn __cpp2rust_init_globals() {}
