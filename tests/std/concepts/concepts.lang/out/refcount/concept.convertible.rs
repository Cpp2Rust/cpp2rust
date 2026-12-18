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
pub struct p1_convertible_to_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_convertible_to_Meters {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_convertible_to_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl p1_convertible_to_Ratio {
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator));
    }
}
operators!(
    p1_convertible_to_Ratio,
    is_equal = |__lhs, __rhs| {
        ({ ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) } == {
            ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) } != {
            ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) } < {
            ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) } > {
            ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) } <= {
            ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) } >= {
            ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }),
            &({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__rhs).clone())) }),
        ))
    },
);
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
    let mut value: i32 = ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind(ratio.as_pointer())) });
    assert!((value == 2));
    object!(
        converted,
        ((Value<p1_convertible_to_Meters>, Value<i32>)),
        |converted| {
            temporary!(__tmp_1: Value<(Value<i32>, Value<p1_convertible_to_Ratio>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_1 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((3))),
                    Rc::new(RefCell::new(
                        (p1_convertible_to_Ratio {
                            numerator: 10,
                            denominator: 5,
                        })
                    ))
                )))
            ),)
            {
                (__tmp_0,) => {
                    {
                        let (__return, (__arg0,)) = (
                            (converted.clone()).with(|__p| __p.0.as_pointer()),
                            ((*__tmp_0.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                        );
                        let __arg0 = __arg0.as_pointer();
                        p1_convertible_to_Meters::constructor_1(__return.clone(), (__arg0.read()));
                    };
                    {
                        let (__return, (__arg0,)) = (
                            (converted.clone()).with(|__p| __p.1.as_pointer()),
                            ((*__tmp_0.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __return.write(
                            ({
                                p1_convertible_to_Ratio::to_i32(LvalueRef::bind((__arg0).clone()))
                            }),
                        );
                    };
                }
            }
        }
    );
    assert!(
        ((({ (*converted.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.value)
            == 3)
            && ((({ (*converted.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 2))
    );
}
pub fn test_2() {
    let source: Value<(Value<i32>, Value<i16>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((2 as i16))),
    )));
    object!(converted, ((Value<i64>, Value<i32>)), |converted| {
        {
            let (__return, (__arg0,)) = (
                (converted.clone()).with(|__p| __p.0.as_pointer()),
                ((*source.borrow()).0.as_pointer().bind_lvalue(),),
            );
            let __arg0 = __arg0.as_pointer();
            __return.write(((__arg0.read()) as i64));
        };
        {
            let (__return, (__arg0,)) = (
                (converted.clone()).with(|__p| __p.1.as_pointer()),
                ((*source.borrow()).1.as_pointer().bind_lvalue(),),
            );
            let __arg0 = __arg0.as_pointer();
            __return.write(((__arg0.read()) as i32));
        };
    });
    assert!(
        (((({ (*converted.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 1_i64)
            && ((({ (*converted.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 2))
    );
    object!(flags, ((Value<bool>, Value<f64>)), |flags| {
        temporary!(__tmp_3: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_3 = Rc::new(RefCell::new((
                Rc::new(RefCell::new((3))),
                Rc::new(RefCell::new((4)))
            )))
        ),)
        {
            (__tmp_2,) => {
                {
                    let (__return, (__arg0,)) = (
                        (flags.clone()).with(|__p| __p.0.as_pointer()),
                        ((*__tmp_2.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) != 0));
                };
                {
                    let (__return, (__arg0,)) = (
                        (flags.clone()).with(|__p| __p.1.as_pointer()),
                        ((*__tmp_2.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as f64));
                };
            }
        }
    });
    assert!(
        ((({ (*flags.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            && ((({ (*flags.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 4_f64))
    );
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
