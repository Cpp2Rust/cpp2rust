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
pub struct table28_equal_operator_Ticket {
    #[offset(0)]
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<table28_equal_operator_Ticket>) -> bool {
        return ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) });
    }
}
pub fn test_0() {
    object!(
        tickets,
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| Constructor::constructor(
            (tickets.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ]))))
                .decay(),
                5
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_2: Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_0, match (temporary!(__tmp_2 = Rc::new(RefCell::new(table28_equal_operator_Ticket { number : 7 , } ))),) { (__tmp_1,) => { {let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind_lvalue()) )); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, (__tmp_1 ).clone().clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_0.as_pointer()), __it.as_pointer().bind_rvalue());} } } )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . number ) == 7 ) )
    };
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal((temporary!(__tmp_3, match ((Rc::new(RefCell::new(table28_equal_operator_Ticket { number : 5 , } ))).as_pointer(),) { (__tmp_4,) => { {let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind_lvalue()) )); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, (__tmp_4 ).clone().clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_3.as_pointer()), __it.as_pointer().bind_rvalue());} } } )).bind_lvalue_const(), ((Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind_lvalue()) ))).as_pointer()).bind_lvalue_const()) )
    };
    object!(
        last,
        (RandomAccessIterator<table28_equal_operator_Ticket>),
        |last| {
            let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(
                RefCell::new(CxxVector::begin((tickets.as_pointer()).bind_lvalue())),
            );
            let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(
                RefCell::new(CxxVector::end((tickets.as_pointer()).bind_lvalue())),
            );
            if Cpp17EqualityComparable::is_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                MoveConstructible::move_constructor(
                    (last.clone()),
                    __last.as_pointer().bind_rvalue(),
                );
            } else {
                object!(
                    __write,
                    RandomAccessIterator<table28_equal_operator_Ticket>,
                    |__this| CopyConstructible::copy_constructor(
                        __this,
                        __it.as_pointer().bind_lvalue_const()
                    )
                );
                let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PrefixIncrement::prefix_increment(
                    __r.as_pointer(),
                    __it.as_pointer().bind_lvalue(),
                );
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    if !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<_, _, _>>::is_equal({ let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __write.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, { let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __it.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }) { let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment( __r.as_pointer(), __write.as_pointer().bind_lvalue(), ); <table28_equal_operator_Ticket  as AssignableFrom<_>>::assign_from({ let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __write.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, { let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __it.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }); }
                    let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PrefixIncrement::prefix_increment(
                        __r.as_pointer(),
                        __it.as_pointer().bind_lvalue(),
                    );
                }
                let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PrefixIncrement::prefix_increment(
                    __r.as_pointer(),
                    __write.as_pointer().bind_lvalue(),
                );
                MoveConstructible::move_constructor(
                    (last.clone()),
                    __write.as_pointer().bind_rvalue(),
                );
            }
        }
    );
    assert!(
        ((CxxVector::element((tickets.as_pointer()).bind_lvalue(), 0_usize)
            .with(|__s| __s.number)
            == 4)
            && (CxxVector::element((tickets.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.number)
                == 7))
            && (CxxVector::element((tickets.as_pointer()).bind_lvalue(), 2_usize)
                .with(|__s| __s.number)
                == 9)
    );
    {
        let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), (last.as_pointer()).bind_lvalue());
        Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()
    };
    assert!(NotEqualComparable::is_not_equal(
        (last.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(CxxVector::end(
            (tickets.as_pointer()).bind_lvalue()
        ))))
        .as_pointer())
        .bind_lvalue_const()
    ));
    {
        let __r: Value<<RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), (last.as_pointer()).bind_lvalue());
        Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (last.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(CxxVector::end(
            (tickets.as_pointer()).bind_lvalue()
        ))))
        .as_pointer())
        .bind_lvalue_const()
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table28_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return this.with(|__s| __s.value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table28_result_convertible_to_bool_Ticket {
    #[offset(0)]
    pub number: i32,
}
impl table28_result_convertible_to_bool_Ticket {
    pub fn operator_eq(
        this: Ptr<Self>,
        other: Ptr<table28_result_convertible_to_bool_Ticket>,
    ) -> table28_result_convertible_to_bool_Truth {
        return table28_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) }),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table28_result_convertible_to_bool_Badge {
    #[offset(0)]
    pub id: i32,
}
impl table28_result_convertible_to_bool_Badge {
    pub fn operator_eq(
        this: Ptr<Self>,
        other: Ptr<i32>,
    ) -> table28_result_convertible_to_bool_Truth {
        return table28_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.id) } == { (other.read()) }),
        };
    }
}
pub fn test_1() {
    object!(
        tickets,
        (CxxVector<table28_result_convertible_to_bool_Ticket>),
        |tickets| Constructor::constructor(
            (tickets.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_7: Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_5, match (temporary!(__tmp_7 = Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket { number : 9 , } ))),) { (__tmp_6,) => { {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind_lvalue()) )); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, (__tmp_6 ).clone().clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_5.as_pointer()), __it.as_pointer().bind_rvalue());} } } )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . number ) == 9 ) )
    };
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal((temporary!(__tmp_8, match ((Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket { number : 5 , } ))).as_pointer(),) { (__tmp_9,) => { {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind_lvalue()) )); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, (__tmp_9 ).clone().clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_8.as_pointer()), __it.as_pointer().bind_rvalue());} } } )).bind_lvalue_const(), ((Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind_lvalue()) ))).as_pointer()).bind_lvalue_const()) )
    };
    object!(
        badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| Constructor::constructor(
            (badges.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_10, match (temporary!(__tmp_12 = Rc::new(RefCell::new(2 ))),) { (__tmp_11,) => { {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(CxxVector::begin((badges .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(CxxVector::end((badges .as_pointer() ).bind_lvalue()) )); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, (__tmp_11 ).clone().clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_10.as_pointer()), __it.as_pointer().bind_rvalue());} } } )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . id ) == 2 ) )
    };
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal((temporary!(__tmp_13, match ((Rc::new(RefCell::new(8 ))).as_pointer(),) { (__tmp_14,) => { {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(CxxVector::begin((badges .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(CxxVector::end((badges .as_pointer() ).bind_lvalue()) )); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparable<_, _>>::is_equal({ let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, (__tmp_14 ).clone().clone().bind_lvalue_const()) { let __r: Value<<RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } MoveConstructible::move_constructor((__tmp_13.as_pointer()), __it.as_pointer().bind_rvalue());} } } )).bind_lvalue_const(), ((Rc::new(RefCell::new(CxxVector::end((badges .as_pointer() ).bind_lvalue()) ))).as_pointer()).bind_lvalue_const()) )
    };
}
thread_local!(
    pub static less_calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct table29_member_operator_Version {
    #[offset(0)]
    pub major: i32,
    #[offset(4)]
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub fn operator_lt(this: Ptr<Self>, other: Ptr<table29_member_operator_Version>) -> bool {
        (*less_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.major) } < { other.with(|__s| __s.major) })
            || (({ this.with(|__s| __s.major) } == { other.with(|__s| __s.major) })
                && ({ this.with(|__s| __s.minor) } < { other.with(|__s| __s.minor) }));
    }
}
pub fn test_3() {
    let old_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 1,
            minor: 4,
        }));
    let new_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 2,
            minor: 0,
        }));
    assert!(
        (if LessThanComparable::is_less(
            old_version.as_pointer().clone().bind_lvalue_const(),
            new_version.as_pointer().clone().bind_lvalue_const(),
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 2)
    );
    assert!(
        (if LessThanComparable::is_less(
            new_version.as_pointer().clone().bind_lvalue_const(),
            old_version.as_pointer().clone().bind_lvalue_const(),
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 1)
    );
    assert!((less_calls_2.with(|rc| *rc.borrow()) == 2));
    object!(
        versions,
        (CxxVector<table29_member_operator_Version>),
        |versions| Constructor::constructor(
            (versions.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        let __first: Value<RandomAccessIterator<table29_member_operator_Version>> = Rc::new(
            RefCell::new(CxxVector::begin((versions.as_pointer()).bind_lvalue())),
        );
        let __last: Value<RandomAccessIterator<table29_member_operator_Version>> = Rc::new(
            RefCell::new(CxxVector::end((versions.as_pointer()).bind_lvalue())),
        );
        let __distance: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __distance.as_pointer(),
            __last.as_pointer().bind_lvalue_const(),
            __first.as_pointer().bind_lvalue_const(),
        );
        let __n: isize = __distance.as_pointer().read();
        let __at = |__i: isize| -> Ptr<table29_member_operator_Version> {
            let __index: Value<isize> = Rc::new(RefCell::new(__i));
            ({
                let __r: Value<
                    <RandomAccessIterator<table29_member_operator_Version> as Subscripting<
                        isize,
                    >>::SubscriptingResult,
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
    };
    assert!(
        (CxxVector::element((versions.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.major)
            == 1)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), 0_usize)
                .with(|__s| __s.minor)
                == 9)
    );
    assert!(
        (CxxVector::element((versions.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.major)
            == 2)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.minor)
                == 0)
    );
    assert!(
        (CxxVector::element((versions.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.major)
            == 2)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), 2_usize)
                .with(|__s| __s.minor)
                == 1)
    );
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<table29_member_operator_Version>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_15, {let __it: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(CxxVector::begin((versions .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(CxxVector::end((versions .as_pointer() ).bind_lvalue()) )); object!(__best, RandomAccessIterator<table29_member_operator_Version> , |__this| CopyConstructible::copy_constructor( __this, __it.as_pointer().bind_lvalue_const() )); if NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { let __r: Value<<RandomAccessIterator<table29_member_operator_Version>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if <table29_member_operator_Version  as LessThanComparable<_, _, _>>::is_less({ let __r: Value<<RandomAccessIterator<table29_member_operator_Version>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __best.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, { let __r: Value<<RandomAccessIterator<table29_member_operator_Version>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __it.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }) { CopyAssignable::copy_assign( __best.as_pointer(), __it.as_pointer().bind_lvalue_const(), ); } let __r: Value<<RandomAccessIterator<table29_member_operator_Version>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } } MoveConstructible::move_constructor((__tmp_15.as_pointer()), __best.as_pointer().bind_rvalue());} )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . minor ) == 1 ) )
    };
    let downloads: Value<
        Map<table29_member_operator_Version, (Value<table29_member_operator_Version>, Value<i32>)>,
    > = Rc::new(RefCell::new(Map::new()));
    let _dtor_downloads = std::mem::DropGuard::new(downloads.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    match (new_version.as_pointer(),) {
        (__tmp_16,) => ({ (*downloads.borrow_mut()).subscript(__tmp_16, || 0_i32) }),
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_17,) => ({ (*downloads.borrow_mut()).subscript(__tmp_17, || 0_i32) }),
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_18,) => ({ (*downloads.borrow_mut()).subscript(__tmp_18, || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*downloads.borrow()).len() == 2_usize) }));
    {
        temporary!(__tmp_19: Value<BidirectionalIterator<(Value<table29_member_operator_Version>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( (*( * {let __r: Value<<BidirectionalIterator<(Value<table29_member_operator_Version>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_19 = Rc::new(RefCell::new(downloads .as_pointer() .with(|__m: &Map<table29_member_operator_Version , (Value<table29_member_operator_Version >, Value<i32 >)>| __m.begin()) )))).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .upgrade().deref() ) .1.borrow()) == 3 ) )
    };
    assert!(
        ((match (new_version.as_pointer(),) {
            (__tmp_20,) => {
                ({ (*downloads.borrow_mut()).subscript(__tmp_20, || 0_i32) })
            }
        }
        .read())
            == 8)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Weight {
    #[offset(0)]
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub fn operator_lt(this: Ptr<Self>, mut other: table29_other_operator_shapes_Weight) -> bool {
        return (this.with(|__s| __s.grams) < other.grams);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Height {
    #[offset(0)]
    pub millimeters: i32,
}
pub fn operator_lt_4(
    lhs: Ptr<table29_other_operator_shapes_Height>,
    rhs: Ptr<table29_other_operator_shapes_Height>,
) -> bool {
    return ({ lhs.with(|__s| __s.millimeters) } < { rhs.with(|__s| __s.millimeters) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Depth {
    #[offset(0)]
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<table29_other_operator_shapes_Depth>,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.millimeters)),
            &(other.with(|__s| __s.millimeters)),
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Length {
    #[offset(0)]
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub fn operator_cmp(
        this: Ptr<Self>,
        _a0: Ptr<table29_other_operator_shapes_Length>,
    ) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &(this.with(|__s| __s.meters)),
                    &(_a0.with(|__s| __s.meters)),
                )),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<table29_other_operator_shapes_Length>) -> bool {
        return ({ this.with(|__s| __s.meters) } == { _a0.with(|__s| __s.meters) });
    }
}
pub fn test_5() {
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                grams: 3,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                grams: 5,
            })))
            .as_pointer(),
        ) {
            (__tmp_21, __tmp_22) => {
                if LessThanComparable::is_less(
                    (__tmp_21).clone().clone().bind_lvalue_const(),
                    (__tmp_22).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_22).clone()
                } else {
                    (__tmp_21).clone()
                }
            }
        }
        .with(|__s| __s.grams)
            == 5)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                millimeters: 30,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                millimeters: 50,
            })))
            .as_pointer(),
        ) {
            (__tmp_23, __tmp_24) => {
                if LessThanComparable::is_less(
                    (__tmp_24).clone().clone().bind_lvalue_const(),
                    (__tmp_23).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_24).clone()
                } else {
                    (__tmp_23).clone()
                }
            }
        }
        .with(|__s| __s.millimeters)
            == 30)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                millimeters: 7,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                millimeters: 4,
            })))
            .as_pointer(),
        ) {
            (__tmp_25, __tmp_26) => {
                if LessThanComparable::is_less(
                    (__tmp_25).clone().clone().bind_lvalue_const(),
                    (__tmp_26).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_26).clone()
                } else {
                    (__tmp_25).clone()
                }
            }
        }
        .with(|__s| __s.millimeters)
            == 7)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                meters: 2,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                meters: 9,
            })))
            .as_pointer(),
        ) {
            (__tmp_27, __tmp_28) => {
                if LessThanComparable::is_less(
                    (__tmp_28).clone().clone().bind_lvalue_const(),
                    (__tmp_27).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_28).clone()
                } else {
                    (__tmp_27).clone()
                }
            }
        }
        .with(|__s| __s.meters)
            == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table29_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return this.with(|__s| __s.value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_result_convertible_to_bool_Priority {
    #[offset(0)]
    pub level: i32,
}
impl table29_result_convertible_to_bool_Priority {
    pub fn operator_lt(
        this: Ptr<Self>,
        other: Ptr<table29_result_convertible_to_bool_Priority>,
    ) -> table29_result_convertible_to_bool_Truth {
        return table29_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.level) } < { other.with(|__s| __s.level) }),
        };
    }
}
pub fn test_6() {
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 2,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 6,
            })))
            .as_pointer(),
        ) {
            (__tmp_29, __tmp_30) => {
                if LessThanComparable::is_less(
                    (__tmp_29).clone().clone().bind_lvalue_const(),
                    (__tmp_30).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_30).clone()
                } else {
                    (__tmp_29).clone()
                }
            }
        }
        .with(|__s| __s.level)
            == 6)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 2,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 6,
            })))
            .as_pointer(),
        ) {
            (__tmp_31, __tmp_32) => {
                if LessThanComparable::is_less(
                    (__tmp_32).clone().clone().bind_lvalue_const(),
                    (__tmp_31).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_32).clone()
                } else {
                    (__tmp_31).clone()
                }
            }
        }
        .with(|__s| __s.level)
            == 2)
    );
    object!(
        priorities,
        (CxxVector<table29_result_convertible_to_bool_Priority>),
        |priorities| Constructor::constructor(
            (priorities.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        let __first: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(CxxVector::begin(
                (priorities.as_pointer()).bind_lvalue(),
            )));
        let __last: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(CxxVector::end(
                (priorities.as_pointer()).bind_lvalue(),
            )));
        let __distance: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __distance.as_pointer(),
            __last.as_pointer().bind_lvalue_const(),
            __first.as_pointer().bind_lvalue_const(),
        );
        let __n: isize = __distance.as_pointer().read();
        let __at = |__i: isize| -> Ptr<table29_result_convertible_to_bool_Priority> {
            let __index: Value<isize> = Rc::new(RefCell::new(__i));
            ({ let __r: Value<<RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Subscripting<isize>>::SubscriptingResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Subscripting::subscripting( __r.as_pointer(), __first.as_pointer().bind_lvalue_const(), __index.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }).as_pointer()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
        reorder(__order, __at);
    };
    assert!(
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), 0_usize)
            .with(|__s| __s.level)
            == 1)
    );
    assert!(
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), 1_usize)
            .with(|__s| __s.level)
            == 3)
    );
    assert!(
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), 2_usize)
            .with(|__s| __s.level)
            == 5)
    );
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( {let __r: Value<<RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_33, {let __it: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(CxxVector::begin((priorities .as_pointer() ).bind_lvalue()) )); let __last: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(CxxVector::end((priorities .as_pointer() ).bind_lvalue()) )); object!(__best, RandomAccessIterator<table29_result_convertible_to_bool_Priority> , |__this| CopyConstructible::copy_constructor( __this, __it.as_pointer().bind_lvalue_const() )); if NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { let __r: Value<<RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if <table29_result_convertible_to_bool_Priority  as LessThanComparable<_, _, _>>::is_less({ let __r: Value<<RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __best.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }, { let __r: Value<<RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection( __r.as_pointer(), __it.as_pointer().bind_lvalue_const(), ); Rc::try_unwrap(__r).ok().unwrap().into_inner() }) { CopyAssignable::copy_assign( __best.as_pointer(), __it.as_pointer().bind_lvalue_const(), ); } let __r: Value<<RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue()); } } MoveConstructible::move_constructor((__tmp_33.as_pointer()), __best.as_pointer().bind_rvalue());} )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .with(|__s| __s . level ) == 5 ) )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    #[offset(0)]
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub fn operator_lt(
        this: Ptr<Self>,
        other: Ptr<pairs_spec_p3_members_order_pairs_Rank>,
    ) -> bool {
        return ({ this.with(|__s| __s.value) } < { other.with(|__s| __s.value) });
    }
}
pub fn test_7() {
    let low: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 1 }),
            )),
            Rc::new(RefCell::new(9)),
        )));
    let high: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new(0)),
        )));
    let high_later: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new(5)),
        )));
    assert!(LessThanComparable::is_less(
        (low.as_pointer()).bind_lvalue_const(),
        (high.as_pointer()).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (high.as_pointer()).bind_lvalue_const(),
        (high_later.as_pointer()).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (low.as_pointer()).bind_lvalue_const(),
        (high_later.as_pointer()).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (high.as_pointer()).bind_lvalue_const(),
        (low.as_pointer()).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (high_later.as_pointer()).bind_lvalue_const(),
        (high.as_pointer()).bind_lvalue_const()
    ));
    assert!(
        !(LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (low.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        ({
            ((*(*if LessThanComparable::is_less(
                low.as_pointer().clone().bind_lvalue_const(),
                high.as_pointer().clone().bind_lvalue_const(),
            ) {
                high.as_pointer()
            } else {
                low.as_pointer()
            }
            .upgrade()
            .deref())
            .1
            .borrow())
                == 0)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_3() });
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    return 0;
}
impl
    Cpp17EqualityComparable<
        table28_equal_operator_Ticket,
        LvalueRef<table28_equal_operator_Ticket>,
        LvalueRef<Const<table28_equal_operator_Ticket>>,
    > for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    fn equal(
        __return: Ptr<bool>,
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ table28_equal_operator_Ticket::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_34: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_34 = Rc::new(RefCell::new(
                            ({
                                table28_equal_operator_Ticket::operator_eq((a).clone(), (b).clone())
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_34.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    Cpp17EqualityComparable<
        table28_equal_operator_Ticket,
        LvalueRef<table28_equal_operator_Ticket>,
        LvalueRef<table28_equal_operator_Ticket>,
    > for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    fn equal(
        __return: Ptr<bool>,
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<table28_equal_operator_Ticket>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ table28_equal_operator_Ticket::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<table28_equal_operator_Ticket>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_35: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_35 = Rc::new(RefCell::new(
                            ({
                                table28_equal_operator_Ticket::operator_eq((a).clone(), (b).clone())
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_35.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl AssignableFrom<LvalueRef<table28_equal_operator_Ticket>> for table28_equal_operator_Ticket {
    fn assign_from(
        lhs: LvalueRef<table28_equal_operator_Ticket>,
        rhs: LvalueRef<table28_equal_operator_Ticket>,
    ) -> LvalueRef<table28_equal_operator_Ticket> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind(
            ({
                lhs.write({ (*rhs.upgrade().deref()) });
                lhs
            })
            .clone(),
        )
    }
}
impl
    Cpp17EqualityComparable<
        table28_result_convertible_to_bool_Ticket,
        LvalueRef<table28_result_convertible_to_bool_Ticket>,
        LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    > for table28_result_convertible_to_bool_Ticket
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<table28_result_convertible_to_bool_Truth>,
        a: LvalueRef<table28_result_convertible_to_bool_Ticket>,
        b: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ table28_result_convertible_to_bool_Ticket::operator_eq((a).clone(), (b).clone()) }),
        );
    }
    fn is_equal(
        a: LvalueRef<table28_result_convertible_to_bool_Ticket>,
        b: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_36: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_36 = Rc::new(RefCell::new(
                            ({
                                table28_result_convertible_to_bool_Ticket::operator_eq(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <table28_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_36.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    Cpp17EqualityComparable<
        i32,
        LvalueRef<table28_result_convertible_to_bool_Badge>,
        LvalueRef<Const<i32>>,
    > for table28_result_convertible_to_bool_Badge
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<table28_result_convertible_to_bool_Truth>,
        a: LvalueRef<table28_result_convertible_to_bool_Badge>,
        b: LvalueRef<Const<i32>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ table28_result_convertible_to_bool_Badge::operator_eq((a).clone(), (b).clone()) }),
        );
    }
    fn is_equal(
        a: LvalueRef<table28_result_convertible_to_bool_Badge>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_37: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_37 = Rc::new(RefCell::new(
                            ({
                                table28_result_convertible_to_bool_Badge::operator_eq(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <table28_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_37.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_member_operator_Version,
        LvalueRef<Const<table29_member_operator_Version>>,
        LvalueRef<Const<table29_member_operator_Version>>,
    > for table29_member_operator_Version
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<table29_member_operator_Version>>,
        b: LvalueRef<Const<table29_member_operator_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ table29_member_operator_Version::operator_lt((a).clone(), (b).clone()) }));
    }
    fn is_less(
        a: LvalueRef<Const<table29_member_operator_Version>>,
        b: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_38: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_38 = Rc::new(RefCell::new(
                            ({
                                table29_member_operator_Version::operator_lt(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_38.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_member_operator_Version,
        LvalueRef<table29_member_operator_Version>,
        LvalueRef<table29_member_operator_Version>,
    > for table29_member_operator_Version
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<table29_member_operator_Version>,
        b: LvalueRef<table29_member_operator_Version>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ table29_member_operator_Version::operator_lt((a).clone(), (b).clone()) }));
    }
    fn is_less(
        a: LvalueRef<table29_member_operator_Version>,
        b: LvalueRef<table29_member_operator_Version>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_39: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_39 = Rc::new(RefCell::new(
                            ({
                                table29_member_operator_Version::operator_lt(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_39.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_other_operator_shapes_Weight,
        LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    > for table29_other_operator_shapes_Weight
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({
                table29_other_operator_shapes_Weight::operator_lt((a).clone(), {
                    (*b.upgrade().deref())
                })
            }),
        );
    }
    fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_40: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_40 = Rc::new(RefCell::new(
                            ({
                                table29_other_operator_shapes_Weight::operator_lt((a).clone(), {
                                    (*b.upgrade().deref())
                                })
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_40.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_other_operator_shapes_Height,
        LvalueRef<Const<table29_other_operator_shapes_Height>>,
        LvalueRef<Const<table29_other_operator_shapes_Height>>,
    > for table29_other_operator_shapes_Height
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_lt_4((a).clone(), (b).clone()) }));
    }
    fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_41: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_41 =
                            Rc::new(RefCell::new(({ operator_lt_4((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_41.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_other_operator_shapes_Depth,
        LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    > for table29_other_operator_shapes_Depth
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ table29_other_operator_shapes_Depth::operator_cmp((a).clone(), (b).clone()) }),
        ));
    }
    fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_42: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_42 = Rc::new(RefCell::new(libcc2rs::is_lt(
                            ({
                                table29_other_operator_shapes_Depth::operator_cmp(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        )))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_42.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_other_operator_shapes_Length,
        LvalueRef<Const<table29_other_operator_shapes_Length>>,
        LvalueRef<Const<table29_other_operator_shapes_Length>>,
    > for table29_other_operator_shapes_Length
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ table29_other_operator_shapes_Length::operator_cmp((a).clone(), (b).clone()) }),
        ));
    }
    fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_43: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_43 = Rc::new(RefCell::new(libcc2rs::is_lt(
                            ({
                                table29_other_operator_shapes_Length::operator_cmp(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        )))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_43.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_result_convertible_to_bool_Priority,
        LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
        LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    > for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    fn less(
        __return: Ptr<table29_result_convertible_to_bool_Truth>,
        a: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
        b: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({
                table29_result_convertible_to_bool_Priority::operator_lt((a).clone(), (b).clone())
            }),
        );
    }
    fn is_less(
        a: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
        b: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_44: Value<table29_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_44 = Rc::new(RefCell::new(
                            ({
                                table29_result_convertible_to_bool_Priority::operator_lt(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <table29_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_44.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        table29_result_convertible_to_bool_Priority,
        LvalueRef<table29_result_convertible_to_bool_Priority>,
        LvalueRef<table29_result_convertible_to_bool_Priority>,
    > for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    fn less(
        __return: Ptr<table29_result_convertible_to_bool_Truth>,
        a: LvalueRef<table29_result_convertible_to_bool_Priority>,
        b: LvalueRef<table29_result_convertible_to_bool_Priority>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({
                table29_result_convertible_to_bool_Priority::operator_lt((a).clone(), (b).clone())
            }),
        );
    }
    fn is_less(
        a: LvalueRef<table29_result_convertible_to_bool_Priority>,
        b: LvalueRef<table29_result_convertible_to_bool_Priority>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_45: Value<table29_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_45 = Rc::new(RefCell::new(
                            ({
                                table29_result_convertible_to_bool_Priority::operator_lt(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <table29_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_45.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl
    LessThanComparable<
        pairs_spec_p3_members_order_pairs_Rank,
        LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    > for pairs_spec_p3_members_order_pairs_Rank
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        b: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ pairs_spec_p3_members_order_pairs_Rank::operator_lt((a).clone(), (b).clone()) }),
        );
    }
    fn is_less(
        a: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        b: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_46: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_46 = Rc::new(RefCell::new(
                            ({
                                pairs_spec_p3_members_order_pairs_Rank::operator_lt(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_46.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl ConvertibleTo<bool> for table28_result_convertible_to_bool_Truth {
    fn convert(__return: Ptr<bool>, from: RvalueRef<table28_result_convertible_to_bool_Truth>) {
        let from = from.as_pointer();
        __return.write(({ table28_result_convertible_to_bool_Truth::to_bool((from).clone()) }));
    }
}
impl ConvertibleTo<bool> for table29_result_convertible_to_bool_Truth {
    fn convert(__return: Ptr<bool>, from: RvalueRef<table29_result_convertible_to_bool_Truth>) {
        let from = from.as_pointer();
        __return.write(({ table29_result_convertible_to_bool_Truth::to_bool((from).clone()) }));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = less_calls_2.with(|_| ());
}
