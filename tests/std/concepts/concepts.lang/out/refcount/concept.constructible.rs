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
#[constructible_from(i32, construct, value, explicit)]
#[byte_size(4)]
pub struct p1_constructible_from_Meters {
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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct p1_constructible_from_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl ConversionFunction<i32, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<i32>) {
        let this = &this.as_pointer();
        to.write(((*this).with(|__s| __s.numerator) / (*this).with(|__s| __s.denominator)));
        return;
    }
}
const _: () = assert!(true, "std::constructible_from<Meters, int>");
const _: () = assert!(true, "std::constructible_from<int, const Ratio &>");
const _: () = assert!(!(false), "!std::constructible_from<Meters, const Ratio &>");
pub fn test_0() {
    let source: Value<(Value<i32>, Value<p1_constructible_from_Ratio>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(2)),
        Rc::new(RefCell::new(
            (p1_constructible_from_Ratio {
                numerator: 9,
                denominator: 3,
            }),
        )),
    )));
    let converted: Value<(Value<p1_constructible_from_Meters>, Value<i32>)> =
        Rc::new(RefCell::new({
            let __v: Value<std_pair_p1_constructible_from_Meters__int_> = Rc::new(RefCell::new(
                <std_pair_p1_constructible_from_Meters__int_>::zero_init(),
            ));
            std_pair_p1_constructible_from_Meters__int_Impl::construct_1(
                &__v.as_pointer(),
                source.as_pointer(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
    assert!(
        ({
            ({ (*(*converted.borrow()).0.borrow()).value } == 2)
                && ((*(*converted.borrow()).1.borrow()) == 3)
        })
    );
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    ConstructibleFrom,
    DefaultInitializable,
    Memberwise,
    MoveAssignable,
    Default,
)]
#[memberwise(copy_assign)]
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct p1_copy_constructible_NonConstCopy {
    #[offset(0)]
    pub value: i32,
}
const _: () = assert!(
    true,
    "std::constructible_from<NonConstCopy, NonConstCopy &>"
);
const _: () = assert!(
    !(false),
    "!std::constructible_from<NonConstCopy, const NonConstCopy &>"
);
const _: () = assert!(!(false), "!std::copy_constructible<NonConstCopy>");
pub fn test_1() {
    object!(original, p1_copy_constructible_NonConstCopy(1));
    object!(
        copy,
        p1_copy_constructible_NonConstCopy::copy_from(original.as_pointer())
    );
    assert!(({ (*copy.borrow()).value } == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
pub trait p1_constructible_from_MetersImpl {
    fn construct(&self, v: i32);
}
impl p1_constructible_from_MetersImpl for Ptr<p1_constructible_from_Meters> {
    fn construct(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
}
pub trait p1_copy_constructible_NonConstCopyImpl {
    fn construct(&self, v: i32);
    fn copy_from(&self, other: Ptr<p1_copy_constructible_NonConstCopy>);
}
impl p1_copy_constructible_NonConstCopyImpl for Ptr<p1_copy_constructible_NonConstCopy> {
    fn construct(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
    fn copy_from(&self, other: Ptr<p1_copy_constructible_NonConstCopy>) {
        field!((*self), value).write((other.with(|__s| __s.value) + 1));
    }
}
pub fn __cpp2rust_init_globals() {}
