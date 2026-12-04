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
    comparison!(
        Cpp17EqualityComparable<i32>,
        equal,
        is_equal,
        EqualResult = bool,
        i32,
        |__lhs, __rhs| { ({ S::operator_eq((__lhs).clone(), (__rhs.read()),) }) }
    );
}
impl Cpp17EqualityComparable<S> for i32 {
    comparison!(
        Cpp17EqualityComparable<S>,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_eq_0((__lhs.read()), (__rhs).clone(),) }) }
    );
}
impl WeaklyEqualityComparableWith<i32> for S {
    comparison!(
        WeaklyEqualityComparableWith<i32>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        i32,
        |__lhs, __rhs| { ({ S::operator_ne((__lhs).clone(), (__rhs.read()),) }) }
    );
}
impl WeaklyEqualityComparableWith<S> for i32 {
    comparison!(
        WeaklyEqualityComparableWith<S>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_ne_1((__lhs.read()), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable<i32> for S {
    comparison!(
        LessThanComparable<i32>,
        less,
        is_less,
        Result = bool,
        i32,
        |__lhs, __rhs| { ({ S::operator_lt((__lhs).clone(), (__rhs.read()),) }) }
    );
}
impl LessThanComparable<S> for i32 {
    comparison!(
        LessThanComparable<S>,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| { ({ operator_lt_2((__lhs.read()), (__rhs).clone(),) }) }
    );
}
impl Cpp17EqualityComparable<f64> for S {
    comparison!(
        Cpp17EqualityComparable<f64>,
        equal,
        is_equal,
        EqualResult = bool,
        f64,
        |__lhs, __rhs| { ({ S::operator_eq((__lhs).clone(), ((__rhs.read()) as i32),) }) }
    );
}
impl Cpp17EqualityComparable<S> for f64 {
    comparison!(
        Cpp17EqualityComparable<S>,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_eq_0(((__lhs.read()) as i32), (__rhs).clone(),) }) }
    );
}
impl WeaklyEqualityComparableWith<f64> for S {
    comparison!(
        WeaklyEqualityComparableWith<f64>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        f64,
        |__lhs, __rhs| { ({ S::operator_ne((__lhs).clone(), ((__rhs.read()) as i32),) }) }
    );
}
impl WeaklyEqualityComparableWith<S> for f64 {
    comparison!(
        WeaklyEqualityComparableWith<S>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_ne_1(((__lhs.read()) as i32), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable<f64> for S {
    comparison!(
        LessThanComparable<f64>,
        less,
        is_less,
        Result = bool,
        f64,
        |__lhs, __rhs| { ({ S::operator_lt((__lhs).clone(), ((__rhs.read()) as i32),) }) }
    );
}
impl LessThanComparable<S> for f64 {
    comparison!(
        LessThanComparable<S>,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| { ({ operator_lt_2(((__lhs.read()) as i32), (__rhs).clone(),) }) }
    );
}
impl Cpp17EqualityComparable<i64> for S {
    comparison!(
        Cpp17EqualityComparable<i64>,
        equal,
        is_equal,
        EqualResult = bool,
        i64,
        |__lhs, __rhs| { ({ S::operator_eq((__lhs).clone(), ((__rhs.read()) as i32),) }) }
    );
}
impl Cpp17EqualityComparable<S> for i64 {
    comparison!(
        Cpp17EqualityComparable<S>,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_eq_0(((__lhs.read()) as i32), (__rhs).clone(),) }) }
    );
}
impl WeaklyEqualityComparableWith<i64> for S {
    comparison!(
        WeaklyEqualityComparableWith<i64>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        i64,
        |__lhs, __rhs| { ({ S::operator_ne((__lhs).clone(), ((__rhs.read()) as i32),) }) }
    );
}
impl WeaklyEqualityComparableWith<S> for i64 {
    comparison!(
        WeaklyEqualityComparableWith<S>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_ne_1(((__lhs.read()) as i32), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable<i64> for S {
    comparison!(
        LessThanComparable<i64>,
        less,
        is_less,
        Result = bool,
        i64,
        |__lhs, __rhs| { ({ S::operator_lt((__lhs).clone(), ((__rhs.read()) as i32),) }) }
    );
}
impl LessThanComparable<S> for i64 {
    comparison!(
        LessThanComparable<S>,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| { ({ operator_lt_2(((__lhs.read()) as i32), (__rhs).clone(),) }) }
    );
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
