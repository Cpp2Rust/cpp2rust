extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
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
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct Value_ {
    #[offset(0)]
    pub v: i32,
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg)]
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
                Ptr_Impl::new(&__v.as_pointer());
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
        StructWithCtorImpl::new(&__v.as_pointer(), { 1 }, { 2 });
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
        Ptr_Impl::new(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((p.v1.v == 11));
    assert!((p.v2.v == 22));
    return 0;
}
pub trait Ptr_Impl {
    fn new(&self);
}
impl Ptr_Impl for Ptr<Ptr_> {
    fn new(&self) {
        {
            let __f = {
                let __v: Value<Value_> = Rc::new(RefCell::new(<Value_>::zero_init()));
                Value_Impl::new(&__v.as_pointer(), { 11 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.v1 = __f);
        }
        {
            let __f = {
                let __v: Value<Value_> = Rc::new(RefCell::new(<Value_>::zero_init()));
                Value_Impl::new(&__v.as_pointer(), { 22 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.v2 = __f);
        }
    }
}
pub trait StructWithCtorImpl {
    fn new(&self, x1: i32, x2: i32);
    fn x1(&self) -> Ptr<i32>;
    fn x2(&self) -> Ptr<i32>;
}
impl StructWithCtorImpl for Ptr<StructWithCtor> {
    fn new(&self, mut x1: i32, mut x2: i32) {
        {
            let __f = x1;
            self.with_mut(|__s| __s.x1_ = __f);
        }
        {
            let __f = x2;
            self.with_mut(|__s| __s.x2_ = __f);
        }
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
    fn new(&self, u: i32);
}
impl Value_Impl for Ptr<Value_> {
    fn new(&self, mut u: i32) {
        {
            let __f = u;
            self.with_mut(|__s| __s.v = __f);
        }
    }
}
pub fn __cpp2rust_init_globals() {}
