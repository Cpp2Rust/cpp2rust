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
#[byte_size(4)]
pub struct Lt {
    #[offset(0)]
    pub v: i32,
}
impl Lt {
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<Lt>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Eq {
    #[offset(0)]
    pub v: i32,
}
impl Eq {
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Cmp {
    #[offset(0)]
    pub v: i32,
}
impl Cmp {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Cmp>) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.v)),
            &(o.with(|__s| __s.v)),
        ));
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Free {
    #[offset(0)]
    pub v: i32,
}
pub fn operator_lt_0(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_eq_1(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Wrapped_int_ {
    #[offset(0)]
    pub v: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!((w.v == 2));
    object!(lts, (CxxVector<Lt>), |lts| Constructor::constructor(
        (lts.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Lt { v: 3 },
                Lt { v: 1 },
                Lt { v: 2 },
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<Lt> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<Lt> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(CxxVector::begin((lts.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(CxxVector::end((lts.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Lt> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                ({
                    let __r: Value<
                        <RandomAccessIterator<Lt> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((lts.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((lts.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v)
                == 2))
            && (CxxVector::element((lts.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.v)
                == 3)
    );
    object!(eqs, (CxxVector<Eq>), |eqs| Constructor::constructor(
        (eqs.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Eq { v: 1 },
                Eq { v: 2 },
                Eq { v: 3 },
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let two: Value<Eq> = Rc::new(RefCell::new(Eq { v: 2 }));
    let nine: Value<Eq> = Rc::new(RefCell::new(Eq { v: 9 }));
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<Eq>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_2, {let __it = (temporary!(__tmp_3, (__tmp_3.as_pointer()).write(CxxVector::begin((eqs .as_pointer() ).bind_lvalue())) )).bind_parameter_object(); let __last = (temporary!(__tmp_4, (__tmp_4.as_pointer()).write(CxxVector::end((eqs .as_pointer() ).bind_lvalue())) )).bind_parameter_object(); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<Eq  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<Eq>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, two .as_pointer() .clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<Eq>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_2.as_pointer()), __it.as_pointer().bind_rvalue());} )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . v ) == 2 ) )
    };
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_5, {
                let __it = (temporary!(
                    __tmp_6,
                    (__tmp_6.as_pointer())
                        .write(CxxVector::begin((eqs.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_7,
                    (__tmp_7.as_pointer()).write(CxxVector::end((eqs.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !<Eq as Cpp17EqualityComparable<_, _>>::is_equal(
                    {
                        let __r: Value<
                            <RandomAccessIterator<Eq> as Indirection>::IndirectionResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            __it.as_pointer().bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__r).ok().unwrap().into_inner()
                    },
                    nine.as_pointer().clone().bind_lvalue_const(),
                ) {
                    let __r: Value<
                        <RandomAccessIterator<Eq> as PrefixIncrement>::PrefixIncrementResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PrefixIncrement::prefix_increment(
                        __r.as_pointer(),
                        __it.as_pointer().bind_lvalue(),
                    );
                }
                MoveConstructible::move_constructor(
                    (__tmp_5.as_pointer()),
                    __it.as_pointer().bind_rvalue(),
                );
            }))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_8,
                (__tmp_8.as_pointer()).write(CxxVector::end((eqs.as_pointer()).bind_lvalue()))
            ))
            .bind_lvalue_const()
        ))
    };
    object!(cmps, (CxxVector<Cmp>), |cmps| Constructor::constructor(
        (cmps.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Cmp { v: 3 },
                Cmp { v: 1 },
                Cmp { v: 2 },
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_9,
                (__tmp_9.as_pointer()).write(CxxVector::begin((cmps.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_10,
                (__tmp_10.as_pointer()).write(CxxVector::end((cmps.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Cmp> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                ({
                    let __r: Value<
                        <RandomAccessIterator<Cmp> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (CxxVector::element((cmps.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((cmps.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.v)
                == 3)
    );
    let three: Value<Cmp> = Rc::new(RefCell::new(Cmp { v: 3 }));
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<Cmp>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_11, {let __it = (temporary!(__tmp_12, (__tmp_12.as_pointer()).write(CxxVector::begin((cmps .as_pointer() ).bind_lvalue())) )).bind_parameter_object(); let __last = (temporary!(__tmp_13, (__tmp_13.as_pointer()).write(CxxVector::end((cmps .as_pointer() ).bind_lvalue())) )).bind_parameter_object(); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<Cmp  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<Cmp>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, three .as_pointer() .clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<Cmp>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_11.as_pointer()), __it.as_pointer().bind_rvalue());} )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . v ) == 3 ) )
    };
    object!(frees, (CxxVector<Free>), |frees| Constructor::constructor(
        (frees.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Free { v: 2 },
                Free { v: 1 },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_14,
                (__tmp_14.as_pointer()).write(CxxVector::begin((frees.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_15,
                (__tmp_15.as_pointer()).write(CxxVector::end((frees.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Free> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                ({
                    let __r: Value<
                        <RandomAccessIterator<Free> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (CxxVector::element((frees.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
    );
    let ftwo: Value<Free> = Rc::new(RefCell::new(Free { v: 2 }));
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<Free>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_16, {let __it = (temporary!(__tmp_17, (__tmp_17.as_pointer()).write(CxxVector::begin((frees .as_pointer() ).bind_lvalue())) )).bind_parameter_object(); let __last = (temporary!(__tmp_18, (__tmp_18.as_pointer()).write(CxxVector::end((frees .as_pointer() ).bind_lvalue())) )).bind_parameter_object(); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<Free  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<Free>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, ftwo .as_pointer() .clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<Free>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_16.as_pointer()), __it.as_pointer().bind_rvalue());} )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . v ) == 2 ) )
    };
    let m: Value<Map<Lt, (Value<Lt>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_20: Value<Lt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_20 = Rc::new(RefCell::new(Lt { v: 2 }))),) {
            (__tmp_19,) => ({ (*m.borrow_mut()).subscript_move(__tmp_19, || 0_i32) }),
        }
        .write(20)
    };
    {
        temporary!(__tmp_22: Value<Lt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_22 = Rc::new(RefCell::new(Lt { v: 1 }))),) {
            (__tmp_21,) => ({ (*m.borrow_mut()).subscript_move(__tmp_21, || 0_i32) }),
        }
        .write(10)
    };
    {
        temporary!(__tmp_23: Value<BidirectionalIterator<(Value<Lt>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( (*( * {let __r: Value<<BidirectionalIterator<(Value<Lt>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_23, (__tmp_23.as_pointer()).write(m .as_pointer() .with(|__m: &Map<Lt , (Value<Lt >, Value<i32 >)>| __m.begin())) )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .upgrade().deref() ) .1.borrow()) == 10 ) )
    };
    assert!(
        ((match ((Rc::new(RefCell::new(Lt { v: 2 }))).as_pointer(),) {
            (__tmp_24,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_24, || 0_i32) })
            }
        }
        .read())
            == 20)
    );
    return 0;
}
impl LessThanComparable<Lt, LvalueRef<Const<Lt>>, LvalueRef<Const<Lt>>> for Lt {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Lt>>, b: LvalueRef<Const<Lt>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ Lt::operator_lt((a).clone(), (b).clone()) }));
    }
    fn is_less(a: LvalueRef<Const<Lt>>, b: LvalueRef<Const<Lt>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_25: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_25 = Rc::new(RefCell::new(
                            ({ Lt::operator_lt((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_25.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl Cpp17EqualityComparable<Eq, LvalueRef<Eq>, LvalueRef<Const<Eq>>> for Eq {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Eq>, b: LvalueRef<Const<Eq>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ Eq::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(a: LvalueRef<Eq>, b: LvalueRef<Const<Eq>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_26: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_26 = Rc::new(RefCell::new(
                            ({ Eq::operator_eq((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_26.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl LessThanComparable<Cmp, LvalueRef<Const<Cmp>>, LvalueRef<Const<Cmp>>> for Cmp {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Cmp>>, b: LvalueRef<Const<Cmp>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Cmp::operator_cmp((a).clone(), (b).clone()) }),
        ));
    }
    fn is_less(a: LvalueRef<Const<Cmp>>, b: LvalueRef<Const<Cmp>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_27: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_27 = Rc::new(RefCell::new(libcc2rs::is_lt(
                            ({ Cmp::operator_cmp((a).clone(), (b).clone(),) })
                        )))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_27.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl Cpp17EqualityComparable<Cmp, LvalueRef<Cmp>, LvalueRef<Const<Cmp>>> for Cmp {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Cmp>, b: LvalueRef<Const<Cmp>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ Cmp::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(a: LvalueRef<Cmp>, b: LvalueRef<Const<Cmp>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_28: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_28 = Rc::new(RefCell::new(
                            ({ Cmp::operator_eq((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_28.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl LessThanComparable<Free, LvalueRef<Const<Free>>, LvalueRef<Const<Free>>> for Free {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_lt_0((a).clone(), (b).clone()) }));
    }
    fn is_less(a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_29: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_29 =
                            Rc::new(RefCell::new(({ operator_lt_0((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_29.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl Cpp17EqualityComparable<Free, LvalueRef<Free>, LvalueRef<Const<Free>>> for Free {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Free>, b: LvalueRef<Const<Free>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_eq_1((a).clone(), (b).clone()) }));
    }
    fn is_equal(a: LvalueRef<Free>, b: LvalueRef<Const<Free>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_30: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_30 =
                            Rc::new(RefCell::new(({ operator_eq_1((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_30.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {}
