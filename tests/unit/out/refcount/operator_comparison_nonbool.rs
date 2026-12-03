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
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub v: i32,
}
impl CppLess for X {
    fn less(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        ((operator_lt_1(a.read(), b.read())) != 0)
    }
}
pub fn operator_eq_2(mut a: X, mut b: X) -> i32 {
    return if (a.v == b.v) { 2 } else { 0 };
}
pub fn operator_ne_0(mut a: X, mut b: X) -> i32 {
    return if (a.v != b.v) { 3 } else { 0 };
}
pub fn operator_lt_1(mut a: X, mut b: X) -> i32 {
    return if (a.v < b.v) { 4 } else { 0 };
}
pub fn operator_gt_3(mut a: X, mut b: X) -> i32 {
    return if (a.v > b.v) { 5 } else { 0 };
}
pub fn operator_le_4(mut a: X, mut b: X) -> i32 {
    return if (a.v <= b.v) { 6 } else { 0 };
}
pub fn operator_ge_5(mut a: X, mut b: X) -> i32 {
    return if (a.v >= b.v) { 7 } else { 0 };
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
pub struct Result {
    #[offset(0)]
    pub r: i32,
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
pub struct Custom {
    #[offset(0)]
    pub v: i32,
}
impl Custom {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Custom>) -> Result {
        return Result {
            r: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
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
#[byte_size(4)]
pub struct Mixed {
    #[offset(0)]
    pub v: i32,
}
impl Mixed {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Mixed>) -> Result {
        return Result {
            r: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<Mixed>) -> i32 {
        return if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            8
        } else {
            0
        };
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Mixed>) -> i32 {
        return if ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) }) {
            9
        } else {
            0
        };
    }
}
impl CppLess for Mixed {
    fn less(this: Ptr<Self>, o: Ptr<Self>) -> bool {
        ((Mixed::operator_lt(this.clone(), o.clone())) != 0)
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(1)]
pub struct MyBool {
    #[offset(0)]
    pub value: bool,
}
impl ConstructibleFrom<(bool,)> for MyBool {
    fn constructor(this: Ptr<Self>, (mut v,): (bool,)) {
        field!(this, value).write(v);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<bool>>,)> for MyBool {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<bool>>,)) {
        {
            <MyBool as ConstructibleFrom<(bool,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<bool>,)> for MyBool {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<bool>,)) {
        {
            <MyBool as ConstructibleFrom<(bool,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConversionFunction<bool, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<bool>) {
        let this = this.as_pointer();
        to.write(this.with(|__s| __s.value));
        return;
    }
}
impl ImplicitConversionFunction<bool, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<i8, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<i8>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<u8, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<u8>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<i16, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<i16>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<u16, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<u16>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u16, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<i32, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<i32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<u32, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<u32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u32, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<i64, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<i64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<u64, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<u64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u64, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<i128, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<i128>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i128, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<u128, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<u128>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u128, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<isize, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<isize>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<isize, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<usize, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<usize>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<usize, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<f32, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<f32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f32, LvalueRef<Const<MyBool>>> for MyBool {}
impl ConversionFunction<f64, LvalueRef<Const<MyBool>>> for MyBool {
    fn conversion_function(this: LvalueRef<Const<MyBool>>, to: Ptr<f64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f64, LvalueRef<Const<MyBool>>> for MyBool {}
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
pub struct Boolish {
    #[offset(0)]
    pub v: i32,
}
impl CppLess for Boolish {
    fn less(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        {
            let __cmp = operator_lt_6(a.read(), b.read());
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(
                LvalueRef::bind(Rc::new(RefCell::new(__cmp)).as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }
}
pub fn operator_eq_7(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let __v: Value<MyBool> = Rc::new(RefCell::new(<MyBool>::zero_init()));
        <MyBool as ConstructibleFrom<(bool,)>>::constructor(__v.as_pointer(), ((a.v == b.v),));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_lt_6(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let __v: Value<MyBool> = Rc::new(RefCell::new(<MyBool>::zero_init()));
        <MyBool as ConstructibleFrom<(bool,)>>::constructor(__v.as_pointer(), ((a.v < b.v),));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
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
#[byte_size(1)]
pub struct RefBool {
    #[offset(0)]
    pub value: bool,
}
impl ConstructibleFrom<(bool,)> for RefBool {
    fn constructor(this: Ptr<Self>, (mut v,): (bool,)) {
        field!(this, value).write(v);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<bool>>,)> for RefBool {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<bool>>,)) {
        {
            <RefBool as ConstructibleFrom<(bool,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<bool>,)> for RefBool {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<bool>,)) {
        {
            <RefBool as ConstructibleFrom<(bool,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConversionFunction<bool, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<bool>) {
        let this = this.as_pointer();
        to.write(this.with(|__s| __s.value));
        return;
    }
}
impl ImplicitConversionFunction<bool, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<i8, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<i8>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<u8, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<u8>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<i16, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<i16>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<u16, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<u16>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u16, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<i32, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<i32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<u32, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<u32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u32, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<i64, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<i64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<u64, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<u64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u64, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<i128, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<i128>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i128, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<u128, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<u128>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u128, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<isize, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<isize>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<isize, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<usize, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<usize>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<usize, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<f32, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<f32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f32, LvalueRef<Const<RefBool>>> for RefBool {}
impl ConversionFunction<f64, LvalueRef<Const<RefBool>>> for RefBool {
    fn conversion_function(this: LvalueRef<Const<RefBool>>, to: Ptr<f64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f64, LvalueRef<Const<RefBool>>> for RefBool {}
thread_local!(
    pub static ref_true_8: Value<RefBool> = Rc::new(RefCell::new({
        let __v: Value<RefBool> = Rc::new(RefCell::new(<RefBool>::zero_init()));
        <RefBool as ConstructibleFrom<(bool,)>>::constructor(__v.as_pointer(), (true,));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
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
pub struct RefInt {
    #[offset(0)]
    pub v: i32,
}
impl RefInt {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<RefInt>) -> Ptr<RefBool> {
        return ref_true_8.with(|v| v.as_pointer());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: X = X { v: 1 };
    let mut b: X = X { v: 2 };
    let mut c: X = X { v: 1 };
    assert!((({ operator_eq_2(a, c,) }) == 2));
    assert!((({ operator_eq_2(a, b,) }) == 0));
    assert!((({ operator_ne_0(a, b,) }) == 3));
    assert!((({ operator_lt_1(a, b,) }) == 4));
    assert!((({ operator_gt_3(b, a,) }) == 5));
    assert!((({ operator_le_4(a, c,) }) == 6));
    assert!((({ operator_ge_5(a, c,) }) == 7));
    let xs: Value<Box<[X]>> = Rc::new(RefCell::new(Box::new([X { v: 3 }, X { v: 1 }, X { v: 2 }])));
    {
        let mut __tmp_0 = { xs.decay() };
        let __n = xs.decay().offset((3) as isize).iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_0.iter_at(__x), &__tmp_0.iter_at(__y)));
        reorder(__order, |__i| __tmp_0.iter_at(__i));
    };
    assert!(
        (({ (*xs.borrow())[(0) as usize].v } == 1) && ({ (*xs.borrow())[(1) as usize].v } == 2))
            && ({ (*xs.borrow())[(2) as usize].v } == 3)
    );
    let p: Value<Custom> = Rc::new(RefCell::new(Custom { v: 5 }));
    let q: Value<Custom> = Rc::new(RefCell::new(Custom { v: 2 }));
    let mut r: Result = ({ Custom::operator_cmp(p.as_pointer(), q.as_pointer()) });
    assert!((r.r == 3));
    let m: Value<Mixed> = Rc::new(RefCell::new(Mixed { v: 4 }));
    let n: Value<Mixed> = Rc::new(RefCell::new(Mixed { v: 4 }));
    assert!((({ Mixed::operator_eq(m.as_pointer(), n.as_pointer(),) }) == 9));
    assert!(({ ({ Mixed::operator_cmp(m.as_pointer(), n.as_pointer(),) }).r } == 0));
    let ms: Value<Box<[Mixed]>> = Rc::new(RefCell::new(Box::new([
        Mixed { v: 6 },
        Mixed { v: 4 },
        Mixed { v: 5 },
    ])));
    {
        let mut __tmp_1 = { ms.decay() };
        let __n = ms.decay().offset((3) as isize).iter_distance(&__tmp_1);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_1.iter_at(__x), &__tmp_1.iter_at(__y)));
        reorder(__order, |__i| __tmp_1.iter_at(__i));
    };
    assert!(
        (({ (*ms.borrow())[(0) as usize].v } == 4) && ({ (*ms.borrow())[(1) as usize].v } == 5))
            && ({ (*ms.borrow())[(2) as usize].v } == 6)
    );
    assert!((({ Mixed::operator_lt(ms.decay().offset(0), ms.decay().offset(1),) }) == 8));
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    assert!({
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        MyBool::conversion_function(
            LvalueRef::bind(
                Rc::new(RefCell::new(({ operator_eq_7(b1, Boolish { v: 1 }) }))).as_pointer(),
            ),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    assert!(
        !({
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(
                LvalueRef::bind(Rc::new(RefCell::new(({ operator_lt_6(b2, b1) }))).as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    );
    let mut lt: MyBool = ({ operator_lt_6(b1, b2) });
    assert!(lt.value);
    let bs: Value<Box<[Boolish]>> = Rc::new(RefCell::new(Box::new([
        Boolish { v: 3 },
        Boolish { v: 1 },
        Boolish { v: 2 },
    ])));
    {
        let mut __tmp_2 = { bs.decay() };
        let __n = bs.decay().offset((3) as isize).iter_distance(&__tmp_2);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_2.iter_at(__x), &__tmp_2.iter_at(__y)));
        reorder(__order, |__i| __tmp_2.iter_at(__i));
    };
    assert!(
        (({ (*bs.borrow())[(0) as usize].v } == 1) && ({ (*bs.borrow())[(1) as usize].v } == 2))
            && ({ (*bs.borrow())[(2) as usize].v } == 3)
    );
    let ri1: Value<RefInt> = Rc::new(RefCell::new(RefInt { v: 1 }));
    let ri2: Value<RefInt> = Rc::new(RefCell::new(RefInt { v: 2 }));
    assert!({
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        RefBool::conversion_function(
            LvalueRef::bind(({ RefInt::operator_eq(ri1.as_pointer(), ri2.as_pointer()) })),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    let ris: Value<Box<[RefInt]>> =
        Rc::new(RefCell::new(Box::new([RefInt { v: 1 }, RefInt { v: 2 }])));
    assert!(
        ({
            let __it: Value<Ptr<RefInt>> = Rc::new(RefCell::new(ris.decay()));
            let __last: Value<Ptr<RefInt>> =
                Rc::new(RefCell::new(ris.decay().offset((2) as isize)));
            while <Ptr<RefInt>>::not_equal(__it.as_pointer(), __last.as_pointer())
                && !WeaklyEqualityComparableWith::equal(
                    __it.borrow().iter_deref(),
                    ri2.as_pointer().clone(),
                )
            {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        } == ris.decay())
    );
    return 0;
}
impl WeaklyEqualityComparableWith for Boolish {
    fn equal(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        {
            let __cmp = operator_eq_7(a.read(), b.read());
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            MyBool::conversion_function(
                LvalueRef::bind(Rc::new(RefCell::new(__cmp)).as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }
}
impl WeaklyEqualityComparableWith for Mixed {
    fn equal(this: Ptr<Self>, o: Ptr<Self>) -> bool {
        ((Mixed::operator_eq(this.clone(), o.clone())) != 0)
    }
}
impl WeaklyEqualityComparableWith for RefInt {
    fn equal(this: Ptr<Self>, _a0: Ptr<Self>) -> bool {
        {
            let __cmp = RefInt::operator_eq(this.clone(), _a0.clone());
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            RefBool::conversion_function(
                LvalueRef::bind(__cmp.clone()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }
}
impl WeaklyEqualityComparableWith for X {
    fn not_equal(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        ((operator_ne_0(a.read(), b.read())) != 0)
    }
    fn equal(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        ((operator_eq_2(a.read(), b.read())) != 0)
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = ref_true_8.with(|_| ());
}
