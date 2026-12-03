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
#[byte_size(4)]
pub struct p1_convertible_to_Meters {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p1_convertible_to_Meters {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, value).write(v);
    }
}
impl ConvertibleTo<p1_convertible_to_Meters> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p1_convertible_to_Meters {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_convertible_to_Meters as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_convertible_to_Meters> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_convertible_to_Meters {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_convertible_to_Meters as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_convertible_to_Meters> for RvalueRef<i32> {}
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
pub struct p1_convertible_to_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl ConstructibleFrom<(i32,)> for p1_convertible_to_Celsius {
    fn constructor(this: Ptr<Self>, (mut d,): (i32,)) {
        field!(this, degrees).write(d);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p1_convertible_to_Celsius {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_convertible_to_Celsius as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_convertible_to_Celsius {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_convertible_to_Celsius as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct p1_convertible_to_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl ConversionFunction<i32, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<i32>) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator)));
        return;
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<bool, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<bool>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<bool>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<bool, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<i8, LvalueRef<Const<p1_convertible_to_Ratio>>> for p1_convertible_to_Ratio {
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<i8>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<u8, LvalueRef<Const<p1_convertible_to_Ratio>>> for p1_convertible_to_Ratio {
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<u8>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<i16, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<i16>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<u16, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<u16>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u16, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<u32, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<u32>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u32, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<i64, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<i64>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<u64, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<u64>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u64, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<i128, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<i128>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i128, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<u128, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<u128>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u128, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<isize, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<isize>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<isize, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<usize, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<usize>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<usize, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<f32, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<f32>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f32, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunction<f64, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_convertible_to_Ratio>>, to: Ptr<f64>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_convertible_to_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f64, LvalueRef<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
const _: () = assert!(true, "std::convertible_to<int, Meters>");
const _: () = assert!(!(false), "!std::convertible_to<int, Celsius>");
const _: () = assert!(true, "std::convertible_to<const Ratio &, int>");
pub fn to_meters_0(mut meters: p1_convertible_to_Meters) -> p1_convertible_to_Meters {
    return meters;
}
pub fn test_1() {
    let mut meters: p1_convertible_to_Meters = ({
        to_meters_0({
            let __v: Value<p1_convertible_to_Meters> =
                Rc::new(RefCell::new(<p1_convertible_to_Meters>::zero_init()));
            <p1_convertible_to_Meters as ConstructibleFrom<(i32,)>>::constructor(
                __v.as_pointer(),
                (7,),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    assert!((meters.value == 7));
    let ratio: Value<p1_convertible_to_Ratio> = Rc::new(RefCell::new(p1_convertible_to_Ratio {
        numerator: 8,
        denominator: 4,
    }));
    let mut value: i32 = {
        let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
        p1_convertible_to_Ratio::conversion_function(
            LvalueRef::bind(ratio.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((value == 2));
    let converted: Value<(Value<p1_convertible_to_Meters>, Value<i32>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(3)),
            Rc::new(RefCell::new(
                (p1_convertible_to_Ratio {
                    numerator: 10,
                    denominator: 5,
                }),
            )),
        )))
        .as_pointer(),)
        {
            (__tmp_0,) => {
                object!(
                    __first,
                    p1_convertible_to_Meters,
                    (RvalueRef<i32>,),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).0.as_pointer()
                    ),)
                );
                object!(
                    __second,
                    i32,
                    (RvalueRef<p1_convertible_to_Ratio>,),
                    (RvalueRef::<p1_convertible_to_Ratio>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer()
                    ),)
                );
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(
        ({
            ({ (*(*converted.borrow()).0.borrow()).value } == 3)
                && ((*(*converted.borrow()).1.borrow()) == 2)
        })
    );
}
pub fn test_2() {
    let source: Value<(Value<i32>, Value<i16>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new((2 as i16))),
    )));
    let converted: Value<(Value<i64>, Value<i32>)> = Rc::new(RefCell::new({
        object!(
            __first,
            i64,
            (LvalueRef<Const<i32>>,),
            (LvalueRef::<Const<i32>>::bind(
                (*source.borrow()).0.as_pointer()
            ),)
        );
        object!(
            __second,
            i32,
            (LvalueRef<Const<i16>>,),
            (LvalueRef::<Const<i16>>::bind(
                (*source.borrow()).1.as_pointer()
            ),)
        );
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(
        ({
            ((*(*converted.borrow()).0.borrow()) == 1_i64)
                && ((*(*converted.borrow()).1.borrow()) == 2)
        })
    );
    let flags: Value<(Value<bool>, Value<f64>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(3)),
            Rc::new(RefCell::new(4)),
        )))
        .as_pointer(),)
        {
            (__tmp_1,) => {
                object!(
                    __first,
                    bool,
                    (RvalueRef<i32>,),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_1.upgrade().deref()).0.as_pointer()
                    ),)
                );
                object!(
                    __second,
                    f64,
                    (RvalueRef<i32>,),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_1.upgrade().deref()).1.as_pointer()
                    ),)
                );
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(({ (*(*flags.borrow()).0.borrow()) && ((*(*flags.borrow()).1.borrow()) == 4_f64) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
