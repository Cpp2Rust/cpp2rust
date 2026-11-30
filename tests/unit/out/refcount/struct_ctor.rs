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
pub struct StructWithCtor {
    #[offset(0)]
    x1_: i32,
    #[offset(4)]
    x2_: i32,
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
    CppFrom,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct Value_ {
    #[offset(0)]
    pub v: i32,
}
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
)]
#[byte_size(8)]
pub struct Ptr_ {
    #[offset(0)]
    #[byte_size(4)]
    pub v1: Value_,
    #[offset(4)]
    #[byte_size(4)]
    pub v2: Value_,
}
impl Default for Ptr_ {
    fn default() -> Self {
        {
            {
                let __v: Value<Ptr_> = Rc::new(RefCell::new(<Ptr_>::zero_init()));
                Ptr_Impl::construct(&__v.as_pointer());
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
    let struct_with_ctor: Value<StructWithCtor> = Rc::new(RefCell::new({
        let __v: Value<StructWithCtor> = Rc::new(RefCell::new(<StructWithCtor>::zero_init()));
        StructWithCtorImpl::construct(&__v.as_pointer(), { 1 }, { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let x: Value<i32> = Rc::new(RefCell::new(3));
    assert!(
        (((({ foo_0(x.as_pointer(),) }).read()) == 3)
            && ((({ StructWithCtorImpl::x1(&struct_with_ctor.as_pointer(),) }).read()) == 2))
            && ((({ StructWithCtorImpl::x2(&struct_with_ctor.as_pointer(),) }).read()) == 1)
    );
    let mut p: Ptr_ = {
        let __v: Value<Ptr_> = Rc::new(RefCell::new(<Ptr_>::zero_init()));
        Ptr_Impl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((p.v1.v == 11));
    assert!((p.v2.v == 22));
    return 0;
}
pub trait Ptr_Impl {
    fn construct(&self);
}
impl Ptr_Impl for Ptr<Ptr_> {
    fn construct(&self) {
        field!((*self), v1).write({
            let __v: Value<Value_> = Rc::new(RefCell::new(<Value_>::zero_init()));
            Value_Impl::construct(&__v.as_pointer(), { 11 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        field!((*self), v2).write({
            let __v: Value<Value_> = Rc::new(RefCell::new(<Value_>::zero_init()));
            Value_Impl::construct(&__v.as_pointer(), { 22 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    }
}
pub trait StructWithCtorImpl {
    fn construct(&self, x1: i32, x2: i32);
    fn x1(&self) -> Ptr<i32>;
    fn x2(&self) -> Ptr<i32>;
}
impl StructWithCtorImpl for Ptr<StructWithCtor> {
    fn construct(&self, mut x1: i32, mut x2: i32) {
        field!((*self), x1_).write(x1);
        field!((*self), x2_).write(x2);
        field!((*self), x1_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!((*self), x2_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    fn x1(&self) -> Ptr<i32> {
        return field_ptr!((*self), x1_);
    }
    fn x2(&self) -> Ptr<i32> {
        return field_ptr!((*self), x2_);
    }
}
pub trait Value_Impl {
    fn construct(&self, u: i32);
}
impl Value_Impl for Ptr<Value_> {
    fn construct(&self, mut u: i32) {
        field!((*self), v).write(u);
    }
}
pub fn __cpp2rust_init_globals() {}
