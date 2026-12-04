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
#[conversion_function(to_i64, LvalueRef<p2_non_const_conversion_function_Gauge >, i64 )]
#[byte_size(8)]
pub struct p2_non_const_conversion_function_Gauge {
    #[offset(0)]
    pub value: i64,
}
impl p2_non_const_conversion_function_Gauge {
    pub fn to_i64(this: Ptr<Self>) -> i64 {
        return field!(this, value).with_mut(|__v| __v.prefix_inc().clone());
    }
}
pub fn test_0() {
    let gauge: Value<p2_non_const_conversion_function_Gauge> =
        Rc::new(RefCell::new(p2_non_const_conversion_function_Gauge {
            value: 20_i64,
        }));
    let mut converted: i64 =
        ({ p2_non_const_conversion_function_Gauge::to_i64(gauge.as_pointer()) });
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
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(to_i32, LvalueRef<Const<p2_implicit_conversion_function_Ratio >>, i32 )]
#[byte_size(8)]
pub struct p2_implicit_conversion_function_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl p2_implicit_conversion_function_Ratio {
    pub fn to_i32(this: Ptr<Self>) -> i32 {
        return (this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator));
    }
}
impl Cpp17EqualityComparable for p2_implicit_conversion_function_Ratio {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } == {
                ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } == {
            ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
impl WeaklyEqualityComparableWith for p2_implicit_conversion_function_Ratio {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } != {
                ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } != {
            ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
impl LessThanComparable for p2_implicit_conversion_function_Ratio {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
                ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
            ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
impl PartiallyOrderedWith for p2_implicit_conversion_function_Ratio {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
                ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
            ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } > {
                ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } > {
            ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } <= {
                ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } <= {
            ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } >= {
                ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p2_implicit_conversion_function_Ratio::to_i32((__lhs).clone()) }) } >= {
            ({ p2_implicit_conversion_function_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
pub fn test_1() {
    let ratio: Value<p2_implicit_conversion_function_Ratio> =
        Rc::new(RefCell::new(p2_implicit_conversion_function_Ratio {
            numerator: 9,
            denominator: 3,
        }));
    let mut value: i32 = ({ p2_implicit_conversion_function_Ratio::to_i32(ratio.as_pointer()) });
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
        object!(__first, i32, |__this| ConstructibleFrom::construct(
            __this,
            (
                LvalueRef::<Const<p2_implicit_conversion_function_Ratio>>::bind(
                    (*source.borrow()).0.as_pointer()
                ),
            )
        ));
        object!(__second, i64, |__this| ConstructibleFrom::construct(
            __this,
            (
                LvalueRef::<Const<p2_implicit_conversion_function_Ratio>>::bind(
                    (*source.borrow()).1.as_pointer()
                ),
            )
        ));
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
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(to_bool, LvalueRef<Const<p2_explicit_conversion_function_Flag >>, bool , explicit)]
#[byte_size(4)]
pub struct p2_explicit_conversion_function_Flag {
    #[offset(0)]
    pub value: i32,
}
impl p2_explicit_conversion_function_Flag {
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return (this.with(|__s| __s.value) != 0);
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
    assert!(({ p2_explicit_conversion_function_Flag::to_bool(on.as_pointer(),) }));
    assert!(!({ p2_explicit_conversion_function_Flag::to_bool(off.as_pointer(),) }));
    let mut cast: bool = ({ p2_explicit_conversion_function_Flag::to_bool(on.as_pointer()) });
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
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct p1_conversion_function_to_reference_Holder {
    #[offset(0)]
    pub value: i32,
}
impl p1_conversion_function_to_reference_Holder {
    pub fn to_pmuti32(this: Ptr<Self>) -> Ptr<i32> {
        return field_ptr!(this, value);
    }
}
pub fn test_3() {
    let holder: Value<p1_conversion_function_to_reference_Holder> =
        Rc::new(RefCell::new(p1_conversion_function_to_reference_Holder {
            value: 1,
        }));
    let ref_: Ptr<i32> =
        ({ p1_conversion_function_to_reference_Holder::to_pmuti32(holder.as_pointer()) });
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
