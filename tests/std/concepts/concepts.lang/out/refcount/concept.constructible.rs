extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p1_constructible_from_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_constructible_from_Meters {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_constructible_from_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl p1_constructible_from_Ratio {
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator));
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
    object!(
        converted,
        ((Value<p1_constructible_from_Meters>, Value<i32>)),
        |converted| {
            <p1_constructible_from_Meters as ConstructibleFrom<_>>::construct(
                (converted.clone()).with(|__p| __p.0.as_pointer()),
                ((*source.borrow()).0.as_pointer().bind_lvalue(),),
            );
            <i32 as ConstructibleFrom<_>>::construct(
                (converted.clone()).with(|__p| __p.1.as_pointer()),
                ((*source.borrow()).1.as_pointer().bind_lvalue(),),
            );
        }
    );
    assert!(
        ({
            ({ (*(*converted.borrow()).0.borrow()).value } == 2)
                && ((*(*converted.borrow()).1.borrow()) == 3)
        })
    );
}
#[derive(
    TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<p1_copy_constructible_NonConstCopy >)]
#[byte_size(4)]
pub struct p1_copy_constructible_NonConstCopy {
    #[offset(0)]
    pub value: i32,
}
impl p1_copy_constructible_NonConstCopy {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<p1_copy_constructible_NonConstCopy>) {
        let other = other.as_pointer();
        field!(this, value).write((other.with(|__s| __s.value) + 1));
    }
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
    object!(
        original,
        p1_copy_constructible_NonConstCopy::constructor_1(1)
    );
    object!(
        copy,
        p1_copy_constructible_NonConstCopy::constructor_2(LvalueRef::bind(original.as_pointer()))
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
impl ConstructibleFrom<(LvalueRef<i32>,)> for p1_constructible_from_Meters {
    fn construct(__return: Ptr<p1_constructible_from_Meters>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p1_constructible_from_Meters::constructor_1(__return.clone(), (args.read()));
    }
}
impl ConversionFunction<i32> for p1_constructible_from_Ratio {
    fn convert(__return: Ptr<i32>, from: RvalueRef<p1_constructible_from_Ratio>) {
        let from = from.as_pointer();
        __return.write(({ p1_constructible_from_Ratio::to_i32(LvalueRef::bind((from).clone())) }));
    }
}
pub fn __cpp2rust_init_globals() {}
