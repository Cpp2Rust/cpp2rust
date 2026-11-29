extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom)]
#[cpp_from(i32, new_1, value)]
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
                AImpl::new_2(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg)]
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
                BImpl::new(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Default)]
#[cpp_from(i32, new, value)]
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
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Default)]
#[cpp_from(i32, new, value)]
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
                AImpl::new_2(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 1)
    );
    assert!(
        (({
            used_0({
                let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                AImpl::new_1(&__v.as_pointer(), { 5 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    assert!(
        (({
            used_1({
                let __v: Value<B> = Rc::new(RefCell::new(<B>::zero_init()));
                BImpl::new(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 2)
    );
    assert!(
        (({
            scaled_2(
                {
                    let __v: Value<A> = Rc::new(RefCell::new(<A>::zero_init()));
                    AImpl::new_1(&__v.as_pointer(), { 3 });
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
                    AImpl::new_1(&__v.as_pointer(), { 3 });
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
                NoDefaultImpl::new(&__v.as_pointer(), { 3 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 3)
    );
    let s: Value<S_NoDefault_> = Rc::new(RefCell::new({
        let __v: Value<S_NoDefault_> = Rc::new(RefCell::new(<S_NoDefault_>::zero_init()));
        S_NoDefault_Impl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        (({
            S_NoDefault_Impl::get(&s.as_pointer(), {
                let __v: Value<NoDefault> = Rc::new(RefCell::new(<NoDefault>::zero_init()));
                NoDefaultImpl::new(&__v.as_pointer(), { 4 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 5)
    );
    return 0;
}
pub trait AImpl {
    fn new_2(&self);
    fn new_1(&self, v: i32);
}
impl AImpl for Ptr<A> {
    fn new_2(&self) {
        {
            let __f = 1;
            self.with_mut(|__s| __s.v = __f);
        }
    }
    fn new_1(&self, mut v: i32) {
        {
            let __f = v;
            self.with_mut(|__s| __s.v = __f);
        }
    }
}
pub trait BImpl {
    fn new(&self);
}
impl BImpl for Ptr<B> {
    fn new(&self) {
        {
            let __f = 2;
            self.with_mut(|__s| __s.v = __f);
        }
    }
}
pub trait NoDefaultImpl {
    fn new(&self, v: i32);
}
impl NoDefaultImpl for Ptr<NoDefault> {
    fn new(&self, mut v: i32) {
        {
            let __f = v;
            self.with_mut(|__s| __s.v = __f);
        }
    }
}
pub trait S_NoDefault_Impl {
    fn new(&self, v: i32);
    fn get(&self, t: NoDefault) -> i32;
}
impl S_NoDefault_Impl for Ptr<S_NoDefault_> {
    fn new(&self, mut v: i32) {
        {
            let __f = v;
            self.with_mut(|__s| __s.v = __f);
        }
    }
    fn get(&self, mut t: NoDefault) -> i32 {
        return ((*self).with(|__s| __s.v) + t.v);
    }
}
pub fn __cpp2rust_init_globals() {}
