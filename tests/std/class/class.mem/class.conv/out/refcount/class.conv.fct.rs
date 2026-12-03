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
        let this = this.as_pointer();
        to.write(field!(this, value).with_mut(|__v| __v.prefix_inc().clone()));
        return;
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<bool, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<bool>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<bool>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<bool, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<i8, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<i8>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<u8, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<u8>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<i16, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<i16>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<u16, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<u16>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u16, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<i32, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<i32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<u32, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<u32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u32, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<u64, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<u64>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u64, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<i128, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<i128>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i128, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<u128, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<u128>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u128, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<isize, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(
        this: LvalueRef<p2_non_const_conversion_function_Gauge>,
        to: Ptr<isize>,
    ) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<isize, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<usize, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(
        this: LvalueRef<p2_non_const_conversion_function_Gauge>,
        to: Ptr<usize>,
    ) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<usize, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<f32, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<f32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f32, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunction<f64, LvalueRef<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    fn conversion_function(this: LvalueRef<p2_non_const_conversion_function_Gauge>, to: Ptr<f64>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            p2_non_const_conversion_function_Gauge::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i64 as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f64, LvalueRef<p2_non_const_conversion_function_Gauge>>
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
        p2_non_const_conversion_function_Gauge::conversion_function(
            LvalueRef::bind(gauge.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((converted == 21_i64));
    assert!(({ (*gauge.borrow()).value } == 21_i64));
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
)]
#[byte_size(8)]
pub struct p2_implicit_conversion_function_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl ConversionFunction<i32, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<i32>,
    ) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator)));
        return;
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<bool, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<bool>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<bool>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<bool, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<i8, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<i8>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<u8, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<u8>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<i16, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<i16>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<u16, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<u16>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u16, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<u32, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<u32>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u32, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<i64, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<i64>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<u64, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<u64>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u64, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<i128, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<i128>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i128, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<u128, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<u128>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u128, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<isize, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<isize>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<isize, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<usize, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<usize>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<usize, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<f32, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<f32>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f32, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunction<f64, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    fn conversion_function(
        this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        to: Ptr<f64>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_implicit_conversion_function_Ratio::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f64, LvalueRef<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
}
pub fn test_1() {
    let ratio: Value<p2_implicit_conversion_function_Ratio> =
        Rc::new(RefCell::new(p2_implicit_conversion_function_Ratio {
            numerator: 9,
            denominator: 3,
        }));
    let mut value: i32 = {
        let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
        p2_implicit_conversion_function_Ratio::conversion_function(
            LvalueRef::bind(ratio.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((value == 3));
    let source: Value<(
        Value<p2_implicit_conversion_function_Ratio>,
        Value<p2_implicit_conversion_function_Ratio>,
    )> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            (p2_implicit_conversion_function_Ratio {
                numerator: 8,
                denominator: 2,
            }),
        )),
        Rc::new(RefCell::new(
            (p2_implicit_conversion_function_Ratio {
                numerator: 6,
                denominator: 3,
            }),
        )),
    )));
    let converted: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new({
        object!(
            __first,
            i32,
            (LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,),
            (
                LvalueRef::<Const<p2_implicit_conversion_function_Ratio>>::bind(
                    (*source.borrow()).0.as_pointer()
                ),
            )
        );
        object!(
            __second,
            i64,
            (LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,),
            (
                LvalueRef::<Const<p2_implicit_conversion_function_Ratio>>::bind(
                    (*source.borrow()).1.as_pointer()
                ),
            )
        );
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(
        ({
            ((*(*converted.borrow()).0.borrow()) == 4)
                && ((*(*converted.borrow()).1.borrow()) == 2_i64)
        })
    );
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
)]
#[byte_size(4)]
pub struct p2_explicit_conversion_function_Flag {
    #[offset(0)]
    pub value: i32,
}
impl ConversionFunction<bool, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<bool>,
    ) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.value) != 0));
        return;
    }
}
impl ConversionFunction<i8, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<i8>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u8, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<u8>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i16, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<i16>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u16, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<u16>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i32, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<i32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u32, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<u32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i64, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<i64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u64, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<u64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i128, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<i128>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u128, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<u128>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<isize, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<isize>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<usize, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<usize>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<f32, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<f32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<f64, LvalueRef<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>,
        to: Ptr<f64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
pub fn test_2() {
    let on: Value<p2_explicit_conversion_function_Flag> =
        Rc::new(RefCell::new(p2_explicit_conversion_function_Flag {
            value: 1,
        }));
    let off: Value<p2_explicit_conversion_function_Flag> =
        Rc::new(RefCell::new(p2_explicit_conversion_function_Flag {
            value: 0,
        }));
    assert!({
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        p2_explicit_conversion_function_Flag::conversion_function(
            LvalueRef::bind(on.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    assert!(
        !({
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_explicit_conversion_function_Flag::conversion_function(
                LvalueRef::bind(off.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    );
    let mut cast: bool = {
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        p2_explicit_conversion_function_Flag::conversion_function(
            LvalueRef::bind(on.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(cast);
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
)]
#[byte_size(4)]
pub struct p1_conversion_function_to_reference_Holder {
    #[offset(0)]
    pub value: i32,
}
impl ConversionFunction<LvalueRef<i32>, LvalueRef<p1_conversion_function_to_reference_Holder>>
    for p1_conversion_function_to_reference_Holder
{
    fn conversion_function(
        this: LvalueRef<p1_conversion_function_to_reference_Holder>,
        to: Ptr<LvalueRef<i32>>,
    ) {
        let this = this.as_pointer();
        to.write(<LvalueRef<i32>>::bind(field_ptr!(this, value)));
        return;
    }
}
impl
    ImplicitConversionFunction<
        LvalueRef<i32>,
        LvalueRef<p1_conversion_function_to_reference_Holder>,
    > for p1_conversion_function_to_reference_Holder
{
}
pub fn test_3() {
    let holder: Value<p1_conversion_function_to_reference_Holder> =
        Rc::new(RefCell::new(p1_conversion_function_to_reference_Holder {
            value: 1,
        }));
    let ref_: Ptr<i32> = {
        let __v: Value<LvalueRef<i32>> = Rc::new(RefCell::new(<LvalueRef<i32>>::zero_init()));
        p1_conversion_function_to_reference_Holder::conversion_function(
            LvalueRef::bind(holder.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        (Rc::try_unwrap(__v).ok().unwrap().into_inner()).as_pointer()
    };
    ref_.write(5);
    assert!(({ (*holder.borrow()).value } == 5));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
