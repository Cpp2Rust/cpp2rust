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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct Static {}
impl Static {
    pub fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return (a * b);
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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(conversion_function_5, i32, const_lvalue_ref)]
#[conversion_function(conversion_function_6, bool, const_lvalue_ref, explicit)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_call_1(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.v);
    }
    pub fn operator_call_2(this: Ptr<Self>, mut a: i32) -> i32 {
        return (this.with(|__s| __s.v) + a);
    }
    pub fn operator_call_3(this: Ptr<Self>, mut a: i32, mut b: i32) -> i32 {
        return ((this.with(|__s| __s.v) + a) + b);
    }
    pub fn operator_comma(this: Ptr<Self>, o: Ptr<S>) -> S {
        return S {
            v: ({ (this.with(|__s| __s.v) * 10) } + { o.with(|__s| __s.v) }),
        };
    }
    pub fn conversion_function_5(this: LvalueRef<Const<S>>, __return: Ptr<i32>) {
        let this = this.as_pointer();
        __return.write(this.with(|__s| __s.v));
        return;
    }
    pub fn conversion_function_6(this: LvalueRef<Const<S>>, __return: Ptr<bool>) {
        let this = this.as_pointer();
        __return.write((this.with(|__s| __s.v) != 0));
        return;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 3 }));
    let t: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
    assert!((({ S::operator_call_1(s.as_pointer(),) }) == 3));
    assert!((({ S::operator_call_2(s.as_pointer(), 1,) }) == 4));
    assert!((({ S::operator_call_3(s.as_pointer(), 1, 2,) }) == 6));
    assert!(({ ({ S::operator_comma(s.as_pointer(), t.as_pointer(),) }).v } == 34));
    let mut i: i32 = {
        let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        S::conversion_function_5(
            <LvalueRef<Const<S>>>::bind(s.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((i == 3));
    assert!(
        (({
            let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::conversion_function_5(
                <LvalueRef<Const<S>>>::bind(s.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        } + 1)
            == 4)
    );
    if {
        let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        S::conversion_function_6(
            <LvalueRef<Const<S>>>::bind(s.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    } {
        assert!({
            let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::conversion_function_6(
                <LvalueRef<Const<S>>>::bind(s.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    } else {
        assert!(false);
    }
    let z: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!({
        let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        S::conversion_function_6(
            <LvalueRef<Const<S>>>::bind(s.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    assert!(
        !({
            let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::conversion_function_6(
                <LvalueRef<Const<S>>>::bind(z.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    );
    assert!(
        ({
            let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::conversion_function_6(
                <LvalueRef<Const<S>>>::bind(s.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }) && (!({
            let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::conversion_function_6(
                <LvalueRef<Const<S>>>::bind(z.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))
    );
    let st: Value<Static> = Rc::new(RefCell::new(<Static>::default()));
    assert!((({ Static::operator_call(6, 7,) }) == 42));
    assert!((({ S::operator_call_1(Rc::new(RefCell::new(S { v: 5 })).as_pointer(),) }) == 5));
    assert!((({ S::operator_call_3(Rc::new(RefCell::new(S { v: 5 })).as_pointer(), 1, 1,) }) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
