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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p2_non_const_conversion_function_Gauge {
    #[offset(0)]
    pub value: i64,
}
impl p2_non_const_conversion_function_Gauge {
    pub fn to_i64(this: LvalueRef<p2_non_const_conversion_function_Gauge>) -> i64 {
        let this = this.as_pointer();
        return field!(this, value).with_mut(|__v| __v.prefix_inc().clone());
    }
}
pub fn test_0() {
    let gauge: Value<p2_non_const_conversion_function_Gauge> =
        Rc::new(RefCell::new(p2_non_const_conversion_function_Gauge {
            value: 20_i64,
        }));
    let mut converted: i64 =
        ({ p2_non_const_conversion_function_Gauge::to_i64(LvalueRef::bind(gauge.as_pointer())) });
    assert!((converted == 21_i64));
    assert!(({ (*gauge.borrow()).value } == 21_i64));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p2_implicit_conversion_function_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl p2_implicit_conversion_function_Ratio {
    pub fn to_i32(this: LvalueRef<Const<p2_implicit_conversion_function_Ratio>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator));
    }
}
operators!(
    p2_implicit_conversion_function_Ratio,
    is_equal = |__lhs, __rhs| {
        ({ ({ p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) }
            == {
                ({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__rhs).clone()))
                })
            })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) }
            != {
                ({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__rhs).clone()))
                })
            })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) }
            < {
                ({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__rhs).clone()))
                })
            })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) }
            > {
                ({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__rhs).clone()))
                })
            })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) }
            <= {
                ({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__rhs).clone()))
                })
            })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__lhs).clone())) }) }
            >= {
                ({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__rhs).clone()))
                })
            })
    },
);
pub fn test_1() {
    let ratio: Value<p2_implicit_conversion_function_Ratio> =
        Rc::new(RefCell::new(p2_implicit_conversion_function_Ratio {
            numerator: 9,
            denominator: 3,
        }));
    let mut value: i32 =
        ({ p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind(ratio.as_pointer())) });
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
    object!(converted, ((Value<i32>, Value<i64>)), |converted| {
        {
            let (__return, (__arg0,)) = (
                (converted.clone()).with(|__p| __p.0.as_pointer()),
                ((*source.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            let __arg0 = __arg0.as_pointer();
            __return.write(
                ({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__arg0).clone()))
                }),
            );
        };
        {
            let (__return, (__arg0,)) = (
                (converted.clone()).with(|__p| __p.1.as_pointer()),
                ((*source.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
            let __arg0 = __arg0.as_pointer();
            __return.write(
                (({
                    p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind((__arg0).clone()))
                }) as i64),
            );
        };
    });
    assert!(
        ({
            ((*(*converted.borrow()).0.borrow()) == 4)
                && ((*(*converted.borrow()).1.borrow()) == 2_i64)
        })
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_explicit_conversion_function_Flag {
    #[offset(0)]
    pub value: i32,
}
impl p2_explicit_conversion_function_Flag {
    pub fn to_bool(this: LvalueRef<Const<p2_explicit_conversion_function_Flag>>) -> bool {
        let this = this.as_pointer();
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
    assert!(({ p2_explicit_conversion_function_Flag::to_bool(LvalueRef::bind(on.as_pointer()),) }));
    assert!(
        !({ p2_explicit_conversion_function_Flag::to_bool(LvalueRef::bind(off.as_pointer()),) })
    );
    let mut cast: bool =
        ({ p2_explicit_conversion_function_Flag::to_bool(LvalueRef::bind(on.as_pointer())) });
    assert!(cast);
}
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p2_conversion_function_to_class_Celsius >>)]
#[byte_size(4)]
pub struct p2_conversion_function_to_class_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl p2_conversion_function_to_class_Celsius {
    pub fn constructor_1(this: Ptr<Self>, mut d: i32) {
        field!(this, degrees).write(d);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p2_conversion_function_to_class_Celsius>>,
    ) {
        let other = other.as_pointer();
        field!(this, degrees).write((other.with(|__s| __s.degrees) + 100));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_conversion_function_to_class_Kelvin {
    #[offset(0)]
    pub degrees: i32,
}
impl p2_conversion_function_to_class_Kelvin {
    pub fn to_p2_conversion_function_to_class_Celsius(
        this: LvalueRef<Const<p2_conversion_function_to_class_Kelvin>>,
        __return: Ptr<p2_conversion_function_to_class_Celsius>,
    ) {
        let this = this.as_pointer();
        p2_conversion_function_to_class_Celsius::constructor_1(
            __return.clone(),
            (this.with(|__s| __s.degrees) - 273),
        );
        return;
    }
}
pub fn test_3() {
    let kelvin: Value<p2_conversion_function_to_class_Kelvin> =
        Rc::new(RefCell::new(p2_conversion_function_to_class_Kelvin {
            degrees: 300,
        }));
    object!(
        celsius,
        (p2_conversion_function_to_class_Celsius),
        |celsius| ({
            p2_conversion_function_to_class_Kelvin::to_p2_conversion_function_to_class_Celsius(
                LvalueRef::bind(kelvin.as_pointer()),
                celsius.clone(),
            )
        })
    );
    assert!(({ (*celsius.borrow()).degrees } == 27));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_conversion_function_to_reference_Holder {
    #[offset(0)]
    pub value: i32,
}
impl p1_conversion_function_to_reference_Holder {
    pub fn to_pmuti32(
        this: LvalueRef<p1_conversion_function_to_reference_Holder>,
    ) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, value));
    }
}
pub fn test_4() {
    let holder: Value<p1_conversion_function_to_reference_Holder> =
        Rc::new(RefCell::new(p1_conversion_function_to_reference_Holder {
            value: 1,
        }));
    let ref_: Ptr<i32> = ({
        p1_conversion_function_to_reference_Holder::to_pmuti32(LvalueRef::bind(holder.as_pointer()))
    })
    .as_pointer();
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
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
