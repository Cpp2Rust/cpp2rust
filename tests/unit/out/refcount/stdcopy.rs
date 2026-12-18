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
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl Degrees {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct Tally {
    #[offset(0)]
    pub seen: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Tally {
    pub fn operator_assign_1(this: LvalueRef<Self>, c: LvalueRef<Counter>) -> LvalueRef<Tally> {
        let this = this.as_pointer();
        let c = c.as_pointer();
        let __rhs = field!(c, hits).with_mut(|__v| __v.postfix_inc());
        field!(this, seen).write(__rhs);
        field!(this, mutated).write(true);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        c: LvalueRef<Const<Counter>>,
    ) -> LvalueRef<Tally> {
        let this = this.as_pointer();
        let c = c.as_pointer();
        field!(this, seen).write(c.with(|__s| __s.hits));
        field!(this, mutated).write(false);
        return LvalueRef::bind((this).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Tally {
    fn default() -> Self {
        {
            Tally {
                seen: 0,
                mutated: false,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let input: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let output: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<Ptr<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_0 = Rc::new(RefCell::new(input.decay()))))
                    .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_1 = Rc::new(RefCell::new(input.decay().offset((3) as isize)))
                ))
                .bind_parameter_object();
                let __out = (temporary!(__tmp_2 = Rc::new(RefCell::new(output.decay()))))
                    .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __lhs.write((__arg0.read()));
                    };
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (__v.as_pointer()),
                    __out.as_pointer().bind_rvalue(),
                );
            };
        }
    };
    object!(widened, (CxxVector<i64>), |widened| {
        Constructor::constructor(
            (widened.clone()),
            (
                (3_usize),
                ((Rc::new(RefCell::new(0_i64))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_3: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_3 = Rc::new(RefCell::new(input.decay()))))
                    .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_4 = Rc::new(RefCell::new(input.decay().offset((3) as isize)))
                ))
                .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_5,
                    (__tmp_5.as_pointer())
                        .write(CxxVector::begin((widened.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __lhs.write(((__arg0.read()) as i64));
                    };
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (__v.as_pointer()),
                    __out.as_pointer().bind_rvalue(),
                );
            };
        }
    };
    assert!(
        ((((CxxVector::element((widened.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_i64)
            && (((CxxVector::element((widened.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 3_i64))
    );
    object!(constructed, (CxxVector<Degrees>), |constructed| {
        temporary!(__tmp_6: Value<Degrees > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (constructed.clone()),
            (
                (3_usize),
                (temporary!(__tmp_6, Degrees::constructor_1(__tmp_6.as_pointer(), 0)))
                    .bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_7: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<Degrees> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Degrees>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_7 = Rc::new(RefCell::new(input.decay()))))
                    .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_8 = Rc::new(RefCell::new(input.decay().offset((3) as isize)))
                ))
                .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_9,
                    (__tmp_9.as_pointer())
                        .write(CxxVector::begin((constructed.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                        );
                        let __arg0 = __arg0.as_pointer();
                        let __rhs = {
                            let __v: Value<Degrees> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Degrees::constructor_1(__v.as_pointer(), (__arg0.read()));
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                        __lhs.write(__rhs);
                    };
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (__v.as_pointer()),
                    __out.as_pointer().bind_rvalue(),
                );
            };
        }
    };
    assert!(
        (((CxxVector::element((constructed.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.value)
            == 1)
            && ((CxxVector::element((constructed.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.value)
                == 3))
    );
    let wide: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::<[_]>::from([7_i64, 8_i64])));
    object!(floating, (CxxVector<f64>), |floating| {
        Constructor::constructor(
            (floating.clone()),
            (
                (2_usize),
                ((Rc::new(RefCell::new(0_f64))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_10: Value<Ptr< i64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<Ptr< i64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<f64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_10 = Rc::new(RefCell::new(wide.decay()))))
                    .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_11 = Rc::new(RefCell::new(wide.decay().offset((2) as isize)))
                ))
                .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_12,
                    (__tmp_12.as_pointer())
                        .write(CxxVector::begin((floating.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __lhs.write(((__arg0.read()) as f64));
                    };
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (__v.as_pointer()),
                    __out.as_pointer().bind_rvalue(),
                );
            };
        }
    };
    assert!(
        (((CxxVector::element((floating.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 8_f64)
    );
    let counters: Value<Box<[Counter]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Counter { hits: 1 },
        Counter { hits: 2 },
    ])));
    object!(tallies, (CxxVector<Tally>), |tallies| {
        Constructor::constructor((tallies.clone()), ((2_usize),))
    });
    {
        temporary!(__tmp_13: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<Tally> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Tally>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_13 = Rc::new(RefCell::new(counters.decay()))))
                    .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_14 = Rc::new(RefCell::new(counters.decay().offset((2) as isize)))
                ))
                .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_15,
                    (__tmp_15.as_pointer())
                        .write(CxxVector::begin((tallies.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                        );
                        let __arg0 = __arg0.as_pointer();
                        Tally::operator_assign_1(
                            LvalueRef::bind((__lhs).clone()),
                            LvalueRef::bind((__arg0).clone()),
                        );
                    };
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (__v.as_pointer()),
                    __out.as_pointer().bind_rvalue(),
                );
            };
        }
    };
    assert!(
        ((((CxxVector::element((tallies.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.mutated))
            && ((CxxVector::element((tallies.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.seen)
                == 2))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    let mut const_counters: Ptr<Counter> = counters.decay();
    {
        temporary!(__tmp_16: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<Tally> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Tally>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first =
                    (temporary!(__tmp_16 = Rc::new(RefCell::new((const_counters).clone()))))
                        .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_17 = Rc::new(RefCell::new(const_counters.offset((2) as isize)))
                ))
                .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_18,
                    (__tmp_18.as_pointer())
                        .write(CxxVector::begin((tallies.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                        );
                        let __arg0 = __arg0.as_pointer();
                        Tally::operator_assign_2(
                            LvalueRef::bind((__lhs).clone()),
                            LvalueRef::bind((__arg0).clone()),
                        );
                    };
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (__v.as_pointer()),
                    __out.as_pointer().bind_rvalue(),
                );
            };
        }
    };
    assert!(
        (((!((CxxVector::element((tallies.as_pointer()).bind_lvalue(), (0_usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.mutated)))
            && ((CxxVector::element((tallies.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.seen)
                == 3))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
