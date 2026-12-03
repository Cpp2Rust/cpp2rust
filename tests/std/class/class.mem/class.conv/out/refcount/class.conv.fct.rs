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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct p2_non_const_conversion_function_Gauge {
    #[offset(0)]
    pub value: i64,
}
impl ConversionFunction<i64, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<i64>) {
        let this = &this.as_pointer();
        to.write(field!((*this), value).with_mut(|__v| __v.prefix_inc().clone()));
        return;
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
pub fn test_0() {
    let gauge: Value<p2_non_const_conversion_function_Gauge> =
        Rc::new(RefCell::new(p2_non_const_conversion_function_Gauge {
            value: 20_i64,
        }));
    let mut converted: i64 = {
        let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
        <p2_non_const_conversion_function_Gauge as ConversionFunction<
            i64,
            LvalueRef<p2_non_const_conversion_function_Gauge>,
        >>::conversion_function(
            <LvalueRef<p2_non_const_conversion_function_Gauge>>::bind(gauge.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((converted == 21_i64));
    assert!(({ (*gauge.borrow()).value } == 21_i64));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
