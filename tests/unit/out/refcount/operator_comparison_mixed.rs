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
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_eq(this: Ptr<Self>, mut o: i32) -> bool {
        return (this.with(|__s| __s.v) == o);
    }
    pub fn operator_ne(this: Ptr<Self>, mut o: i32) -> bool {
        return (this.with(|__s| __s.v) != o);
    }
    pub fn operator_lt(this: Ptr<Self>, mut o: i32) -> bool {
        return (this.with(|__s| __s.v) < o);
    }
    pub fn operator_gt(this: Ptr<Self>, mut o: f64) -> bool {
        return ((this.with(|__s| __s.v) as f64) > o);
    }
    pub fn operator_le(this: Ptr<Self>, mut o: i64) -> bool {
        return ((this.with(|__s| __s.v) as i64) <= o);
    }
    pub fn operator_ge(this: Ptr<Self>, mut o: Ptr<i8>) -> bool {
        return ({ this.with(|__s| __s.v) } >= { (((o.read()) as i32) - (('0' as i8) as i32)) });
    }
}
impl Cpp17EqualityComparable<i32> for S {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<i32>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_eq((__lhs).clone(), (__rhs.read())) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<i32>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_eq((__lhs).clone(), (__rhs.read())) });
    }
}
impl Cpp17EqualityComparable<S> for i32 {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<i32>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_0((__lhs.read()), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<i32>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_0((__lhs.read()), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith<i32> for S {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<i32>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_ne((__lhs).clone(), (__rhs.read())) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<i32>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_ne((__lhs).clone(), (__rhs.read())) });
    }
}
impl WeaklyEqualityComparableWith<S> for i32 {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<i32>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_ne_1((__lhs.read()), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<i32>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_ne_1((__lhs.read()), (__rhs).clone()) });
    }
}
impl Cpp17EqualityComparable<f64> for S {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<f64>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_eq((__lhs).clone(), ((__rhs.read()) as i32)) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<f64>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_eq((__lhs).clone(), ((__rhs.read()) as i32)) });
    }
}
impl Cpp17EqualityComparable<S> for f64 {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<f64>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_0(((__lhs.read()) as i32), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<f64>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_0(((__lhs.read()) as i32), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith<f64> for S {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<f64>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_ne((__lhs).clone(), ((__rhs.read()) as i32)) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<f64>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_ne((__lhs).clone(), ((__rhs.read()) as i32)) });
    }
}
impl WeaklyEqualityComparableWith<S> for f64 {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<f64>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_ne_1(((__lhs.read()) as i32), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<f64>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_ne_1(((__lhs.read()) as i32), (__rhs).clone()) });
    }
}
impl Cpp17EqualityComparable<i64> for S {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<i64>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_eq((__lhs).clone(), ((__rhs.read()) as i32)) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<i64>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_eq((__lhs).clone(), ((__rhs.read()) as i32)) });
    }
}
impl Cpp17EqualityComparable<S> for i64 {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<i64>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_0(((__lhs.read()) as i32), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<i64>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_0(((__lhs.read()) as i32), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith<i64> for S {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<i64>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_ne((__lhs).clone(), ((__rhs.read()) as i32)) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<i64>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_ne((__lhs).clone(), ((__rhs.read()) as i32)) });
    }
}
impl WeaklyEqualityComparableWith<S> for i64 {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<i64>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_ne_1(((__lhs.read()) as i32), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<i64>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_ne_1(((__lhs.read()) as i32), (__rhs).clone()) });
    }
}
pub fn operator_eq_0(mut a: i32, b: Ptr<S>) -> bool {
    return ({ a } == { b.with(|__s| __s.v) });
}
pub fn operator_ne_1(mut a: i32, b: Ptr<S>) -> bool {
    return ({ a } != { b.with(|__s| __s.v) });
}
pub fn operator_lt_2(mut a: i32, b: Ptr<S>) -> bool {
    return ({ a } < { b.with(|__s| __s.v) });
}
pub fn operator_gt_3(mut a: f64, b: Ptr<S>) -> bool {
    return ({ a } > { (b.with(|__s| __s.v) as f64) });
}
pub fn operator_le_4(mut a: i64, b: Ptr<S>) -> bool {
    return ({ a } <= { (b.with(|__s| __s.v) as i64) });
}
pub fn operator_ge_5(mut a: Ptr<i8>, b: Ptr<S>) -> bool {
    return ({ (((a.read()) as i32) - (('0' as i8) as i32)) } >= { b.with(|__s| __s.v) });
}
pub fn operator_lt_6(a: Ptr<S>, mut b: i32) -> bool {
    return ({ (a.with(|__s| __s.v) + 1) } < { b });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 5 }));
    let cs: Ptr<S> = s.as_pointer();
    assert!(({ S::operator_eq((cs).clone(), 5,) }));
    assert!(({ S::operator_ne((cs).clone(), 4,) }));
    assert!(({ S::operator_lt((cs).clone(), 6,) }));
    assert!(({ S::operator_gt((cs).clone(), 4.5_f64,) }));
    assert!(({ S::operator_le((cs).clone(), 5_i64,) }));
    assert!(({ S::operator_ge((cs).clone(), Ptr::<i8>::from_string_literal(b"3"),) }));
    assert!(({ operator_eq_0(5, s.as_pointer(),) }));
    assert!(({ operator_ne_1(4, s.as_pointer(),) }));
    assert!(({ operator_lt_2(4, s.as_pointer(),) }));
    assert!(({ operator_gt_3(5.5_f64, s.as_pointer(),) }));
    assert!(({ operator_le_4(5_i64, s.as_pointer(),) }));
    assert!(({ operator_ge_5(Ptr::<i8>::from_string_literal(b"7"), s.as_pointer(),) }));
    assert!(({ operator_lt_6(s.as_pointer(), 7,) }));
    assert!(!({ operator_lt_6(s.as_pointer(), 6,) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
