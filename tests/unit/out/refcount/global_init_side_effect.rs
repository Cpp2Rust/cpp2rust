extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static total_0: Value<i32> = Rc::new(RefCell::new(0));
);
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
#[byte_size(1)]
pub struct S {}
impl ConstructibleFrom<(i32,)> for S {
    fn constructor(this: Ptr<Self>, (mut x,): (i32,)) {
        total_0.with(|rc| *rc.borrow_mut() += x);
    }
}
impl ConvertibleTo<S> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for S {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <S as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for S {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <S as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S> for RvalueRef<i32> {}
thread_local!(
    pub static a_1: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        <S as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static b_2: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        <S as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (10,));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((total_0.with(|rc| *rc.borrow()) == 11));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = total_0.with(|_| ());
    let _ = a_1.with(|_| ());
    let _ = b_2.with(|_| ());
}
