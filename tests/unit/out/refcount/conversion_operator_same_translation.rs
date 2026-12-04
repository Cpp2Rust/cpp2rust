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
#[conversion_function(conversion_function_1, i8, const_lvalue_ref)]
#[conversion_function(conversion_function_2, u8, const_lvalue_ref)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn conversion_function_1(this: LvalueRef<Const<S>>, __return: Ptr<i8>) {
        let this = this.as_pointer();
        __return.write((this.with(|__s| __s.v) as i8));
        return;
    }
    pub fn conversion_function_2(this: LvalueRef<Const<S>>, __return: Ptr<u8>) {
        let this = this.as_pointer();
        __return.write(((this.with(|__s| __s.v) + 1) as u8));
        return;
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
#[conversion_function(conversion_function_1, i64, const_lvalue_ref)]
#[conversion_function(conversion_function_2, i64, const_lvalue_ref)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn conversion_function_1(this: LvalueRef<Const<T>>, __return: Ptr<i64>) {
        let this = this.as_pointer();
        __return.write((this.with(|__s| __s.v) as i64));
        return;
    }
    pub fn conversion_function_2(this: LvalueRef<Const<T>>, __return: Ptr<i64>) {
        let this = this.as_pointer();
        __return.write(((this.with(|__s| __s.v) + 1) as i64));
        return;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 65 }));
    let mut a: i8 = {
        let __v: Value<i8> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        S::conversion_function_1(
            <LvalueRef<Const<S>>>::bind(s.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut b: u8 = {
        let __v: Value<u8> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        S::conversion_function_2(
            <LvalueRef<Const<S>>>::bind(s.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(((a as i32) == (('A' as i8) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        ((({
            let __v: Value<i8> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::conversion_function_1(
                <LvalueRef<Const<S>>>::bind(s.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        } as i32)
            + ({
                let __v: Value<u8> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                S::conversion_function_2(
                    <LvalueRef<Const<S>>>::bind(s.as_pointer()),
                    Ptr::clone(&__v.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } as i32))
            == 131)
    );
    let t: Value<T> = Rc::new(RefCell::new(T { v: 3 }));
    let mut c: i64 = {
        let __v: Value<i64> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        T::conversion_function_1(
            <LvalueRef<Const<T>>>::bind(t.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut d: i64 = {
        let __v: Value<i64> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        T::conversion_function_2(
            <LvalueRef<Const<T>>>::bind(t.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((c == 3_i64));
    assert!((d == 4_i64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
