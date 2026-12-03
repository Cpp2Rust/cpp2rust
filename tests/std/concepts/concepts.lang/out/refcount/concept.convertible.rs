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
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct p1_convertible_to_Meters {
    #[offset(0)]
    pub value: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(i32, construct, value, explicit)]
#[byte_size(4)]
pub struct p1_convertible_to_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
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
        let this = &this.as_pointer();
        to.write(((*this).with(|__s| __s.numerator) / (*this).with(|__s| __s.denominator)));
        return;
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<p1_convertible_to_Ratio>>>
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
            p1_convertible_to_MetersImpl::construct(&__v.as_pointer(), 7);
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
                let __first: Value<p1_convertible_to_Meters> =
                    Rc::new(RefCell::new(<p1_convertible_to_Meters>::zero_init()));
                ConstructibleFrom::constructor(
                    &__first.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).0.as_pointer(),
                    ),),
                );
                let __second: Value<i32> = Rc::new(RefCell::new(<i32>::zero_init()));
                ConstructibleFrom::constructor(
                    &__second.as_pointer(),
                    (RvalueRef::<p1_convertible_to_Ratio>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer(),
                    ),),
                );
                (__first, __second)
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
        let __v: Value<std_pair_long__int_> =
            Rc::new(RefCell::new(<std_pair_long__int_>::zero_init()));
        std_pair_long__int_Impl::construct_1(&__v.as_pointer(), source.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
                let __first: Value<bool> = Rc::new(RefCell::new(<bool>::zero_init()));
                ConstructibleFrom::constructor(
                    &__first.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_1.upgrade().deref()).0.as_pointer(),
                    ),),
                );
                let __second: Value<f64> = Rc::new(RefCell::new(<f64>::zero_init()));
                ConstructibleFrom::constructor(
                    &__second.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_1.upgrade().deref()).1.as_pointer(),
                    ),),
                );
                (__first, __second)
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
pub trait p1_convertible_to_CelsiusImpl {
    fn construct(&self, d: i32);
}
impl p1_convertible_to_CelsiusImpl for Ptr<p1_convertible_to_Celsius> {
    fn construct(&self, mut d: i32) {
        field!((*self), degrees).write(d);
    }
}
pub trait p1_convertible_to_MetersImpl {
    fn construct(&self, v: i32);
}
impl p1_convertible_to_MetersImpl for Ptr<p1_convertible_to_Meters> {
    fn construct(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
}
pub fn __cpp2rust_init_globals() {}
