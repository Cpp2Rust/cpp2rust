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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct StructWithCtor {
    #[offset(0)]
    x1_: i32,
    #[offset(4)]
    x2_: i32,
}
impl StructWithCtor {
    pub fn x1(this: Ptr<Self>) -> Ptr<i32> {
        return field_ptr!(this, x1_);
    }
    pub fn x2(this: Ptr<Self>) -> Ptr<i32> {
        return field_ptr!(this, x2_);
    }
}
impl ConstructibleFrom<(i32, i32)> for StructWithCtor {
    fn constructor(this: Ptr<Self>, (mut x1, mut x2): (i32, i32)) {
        field!(this, x1_).write(x1);
        field!(this, x2_).write(x2);
        field!(this, x1_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, x2_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
}
pub fn foo_0(x: Ptr<i32>) -> Ptr<i32> {
    return (x).clone();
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
#[byte_size(4)]
pub struct Value_ {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for Value_ {
    fn constructor(this: Ptr<Self>, (mut u,): (i32,)) {
        field!(this, v).write(u);
    }
}
impl ConvertibleTo<Value_> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Value_ {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Value_ as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Value_> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Value_ {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Value_ as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Value_> for RvalueRef<i32> {}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Ptr_ {
    #[offset(0)]
    #[byte_size(4)]
    pub v1: Value_,
    #[offset(4)]
    #[byte_size(4)]
    pub v2: Value_,
}
impl ConstructibleFrom<()> for Ptr_ {
    fn constructor(this: Ptr<Self>, _: ()) {
        <Value_ as ConstructibleFrom<(i32,)>>::constructor(field_ptr!(this, v1), (11,));
        <Value_ as ConstructibleFrom<(i32,)>>::constructor(field_ptr!(this, v2), (22,));
    }
}
impl Default for Ptr_ {
    fn default() -> Self {
        {
            {
                let __v: Value<Ptr_> = Rc::new(RefCell::new(<Ptr_>::zero_init()));
                <Ptr_ as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(struct_with_ctor, StructWithCtor, (i32, i32,), (1, 2,));
    let x: Value<i32> = Rc::new(RefCell::new(3));
    assert!(
        (((({ foo_0(x.as_pointer(),) }).read()) == 3)
            && ((({ StructWithCtor::x1(struct_with_ctor.as_pointer(),) }).read()) == 2))
            && ((({ StructWithCtor::x2(struct_with_ctor.as_pointer(),) }).read()) == 1)
    );
    object!(p, Ptr_);
    assert!(({ (*p.borrow()).v1.v } == 11));
    assert!(({ (*p.borrow()).v2.v } == 22));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
