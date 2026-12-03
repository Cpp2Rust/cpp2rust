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
pub struct p1_constructible_from_Meters {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p1_constructible_from_Meters {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, value).write(v);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p1_constructible_from_Meters {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_constructible_from_Meters as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_constructible_from_Meters {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_constructible_from_Meters as ConstructibleFrom<(i32,)>>::constructor(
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
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator)));
        return;
    }
}
impl ConversionFunction<bool, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<bool>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<bool>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i8, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<i8>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u8, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<u8>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i16, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<i16>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u16, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<u16>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u32, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<u32>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i64, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<i64>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u64, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<u64>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i128, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<i128>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u128, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<u128>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<isize, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<isize>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<usize, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<usize>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<f32, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<f32>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<f64, LvalueRef<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    fn conversion_function(this: LvalueRef<Const<p1_constructible_from_Ratio>>, to: Ptr<f64>) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p1_constructible_from_Ratio::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i32 as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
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
            object!(
                __first,
                p1_constructible_from_Meters,
                (LvalueRef<Const<i32>>,),
                (LvalueRef::<Const<i32>>::bind(
                    (*source.borrow()).0.as_pointer()
                ),)
            );
            object!(
                __second,
                i32,
                (LvalueRef<Const<p1_constructible_from_Ratio>>,),
                (LvalueRef::<Const<p1_constructible_from_Ratio>>::bind(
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
    DefaultInitializable,
    Memberwise,
    MoveAssignable,
    Default,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct p1_copy_constructible_NonConstCopy {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p1_copy_constructible_NonConstCopy {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, value).write(v);
    }
}
impl ConvertibleTo<p1_copy_constructible_NonConstCopy> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p1_copy_constructible_NonConstCopy {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_copy_constructible_NonConstCopy as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_copy_constructible_NonConstCopy> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_copy_constructible_NonConstCopy {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_copy_constructible_NonConstCopy as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_copy_constructible_NonConstCopy> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<p1_copy_constructible_NonConstCopy>,)>
    for p1_copy_constructible_NonConstCopy
{
    fn constructor(this: Ptr<Self>, (other,): (LvalueRef<p1_copy_constructible_NonConstCopy>,)) {
        let other = other.as_pointer();
        field!(this, value).write((other.with(|__s| __s.value) + 1));
    }
}
impl ConvertibleTo<p1_copy_constructible_NonConstCopy>
    for LvalueRef<p1_copy_constructible_NonConstCopy>
{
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
    object!(original, p1_copy_constructible_NonConstCopy, (i32,), (1,));
    object!(
        copy,
        p1_copy_constructible_NonConstCopy,
        (LvalueRef<p1_copy_constructible_NonConstCopy>,),
        (LvalueRef::bind(original.as_pointer()),)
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
pub fn __cpp2rust_init_globals() {}
