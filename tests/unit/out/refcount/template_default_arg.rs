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
    CppFrom,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[cpp_from(i32, construct_1, value)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub v: i32,
}
impl Default for A {
    fn default() -> Self {
        {
            {
                let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                AImpl::construct_2(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub v: i32,
}
impl Default for B {
    fn default() -> Self {
        {
            {
                let __v: Value<B> = Rc::new(RefCell::new(<B>::zero_init()));
                BImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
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
    CppFrom,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct NoDefault {
    #[offset(0)]
    pub v: i32,
}
pub fn used_0(mut x: A) -> i32 {
    return x.v;
}
pub fn used_1(mut x: B) -> i32 {
    return x.v;
}
pub fn scaled_2(mut x: A, mut n: i32) -> i32 {
    return (x.v * n);
}
pub fn always_given_3(mut x: NoDefault) -> i32 {
    return x.v;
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
pub struct S_NoDefault_ {
    #[offset(0)]
    pub v: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        (({
            used_0({
                let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                AImpl::construct_2(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 1)
    );
    assert!(
        (({
            used_0({
                let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                AImpl::construct_1(&__v.as_pointer(), { 5 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    assert!(
        (({
            used_1({
                let __v: Value<B> = Rc::new(RefCell::new(<B>::zero_init()));
                BImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 2)
    );
    assert!(
        (({
            scaled_2(
                {
                    let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                    AImpl::construct_1(&__v.as_pointer(), { 3 });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                (4usize as i32),
            )
        }) == (3 * (4usize as i32)))
    );
    assert!(
        (({
            scaled_2(
                {
                    let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                    AImpl::construct_1(&__v.as_pointer(), { 3 });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                2,
            )
        }) == 6)
    );
    assert!(
        (({
            always_given_3({
                let __v: Value<NoDefault> = Rc::new(RefCell::new(<NoDefault>::zero_init()));
                NoDefaultImpl::construct(&__v.as_pointer(), { 3 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 3)
    );
    let s: Value<S_NoDefault_> = Rc::new(RefCell::new({
        let __v: Value<S_NoDefault_> = Rc::new(RefCell::new(<S_NoDefault_>::zero_init()));
        S_NoDefault_Impl::construct(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        (({
            S_NoDefault_Impl::get(&s.as_pointer(), {
                let __v: Value<NoDefault> = Rc::new(RefCell::new(<NoDefault>::zero_init()));
                NoDefaultImpl::construct(&__v.as_pointer(), { 4 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    return 0;
}
pub trait AImpl {
    fn construct_2(&self);
    fn construct_1(&self, v: i32);
}
impl AImpl for Ptr<A> {
    fn construct_2(&self) {
        field!((*self), v).write(1);
    }
    fn construct_1(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait BImpl {
    fn construct(&self);
}
impl BImpl for Ptr<B> {
    fn construct(&self) {
        field!((*self), v).write(2);
    }
}
pub trait NoDefaultImpl {
    fn construct(&self, v: i32);
}
impl NoDefaultImpl for Ptr<NoDefault> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait S_NoDefault_Impl {
    fn construct(&self, v: i32);
    fn get(&self, t: NoDefault) -> i32;
}
impl S_NoDefault_Impl for Ptr<S_NoDefault_> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
    fn get(&self, mut t: NoDefault) -> i32 {
        return ((*self).with(|__s| __s.v) + t.v);
    }
}
pub fn __cpp2rust_init_globals() {}
