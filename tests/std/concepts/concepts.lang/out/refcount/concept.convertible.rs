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
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p1_convertible_to_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_convertible_to_Meters {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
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
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, i32)]
#[byte_size(4)]
pub struct p1_convertible_to_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl p1_convertible_to_Celsius {
    pub fn constructor_1(this: Ptr<Self>, mut d: i32) {
        field!(this, degrees).write(d);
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
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(to_i32, LvalueRef<Const<p1_convertible_to_Ratio >>, i32 )]
#[byte_size(8)]
pub struct p1_convertible_to_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl p1_convertible_to_Ratio {
    pub fn to_i32(this: Ptr<Self>) -> i32 {
        return (this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator));
    }
}
impl Cpp17EqualityComparable for p1_convertible_to_Ratio {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } == {
                ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } == {
            ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
impl WeaklyEqualityComparableWith for p1_convertible_to_Ratio {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } != {
                ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } != {
            ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
impl LessThanComparable for p1_convertible_to_Ratio {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } < {
                ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } < {
            ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
impl PartiallyOrderedWith for p1_convertible_to_Ratio {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } < {
                ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } < {
            ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } > {
                ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } > {
            ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } <= {
                ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } <= {
            ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } >= {
                ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }) } >= {
            ({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) })
        });
    }
}
impl ThreeWayComparable for p1_convertible_to_Ratio {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
        __rhs: LvalueRef<Const<p1_convertible_to_Ratio>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({ p1_convertible_to_Ratio::to_i32((__lhs).clone()) }),
            &({ p1_convertible_to_Ratio::to_i32((__rhs).clone()) }),
        ));
    }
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
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p1_convertible_to_Meters::constructor_1(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    assert!((meters.value == 7));
    let ratio: Value<p1_convertible_to_Ratio> = Rc::new(RefCell::new(p1_convertible_to_Ratio {
        numerator: 8,
        denominator: 4,
    }));
    let mut value: i32 = ({ p1_convertible_to_Ratio::to_i32(ratio.as_pointer()) });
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
                object!(__first, p1_convertible_to_Meters, |__this| {
                    ConstructibleFrom::construct(
                        __this,
                        (RvalueRef::<i32>::bind(
                            (*__tmp_0.upgrade().deref()).0.as_pointer(),
                        ),),
                    )
                });
                object!(__second, i32, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<p1_convertible_to_Ratio>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer()
                    ),)
                ));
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
        object!(__first, i64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<i32>::bind((*source.borrow()).0.as_pointer()),)
        ));
        object!(__second, i32, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<i16>::bind((*source.borrow()).1.as_pointer()),)
        ));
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
                object!(__first, bool, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<i32>::bind(
                        (*__tmp_1.upgrade().deref()).0.as_pointer()
                    ),)
                ));
                object!(__second, f64, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<i32>::bind(
                        (*__tmp_1.upgrade().deref()).1.as_pointer()
                    ),)
                ));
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
