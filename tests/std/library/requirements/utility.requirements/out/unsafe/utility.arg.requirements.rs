#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_equal_operator_Ticket {
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const table28_equal_operator_Ticket,
    ) -> bool {
        return (((*this).number) == ((*other).number));
    }
}
pub unsafe fn test_0() {
    object!(
        tickets,
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| Constructor::constructor(
            (tickets),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ]) as *const table28_equal_operator_Ticket),
                5
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_4: table28_equal_operator_Ticket = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_0 = match ({ CxxVector::begin((& mut tickets ).bind_lvalue())  }, { CxxVector::end((& mut tickets ).bind_lvalue())  }, (temporary!(__tmp_4 = table28_equal_operator_Ticket { number : 7 , } ) as *const table28_equal_operator_Ticket ),) { (mut __tmp_1, mut __tmp_2, __tmp_3,) => { {let mut __it = (__tmp_1 ).clone(); while NotEqualComparable::is_not_equal((&__it).bind_lvalue_const(), (&__tmp_2 ).bind_lvalue_const()) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const()); __r }, (&( * __tmp_3 ) ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); } __it} } } )).bind_lvalue_const()); __r.as_ptr()} ) . number ) == ( 7 ) ) )
    };
    assert!(Cpp17EqualityComparable::is_equal((& mut (match ({ CxxVector::begin((& mut tickets ).bind_lvalue())  }, { CxxVector::end((& mut tickets ).bind_lvalue())  }, (& mut (table28_equal_operator_Ticket { number : 5 , } ) as *const table28_equal_operator_Ticket ),) { (mut __tmp_5, mut __tmp_6, __tmp_7,) => { {let mut __it = (__tmp_5 ).clone(); while NotEqualComparable::is_not_equal((&__it).bind_lvalue_const(), (&__tmp_6 ).bind_lvalue_const()) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const()); __r }, (&( * __tmp_7 ) ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); } __it} } } )).bind_lvalue_const(), (& mut (CxxVector::end((& mut tickets ).bind_lvalue()) )).bind_lvalue_const()) );
    let mut last: RandomAccessIterator<table28_equal_operator_Ticket> = {
        let mut __tmp_8 = { CxxVector::begin((&mut tickets).bind_lvalue()) };
        let mut __tmp_9 = { CxxVector::end((&mut tickets).bind_lvalue()) };
        if Cpp17EqualityComparable::is_equal(
            (&__tmp_8).bind_lvalue_const(),
            (&__tmp_9).bind_lvalue_const(),
        ) {
            (__tmp_9).clone()
        } else {
            let mut __write = copy_constructed(&raw const __tmp_8);
            let mut __it = (__tmp_8).clone();
            let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
            PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue());
            while NotEqualComparable::is_not_equal(
                (&__it).bind_lvalue_const(),
                (&__tmp_9).bind_lvalue_const(),
            ) {
                if !<table28_equal_operator_Ticket as Cpp17EqualityComparable<_, _, _>>::is_equal(
                    {
                        let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                        Indirection::indirection(&raw mut __r, (&__write).bind_lvalue_const());
                        __r
                    },
                    {
                        let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                        Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const());
                        __r
                    },
                ) {
                    let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(
                        &raw mut __r,
                        (&raw mut __write).bind_lvalue(),
                    );
                    <table28_equal_operator_Ticket as AssignableFrom<_>>::assign_from(
                        {
                            let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, (&__write).bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const());
                            __r
                        },
                    );
                }
                let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue());
            }
            let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
            PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __write).bind_lvalue());
            __write
        }
    };
    assert!(
        ((((*CxxVector::element((&mut tickets).bind_lvalue(), 0_usize)).number) == (4))
            && (((*CxxVector::element((&mut tickets).bind_lvalue(), 1_usize)).number) == (7)))
            && (((*CxxVector::element((&mut tickets).bind_lvalue(), 2_usize)).number) == (9))
    );
    {
        let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
        PrefixIncrement::prefix_increment(&raw mut __r, (&mut last).bind_lvalue());
        __r.as_ptr()
    };
    assert!(NotEqualComparable::is_not_equal(
        (&mut last).bind_lvalue_const(),
        (&mut (CxxVector::end((&mut tickets).bind_lvalue()))).bind_lvalue_const()
    ));
    {
        let mut __r: <RandomAccessIterator<table28_equal_operator_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
        PrefixIncrement::prefix_increment(&raw mut __r, (&mut last).bind_lvalue());
        __r.as_ptr()
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut last).bind_lvalue_const(),
        (&mut (CxxVector::end((&mut tickets).bind_lvalue()))).bind_lvalue_const()
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Ticket {
    pub number: i32,
}
impl table28_result_convertible_to_bool_Ticket {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const table28_result_convertible_to_bool_Ticket,
    ) -> table28_result_convertible_to_bool_Truth {
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).number) == ((*other).number)),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Badge {
    pub id: i32,
}
impl table28_result_convertible_to_bool_Badge {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const i32,
    ) -> table28_result_convertible_to_bool_Truth {
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).id) == (*other)),
        };
    }
}
pub unsafe fn test_1() {
    object!(
        tickets,
        (CxxVector<table28_result_convertible_to_bool_Ticket>),
        |tickets| Constructor::constructor(
            (tickets),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ]) as *const table28_result_convertible_to_bool_Ticket),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_14: table28_result_convertible_to_bool_Ticket = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_10 = match ({ CxxVector::begin((& mut tickets ).bind_lvalue())  }, { CxxVector::end((& mut tickets ).bind_lvalue())  }, (temporary!(__tmp_14 = table28_result_convertible_to_bool_Ticket { number : 9 , } ) as *const table28_result_convertible_to_bool_Ticket ),) { (mut __tmp_11, mut __tmp_12, __tmp_13,) => { {let mut __it = (__tmp_11 ).clone(); while NotEqualComparable::is_not_equal((&__it).bind_lvalue_const(), (&__tmp_12 ).bind_lvalue_const()) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const()); __r }, (&( * __tmp_13 ) ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<table28_result_convertible_to_bool_Ticket>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); } __it} } } )).bind_lvalue_const()); __r.as_ptr()} ) . number ) == ( 9 ) ) )
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut (match (
            { CxxVector::begin((&mut tickets).bind_lvalue()) },
            { CxxVector::end((&mut tickets).bind_lvalue()) },
            (&mut (table28_result_convertible_to_bool_Ticket { number: 5 })
                as *const table28_result_convertible_to_bool_Ticket),
        ) {
            (mut __tmp_15, mut __tmp_16, __tmp_17) => {
                {
                    let mut __it = (__tmp_15).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_16).bind_lvalue_const(),
                    )
                        && !<table28_result_convertible_to_bool_Ticket as Cpp17EqualityComparable<
                            _,
                            _,
                        >>::is_equal(
                            {
                                let mut __r: <RandomAccessIterator<
                                    table28_result_convertible_to_bool_Ticket,
                                > as Indirection>::IndirectionResult =
                                    ZeroInitialization::zero_init();
                                Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const());
                                __r
                            },
                            (&(*__tmp_17)).bind_lvalue_const(),
                        )
                    {
                        let mut __r: <RandomAccessIterator<
                            table28_result_convertible_to_bool_Ticket,
                        > as PrefixIncrement>::PrefixIncrementResult =
                            ZeroInitialization::zero_init();
                        PrefixIncrement::prefix_increment(
                            &raw mut __r,
                            (&raw mut __it).bind_lvalue(),
                        );
                    }
                    __it
                }
            }
        }))
            .bind_lvalue_const(),
        (&mut (CxxVector::end((&mut tickets).bind_lvalue()))).bind_lvalue_const()
    ));
    object!(
        badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| Constructor::constructor(
            (badges),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ]) as *const table28_result_convertible_to_bool_Badge),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_18 = match ({ CxxVector::begin((& mut badges ).bind_lvalue())  }, { CxxVector::end((& mut badges ).bind_lvalue())  }, (temporary!(__tmp_22 = 2 ) as *const i32 ),) { (mut __tmp_19, mut __tmp_20, __tmp_21,) => { {let mut __it = (__tmp_19 ).clone(); while NotEqualComparable::is_not_equal((&__it).bind_lvalue_const(), (&__tmp_20 ).bind_lvalue_const()) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const()); __r }, (&( * __tmp_21 ) ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<table28_result_convertible_to_bool_Badge>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); } __it} } } )).bind_lvalue_const()); __r.as_ptr()} ) . id ) == ( 2 ) ) )
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut (match (
            { CxxVector::begin((&mut badges).bind_lvalue()) },
            { CxxVector::end((&mut badges).bind_lvalue()) },
            (&mut (8) as *const i32),
        ) {
            (mut __tmp_23, mut __tmp_24, __tmp_25) => {
                {
                    let mut __it = (__tmp_23).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_24).bind_lvalue_const(),
                    )
                        && !<table28_result_convertible_to_bool_Badge as Cpp17EqualityComparable<
                            _,
                            _,
                        >>::is_equal(
                            {
                                let mut __r: <RandomAccessIterator<
                                    table28_result_convertible_to_bool_Badge,
                                > as Indirection>::IndirectionResult =
                                    ZeroInitialization::zero_init();
                                Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const());
                                __r
                            },
                            (&(*__tmp_25)).bind_lvalue_const(),
                        )
                    {
                        let mut __r: <RandomAccessIterator<
                            table28_result_convertible_to_bool_Badge,
                        > as PrefixIncrement>::PrefixIncrementResult =
                            ZeroInitialization::zero_init();
                        PrefixIncrement::prefix_increment(
                            &raw mut __r,
                            (&raw mut __it).bind_lvalue(),
                        );
                    }
                    __it
                }
            }
        }))
            .bind_lvalue_const(),
        (&mut (CxxVector::end((&mut badges).bind_lvalue()))).bind_lvalue_const()
    ));
}
pub static mut less_calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_member_operator_Version {
    pub major: i32,
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const table29_member_operator_Version,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2)).prefix_inc();
        return (((*this).major) < ((*other).major))
            || ((((*this).major) == ((*other).major)) && (((*this).minor) < ((*other).minor)));
    }
}
pub unsafe fn test_3() {
    let mut old_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 1, minor: 4 };
    let mut new_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 2, minor: 0 };
    assert!(
        (((*{
            let __a: *const _ = &mut old_version;
            let __b: *const _ = &mut new_version;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (2))
    );
    assert!(
        (((*{
            let __a: *const _ = &mut old_version;
            let __b: *const _ = &mut new_version;
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2)) == (2)));
    object!(
        versions,
        (CxxVector<table29_member_operator_Version>),
        |versions| Constructor::constructor(
            (versions),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ]) as *const table29_member_operator_Version),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        let mut __tmp_26 = { CxxVector::begin((&mut versions).bind_lvalue()) };
        let mut __n: isize = 0;
        Subtraction::subtraction(
            &raw mut __n,
            (&CxxVector::end((&mut versions).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_26).bind_lvalue_const(),
        );
        let __at = |__i: isize| -> *mut table29_member_operator_Version {
            ({ let mut __r: <RandomAccessIterator<table29_member_operator_Version>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, (&__tmp_26 ).bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const table29_member_operator_Version;
            let __b = __at(__y) as *const table29_member_operator_Version;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!(
        (((*CxxVector::element((&mut versions).bind_lvalue(), 0_usize)).major) == (1))
            && (((*CxxVector::element((&mut versions).bind_lvalue(), 0_usize)).minor) == (9))
    );
    assert!(
        (((*CxxVector::element((&mut versions).bind_lvalue(), 1_usize)).major) == (2))
            && (((*CxxVector::element((&mut versions).bind_lvalue(), 1_usize)).minor) == (0))
    );
    assert!(
        (((*CxxVector::element((&mut versions).bind_lvalue(), 2_usize)).major) == (2))
            && (((*CxxVector::element((&mut versions).bind_lvalue(), 2_usize)).minor) == (1))
    );
    {
        temporary!(__tmp_27: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<table29_member_operator_Version>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_27 = { let mut __tmp_28 = { CxxVector::begin((& mut versions ).bind_lvalue())  };let mut __tmp_29 = { CxxVector::end((& mut versions ).bind_lvalue())  }; let mut __best = copy_constructed(&raw const __tmp_28 ); if NotEqualComparable::is_not_equal((&__tmp_28 ).bind_lvalue_const(), (&__tmp_29 ).bind_lvalue_const()) { let mut __it = (__tmp_28 ).clone(); let mut __r: <RandomAccessIterator<table29_member_operator_Version>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); while NotEqualComparable::is_not_equal( (&__it).bind_lvalue_const(), (&__tmp_29 ).bind_lvalue_const(), ) { if <table29_member_operator_Version  as LessThanComparable<_, _, _>>::is_less({ let mut __r: <RandomAccessIterator<table29_member_operator_Version>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__best).bind_lvalue_const()); __r }, { let mut __r: <RandomAccessIterator<table29_member_operator_Version>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const()); __r }) { CopyAssignable::copy_assign(&raw mut __best, (&raw const __it).bind_lvalue_const()); } let mut __r: <RandomAccessIterator<table29_member_operator_Version>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); } } __best } )).bind_lvalue_const()); __r.as_ptr()} ) . minor ) == ( 1 ) ) )
    };
    let mut downloads: Map<
        table29_member_operator_Version,
        (table29_member_operator_Version, i32),
    > = Map::new();
    let _dtor_downloads = std::mem::DropGuard::new(&raw mut downloads, |__p| unsafe {
        Destructible::destroy(__p)
    });
    (*downloads.subscript(&new_version, || 0_i32)) = 7;
    (*downloads.subscript(&old_version, || 0_i32)) = 3;
    (*downloads.subscript(&new_version, || 0_i32)) += 1;
    assert!(((downloads.len()) == (2_usize)));
    {
        temporary!(__tmp_30: BidirectionalIterator<(table29_member_operator_Version, i32)> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <BidirectionalIterator<(table29_member_operator_Version, i32)>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_30 = downloads .begin() )).bind_lvalue_const()); __r.as_ptr()} ) .1 ) == ( 3 ) ) )
    };
    assert!(((*downloads.subscript(&new_version, || 0_i32)) == (8)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Weight {
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub unsafe fn operator_lt(
        this: *const Self,
        mut other: table29_other_operator_shapes_Weight,
    ) -> bool {
        return (((*this).grams) < (other.grams));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Height {
    pub millimeters: i32,
}
pub unsafe fn operator_lt_4(
    lhs: *const table29_other_operator_shapes_Height,
    rhs: *const table29_other_operator_shapes_Height,
) -> bool {
    return (((*lhs).millimeters) < ((*rhs).millimeters));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Depth {
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const table29_other_operator_shapes_Depth,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).millimeters),
            &((*other).millimeters),
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Length {
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub unsafe fn operator_cmp(
        this: *const Self,
        _a0: *const table29_other_operator_shapes_Length,
    ) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).meters), &((*_a0).meters)),
            );
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        this: *const Self,
        _a0: *const table29_other_operator_shapes_Length,
    ) -> bool {
        return (((*this).meters) == ((*_a0).meters));
    }
}
pub unsafe fn test_5() {
    {
        temporary!(__tmp_31: table29_other_operator_shapes_Weight = ZeroInitialization::zero_init());
        temporary!(__tmp_32: table29_other_operator_shapes_Weight = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_31 = table29_other_operator_shapes_Weight { grams: 3 });
                temporary!(__tmp_32 = table29_other_operator_shapes_Weight { grams: 5 });
                (*{
                    let __a: *const _ = (&mut __tmp_31);
                    let __b: *const _ = (&mut __tmp_32);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .grams
            }) == (5))
        )
    };
    {
        temporary!(__tmp_33: table29_other_operator_shapes_Height = ZeroInitialization::zero_init());
        temporary!(__tmp_34: table29_other_operator_shapes_Height = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_33 = table29_other_operator_shapes_Height { millimeters: 30 });
                temporary!(__tmp_34 = table29_other_operator_shapes_Height { millimeters: 50 });
                (*{
                    let __a: *const _ = (&mut __tmp_33);
                    let __b: *const _ = (&mut __tmp_34);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .millimeters
            }) == (30))
        )
    };
    {
        temporary!(__tmp_35: table29_other_operator_shapes_Depth = ZeroInitialization::zero_init());
        temporary!(__tmp_36: table29_other_operator_shapes_Depth = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_35 = table29_other_operator_shapes_Depth { millimeters: 7 });
                temporary!(__tmp_36 = table29_other_operator_shapes_Depth { millimeters: 4 });
                (*{
                    let __a: *const _ = (&mut __tmp_35);
                    let __b: *const _ = (&mut __tmp_36);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .millimeters
            }) == (7))
        )
    };
    {
        temporary!(__tmp_37: table29_other_operator_shapes_Length = ZeroInitialization::zero_init());
        temporary!(__tmp_38: table29_other_operator_shapes_Length = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_37 = table29_other_operator_shapes_Length { meters: 2 });
                temporary!(__tmp_38 = table29_other_operator_shapes_Length { meters: 9 });
                (*{
                    let __a: *const _ = (&mut __tmp_37);
                    let __b: *const _ = (&mut __tmp_38);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .meters
            }) == (2))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Priority {
    pub level: i32,
}
impl table29_result_convertible_to_bool_Priority {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const table29_result_convertible_to_bool_Priority,
    ) -> table29_result_convertible_to_bool_Truth {
        return table29_result_convertible_to_bool_Truth {
            value: (((*this).level) < ((*other).level)),
        };
    }
}
pub unsafe fn test_6() {
    {
        temporary!(__tmp_39: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        temporary!(__tmp_40: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_39 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_40 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*{
                    let __a: *const _ = (&mut __tmp_39);
                    let __b: *const _ = (&mut __tmp_40);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .level
            }) == (6))
        )
    };
    {
        temporary!(__tmp_41: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        temporary!(__tmp_42: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_41 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_42 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*{
                    let __a: *const _ = (&mut __tmp_41);
                    let __b: *const _ = (&mut __tmp_42);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .level
            }) == (2))
        )
    };
    object!(
        priorities,
        (CxxVector<table29_result_convertible_to_bool_Priority>),
        |priorities| Constructor::constructor(
            (priorities),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ]) as *const table29_result_convertible_to_bool_Priority),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        let mut __tmp_43 = { CxxVector::begin((&mut priorities).bind_lvalue()) };
        let mut __n: isize = 0;
        Subtraction::subtraction(
            &raw mut __n,
            (&CxxVector::end((&mut priorities).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_43).bind_lvalue_const(),
        );
        let __at = |__i: isize| -> *mut table29_result_convertible_to_bool_Priority {
            ({ let mut __r: <RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, (&__tmp_43 ).bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const table29_result_convertible_to_bool_Priority;
            let __b = __at(__y) as *const table29_result_convertible_to_bool_Priority;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__at(__i), __v);
        }
    };
    assert!((((*CxxVector::element((&mut priorities).bind_lvalue(), 0_usize)).level) == (1)));
    assert!((((*CxxVector::element((&mut priorities).bind_lvalue(), 1_usize)).level) == (3)));
    assert!((((*CxxVector::element((&mut priorities).bind_lvalue(), 2_usize)).level) == (5)));
    {
        temporary!(__tmp_44: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_44 = { let mut __tmp_45 = { CxxVector::begin((& mut priorities ).bind_lvalue())  };let mut __tmp_46 = { CxxVector::end((& mut priorities ).bind_lvalue())  }; let mut __best = copy_constructed(&raw const __tmp_45 ); if NotEqualComparable::is_not_equal((&__tmp_45 ).bind_lvalue_const(), (&__tmp_46 ).bind_lvalue_const()) { let mut __it = (__tmp_45 ).clone(); let mut __r: <RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); while NotEqualComparable::is_not_equal( (&__it).bind_lvalue_const(), (&__tmp_46 ).bind_lvalue_const(), ) { if <table29_result_convertible_to_bool_Priority  as LessThanComparable<_, _, _>>::is_less({ let mut __r: <RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__best).bind_lvalue_const()); __r }, { let mut __r: <RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (&__it).bind_lvalue_const()); __r }) { CopyAssignable::copy_assign(&raw mut __best, (&raw const __it).bind_lvalue_const()); } let mut __r: <RandomAccessIterator<table29_result_convertible_to_bool_Priority>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, (&raw mut __it).bind_lvalue()); } } __best } )).bind_lvalue_const()); __r.as_ptr()} ) . level ) == ( 5 ) ) )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const pairs_spec_p3_members_order_pairs_Rank,
    ) -> bool {
        return (((*this).value) < ((*other).value));
    }
}
pub unsafe fn test_7() {
    let mut low: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 1 }), 9);
    let mut high: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 0);
    let mut high_later: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 5);
    assert!(LessThanComparable::is_less(
        (&mut low).bind_lvalue_const(),
        (&mut high).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (&mut high).bind_lvalue_const(),
        (&mut high_later).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (&mut low).bind_lvalue_const(),
        (&mut high_later).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (&mut high).bind_lvalue_const(),
        (&mut low).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (&mut high_later).bind_lvalue_const(),
        (&mut high).bind_lvalue_const()
    ));
    assert!(
        !(LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut low).bind_lvalue_const()
        ))
    );
    assert!(
        (((*{
            let __a: *const _ = &mut low;
            let __b: *const _ = &mut high;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .1) == (0))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_3();
    test_5();
    test_6();
    test_7();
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
    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) {
        let a = (a.as_ptr() as *mut table28_equal_operator_Ticket);
        let b = (b.as_ptr() as *const table28_equal_operator_Ticket);
        __return.write(table28_equal_operator_Ticket::operator_eq(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_equal(
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let a = (a.as_ptr() as *mut table28_equal_operator_Ticket);
        let b = (b.as_ptr() as *const table28_equal_operator_Ticket);
        {
            temporary!(__tmp_47: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_47 = table28_equal_operator_Ticket::operator_eq(&raw const (*a), b,)
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_47),
                    )
                });
                __v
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
    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<table28_equal_operator_Ticket>,
    ) {
        let a = (a.as_ptr() as *mut table28_equal_operator_Ticket);
        let b = (b.as_ptr() as *mut table28_equal_operator_Ticket);
        __return.write(table28_equal_operator_Ticket::operator_eq(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_equal(
        a: LvalueRef<table28_equal_operator_Ticket>,
        b: LvalueRef<table28_equal_operator_Ticket>,
    ) -> bool {
        let a = (a.as_ptr() as *mut table28_equal_operator_Ticket);
        let b = (b.as_ptr() as *mut table28_equal_operator_Ticket);
        {
            temporary!(__tmp_48: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_48 = table28_equal_operator_Ticket::operator_eq(&raw const (*a), b,)
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_48),
                    )
                });
                __v
            }
        }
    }
}
impl AssignableFrom<LvalueRef<table28_equal_operator_Ticket>> for table28_equal_operator_Ticket {
    unsafe fn assign_from(
        lhs: LvalueRef<table28_equal_operator_Ticket>,
        rhs: LvalueRef<table28_equal_operator_Ticket>,
    ) -> LvalueRef<table28_equal_operator_Ticket> {
        let lhs = (lhs.as_ptr() as *mut table28_equal_operator_Ticket);
        let rhs = (rhs.as_ptr() as *mut table28_equal_operator_Ticket);
        LvalueRef::bind({
            (*lhs) = (*rhs);
            lhs
        })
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
    unsafe fn equal(
        __return: *mut table28_result_convertible_to_bool_Truth,
        a: LvalueRef<table28_result_convertible_to_bool_Ticket>,
        b: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) {
        let a = (a.as_ptr() as *mut table28_result_convertible_to_bool_Ticket);
        let b = (b.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        __return.write(table28_result_convertible_to_bool_Ticket::operator_eq(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_equal(
        a: LvalueRef<table28_result_convertible_to_bool_Ticket>,
        b: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> bool {
        let a = (a.as_ptr() as *mut table28_result_convertible_to_bool_Ticket);
        let b = (b.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        {
            temporary!(__tmp_49: table28_result_convertible_to_bool_Truth = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_49 = table28_result_convertible_to_bool_Ticket::operator_eq(
                            &raw const (*a),
                            b,
                        )
                    );
                    <table28_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_49),
                    )
                });
                __v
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
    unsafe fn equal(
        __return: *mut table28_result_convertible_to_bool_Truth,
        a: LvalueRef<table28_result_convertible_to_bool_Badge>,
        b: LvalueRef<Const<i32>>,
    ) {
        let a = (a.as_ptr() as *mut table28_result_convertible_to_bool_Badge);
        let b = (b.as_ptr() as *const i32);
        __return.write(table28_result_convertible_to_bool_Badge::operator_eq(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_equal(
        a: LvalueRef<table28_result_convertible_to_bool_Badge>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let a = (a.as_ptr() as *mut table28_result_convertible_to_bool_Badge);
        let b = (b.as_ptr() as *const i32);
        {
            temporary!(__tmp_50: table28_result_convertible_to_bool_Truth = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_50 = table28_result_convertible_to_bool_Badge::operator_eq(
                            &raw const (*a),
                            b,
                        )
                    );
                    <table28_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_50),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<table29_member_operator_Version>>,
        b: LvalueRef<Const<table29_member_operator_Version>>,
    ) {
        let a = (a.as_ptr() as *const table29_member_operator_Version);
        let b = (b.as_ptr() as *const table29_member_operator_Version);
        __return.write(table29_member_operator_Version::operator_lt(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<table29_member_operator_Version>>,
        b: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let a = (a.as_ptr() as *const table29_member_operator_Version);
        let b = (b.as_ptr() as *const table29_member_operator_Version);
        {
            temporary!(__tmp_51: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_51 =
                            table29_member_operator_Version::operator_lt(&raw const (*a), b,)
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_51),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<table29_member_operator_Version>,
        b: LvalueRef<table29_member_operator_Version>,
    ) {
        let a = (a.as_ptr() as *mut table29_member_operator_Version);
        let b = (b.as_ptr() as *mut table29_member_operator_Version);
        __return.write(table29_member_operator_Version::operator_lt(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<table29_member_operator_Version>,
        b: LvalueRef<table29_member_operator_Version>,
    ) -> bool {
        let a = (a.as_ptr() as *mut table29_member_operator_Version);
        let b = (b.as_ptr() as *mut table29_member_operator_Version);
        {
            temporary!(__tmp_52: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_52 =
                            table29_member_operator_Version::operator_lt(&raw const (*a), b,)
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_52),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Weight);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Weight);
        __return.write(table29_other_operator_shapes_Weight::operator_lt(
            &raw const (*a),
            (*b),
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) -> bool {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Weight);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Weight);
        {
            temporary!(__tmp_53: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_53 = table29_other_operator_shapes_Weight::operator_lt(
                            &raw const (*a),
                            (*b),
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_53),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Height);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Height);
        __return.write(
            ({
                let _lhs: *const table29_other_operator_shapes_Height = a;
                operator_lt_4(_lhs, b)
            }),
        );
    }
    unsafe fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) -> bool {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Height);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Height);
        {
            temporary!(__tmp_54: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_54 = ({
                            let _lhs: *const table29_other_operator_shapes_Height = a;
                            operator_lt_4(_lhs, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_54),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Depth);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_lt(
            table29_other_operator_shapes_Depth::operator_cmp(&raw const (*a), b),
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Depth);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Depth);
        {
            temporary!(__tmp_55: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_55 = libcc2rs::is_lt(
                            table29_other_operator_shapes_Depth::operator_cmp(&raw const (*a), b,)
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_55),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Length);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(libcc2rs::is_lt(
            table29_other_operator_shapes_Length::operator_cmp(&raw const (*a), b),
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        b: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let a = (a.as_ptr() as *const table29_other_operator_shapes_Length);
        let b = (b.as_ptr() as *const table29_other_operator_shapes_Length);
        {
            temporary!(__tmp_56: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_56 = libcc2rs::is_lt(
                            table29_other_operator_shapes_Length::operator_cmp(&raw const (*a), b,)
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_56),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut table29_result_convertible_to_bool_Truth,
        a: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
        b: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) {
        let a = (a.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        let b = (b.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        __return.write(table29_result_convertible_to_bool_Priority::operator_lt(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
        b: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> bool {
        let a = (a.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        let b = (b.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        {
            temporary!(__tmp_57: table29_result_convertible_to_bool_Truth = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_57 = table29_result_convertible_to_bool_Priority::operator_lt(
                            &raw const (*a),
                            b,
                        )
                    );
                    <table29_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_57),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut table29_result_convertible_to_bool_Truth,
        a: LvalueRef<table29_result_convertible_to_bool_Priority>,
        b: LvalueRef<table29_result_convertible_to_bool_Priority>,
    ) {
        let a = (a.as_ptr() as *mut table29_result_convertible_to_bool_Priority);
        let b = (b.as_ptr() as *mut table29_result_convertible_to_bool_Priority);
        __return.write(table29_result_convertible_to_bool_Priority::operator_lt(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<table29_result_convertible_to_bool_Priority>,
        b: LvalueRef<table29_result_convertible_to_bool_Priority>,
    ) -> bool {
        let a = (a.as_ptr() as *mut table29_result_convertible_to_bool_Priority);
        let b = (b.as_ptr() as *mut table29_result_convertible_to_bool_Priority);
        {
            temporary!(__tmp_58: table29_result_convertible_to_bool_Truth = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_58 = table29_result_convertible_to_bool_Priority::operator_lt(
                            &raw const (*a),
                            b,
                        )
                    );
                    <table29_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_58),
                    )
                });
                __v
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
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        b: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) {
        let a = (a.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let b = (b.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        __return.write(pairs_spec_p3_members_order_pairs_Rank::operator_lt(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        b: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let a = (a.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let b = (b.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        {
            temporary!(__tmp_59: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_59 = pairs_spec_p3_members_order_pairs_Rank::operator_lt(
                            &raw const (*a),
                            b,
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_59),
                    )
                });
                __v
            }
        }
    }
}
impl ConvertibleTo<bool> for table28_result_convertible_to_bool_Truth {
    unsafe fn convert(
        __return: *mut bool,
        from: RvalueRef<table28_result_convertible_to_bool_Truth>,
    ) {
        let from = (from.as_ptr() as *mut table28_result_convertible_to_bool_Truth);
        __return.write(table28_result_convertible_to_bool_Truth::to_bool(&(*from)));
    }
}
impl ConvertibleTo<bool> for table29_result_convertible_to_bool_Truth {
    unsafe fn convert(
        __return: *mut bool,
        from: RvalueRef<table29_result_convertible_to_bool_Truth>,
    ) {
        let from = (from.as_ptr() as *mut table29_result_convertible_to_bool_Truth);
        __return.write(table29_result_convertible_to_bool_Truth::to_bool(&(*from)));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const less_calls_2);
}
