extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table28_equal_operator_Ticket,
    is_equal = |__lhs, __rhs| {
        ({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_0() {
    let tickets: Value<
        CxxVector<table28_equal_operator_Ticket, CxxStdAllocator<table28_equal_operator_Ticket>>,
    > = Rc::new(RefCell::new({
        object!(__v, CxxVector<table28_equal_operator_Ticket , CxxStdAllocator<table28_equal_operator_Ticket > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ table28_equal_operator_Ticket { number : 4 , } , table28_equal_operator_Ticket { number : 4 , } , table28_equal_operator_Ticket { number : 7 , } , table28_equal_operator_Ticket { number : 9 , } , table28_equal_operator_Ticket { number : 9 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<table28_equal_operator_Ticket >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(( ({ let __tmp_0 : Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(table28_equal_operator_Ticket { number : 7 , } )); {let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_equal_operator_Ticket , CxxStdAllocator<table28_equal_operator_Ticket > >>>()) )); let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_equal_operator_Ticket , CxxStdAllocator<table28_equal_operator_Ticket > >>>()) )); while <RandomAccessIterator<table28_equal_operator_Ticket >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<table28_equal_operator_Ticket >>::is_equal( __it.borrow().iter_deref().bind(), (__tmp_0.as_pointer()).clone().bind(), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) .iter_deref() .with(|__s| __s . number ) == 7 ) );
    assert!(match (Rc::new(RefCell::new(({ let __tmp_2 : Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(table28_equal_operator_Ticket { number : 5 , } )); {let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_equal_operator_Ticket , CxxStdAllocator<table28_equal_operator_Ticket > >>>()) )); let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_equal_operator_Ticket , CxxStdAllocator<table28_equal_operator_Ticket > >>>()) )); while <RandomAccessIterator<table28_equal_operator_Ticket >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<table28_equal_operator_Ticket >>::is_equal( __it.borrow().iter_deref().bind(), (__tmp_2.as_pointer()).clone().bind(), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_equal_operator_Ticket , CxxStdAllocator<table28_equal_operator_Ticket > >>>()) )).as_pointer(),) { (__tmp_1, __tmp_3,) => { Cpp17EqualityComparable::is_equal(((__tmp_1 ).clone()).bind::<LvalueRef<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>>(), ((__tmp_3 ).clone()).bind::<LvalueRef<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>>()) } } );
    let last: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(RefCell::new({
        let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(
            RefCell::new(CxxVector::begin((tickets.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table28_equal_operator_Ticket,
                    CxxStdAllocator<table28_equal_operator_Ticket>,
                >,
            >>())),
        );
        let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(
            RefCell::new(CxxVector::end((tickets.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table28_equal_operator_Ticket,
                    CxxStdAllocator<table28_equal_operator_Ticket>,
                >,
            >>())),
        );
        if <RandomAccessIterator<table28_equal_operator_Ticket >  as Cpp17EqualityComparable>::is_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) { __last.borrow().clone() } else { let mut __write = __it.borrow().clone(); __it.borrow_mut().iter_inc(); while <RandomAccessIterator<table28_equal_operator_Ticket >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) { if !<table28_equal_operator_Ticket  as Cpp17EqualityComparable>::is_equal( __write.iter_deref().bind(), __it.borrow().iter_deref().bind(), ) { __write.iter_inc(); __write.iter_deref().write(__it.borrow().iter_deref().read()); } __it.borrow_mut().iter_inc(); } __write.iter_inc(); __write }
    }));
    assert!(
        ((CxxVector::element(
            (tickets.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table28_equal_operator_Ticket,
                    CxxStdAllocator<table28_equal_operator_Ticket>,
                >,
            >>(),
            0_usize
        )
        .with(|__s| __s.number)
            == 4)
            && (CxxVector::element(
                (tickets.as_pointer()).bind::<LvalueRef<
                    CxxVector<
                        table28_equal_operator_Ticket,
                        CxxStdAllocator<table28_equal_operator_Ticket>,
                    >,
                >>(),
                1_usize
            )
            .with(|__s| __s.number)
                == 7))
            && (CxxVector::element(
                (tickets.as_pointer()).bind::<LvalueRef<
                    CxxVector<
                        table28_equal_operator_Ticket,
                        CxxStdAllocator<table28_equal_operator_Ticket>,
                    >,
                >>(),
                2_usize
            )
            .with(|__s| __s.number)
                == 9)
    );
    {
        (*last.borrow_mut()).iter_inc();
    };
    assert!(NotEqualComparable::is_not_equal(
        (last.as_pointer())
            .bind::<LvalueRef<Const<RandomAccessIterator<table28_equal_operator_Ticket>>>>(),
        (Rc::new(RefCell::new(CxxVector::end(
            (tickets.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table28_equal_operator_Ticket,
                    CxxStdAllocator<table28_equal_operator_Ticket>,
                >,
            >>()
        )))
        .as_pointer())
        .bind::<LvalueRef<Const<RandomAccessIterator<table28_equal_operator_Ticket>>>>()
    ));
    {
        (*last.borrow_mut()).iter_inc();
    };
    assert!(match (Rc::new(RefCell::new(CxxVector::end(
        (tickets.as_pointer()).bind::<LvalueRef<
            CxxVector<
                table28_equal_operator_Ticket,
                CxxStdAllocator<table28_equal_operator_Ticket>,
            >,
        >>()
    )))
    .as_pointer(),)
    {
        (__tmp_4,) => {
            Cpp17EqualityComparable::is_equal(
                (last.as_pointer())
                    .bind::<LvalueRef<Const<RandomAccessIterator<table28_equal_operator_Ticket>>>>(
                    ),
                ((__tmp_4).clone())
                    .bind::<LvalueRef<Const<RandomAccessIterator<table28_equal_operator_Ticket>>>>(
                    ),
            )
        }
    });
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_bool, LvalueRef<Const<table28_result_convertible_to_bool_Truth >>, bool )]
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
comparisons!(
    table28_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } == {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } != {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } < {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } > {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } <= {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } >= {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32),
            &(({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32),
        ))
    },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table28_result_convertible_to_bool_Ticket,
    equal = |__return, __lhs, __rhs| -> table28_result_convertible_to_bool_Truth {
        __return.write(
            ({
                table28_result_convertible_to_bool_Ticket::operator_eq(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        ({
            table28_result_convertible_to_bool_Truth::to_bool(
                Rc::new(RefCell::new(
                    ({
                        table28_result_convertible_to_bool_Ticket::operator_eq(
                            (__lhs).clone(),
                            (__rhs).clone(),
                        )
                    }),
                ))
                .as_pointer(),
            )
        })
    },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table28_result_convertible_to_bool_Badge,
    i32,
    equal = |__return, __lhs, __rhs| -> table28_result_convertible_to_bool_Truth {
        __return.write(
            ({
                table28_result_convertible_to_bool_Badge::operator_eq(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        ({
            table28_result_convertible_to_bool_Truth::to_bool(
                Rc::new(RefCell::new(
                    ({
                        table28_result_convertible_to_bool_Badge::operator_eq(
                            (__lhs).clone(),
                            (__rhs).clone(),
                        )
                    }),
                ))
                .as_pointer(),
            )
        })
    },
);
pub fn test_1() {
    let tickets: Value<
        CxxVector<
            table28_result_convertible_to_bool_Ticket,
            CxxStdAllocator<table28_result_convertible_to_bool_Ticket>,
        >,
    > = Rc::new(RefCell::new({
        object!(__v, CxxVector<table28_result_convertible_to_bool_Ticket , CxxStdAllocator<table28_result_convertible_to_bool_Ticket > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ table28_result_convertible_to_bool_Ticket { number : 4 , } , table28_result_convertible_to_bool_Ticket { number : 7 , } , table28_result_convertible_to_bool_Ticket { number : 9 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<table28_result_convertible_to_bool_Ticket >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(( ({ let __tmp_5 : Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket { number : 9 , } )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Ticket , CxxStdAllocator<table28_result_convertible_to_bool_Ticket > >>>()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Ticket , CxxStdAllocator<table28_result_convertible_to_bool_Ticket > >>>()) )); while <RandomAccessIterator<table28_result_convertible_to_bool_Ticket >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparable<table28_result_convertible_to_bool_Ticket >>::is_equal( __it.borrow().iter_deref().bind(), (__tmp_5.as_pointer()).clone().bind(), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) .iter_deref() .with(|__s| __s . number ) == 9 ) );
    assert!(match (Rc::new(RefCell::new(({ let __tmp_7 : Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket { number : 5 , } )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(CxxVector::begin((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Ticket , CxxStdAllocator<table28_result_convertible_to_bool_Ticket > >>>()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Ticket , CxxStdAllocator<table28_result_convertible_to_bool_Ticket > >>>()) )); while <RandomAccessIterator<table28_result_convertible_to_bool_Ticket >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparable<table28_result_convertible_to_bool_Ticket >>::is_equal( __it.borrow().iter_deref().bind(), (__tmp_7.as_pointer()).clone().bind(), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(CxxVector::end((tickets .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Ticket , CxxStdAllocator<table28_result_convertible_to_bool_Ticket > >>>()) )).as_pointer(),) { (__tmp_6, __tmp_8,) => { Cpp17EqualityComparable::is_equal(((__tmp_6 ).clone()).bind::<LvalueRef<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>>(), ((__tmp_8 ).clone()).bind::<LvalueRef<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>>()) } } );
    let badges: Value<
        CxxVector<
            table28_result_convertible_to_bool_Badge,
            CxxStdAllocator<table28_result_convertible_to_bool_Badge>,
        >,
    > = Rc::new(RefCell::new({
        object!(__v, CxxVector<table28_result_convertible_to_bool_Badge , CxxStdAllocator<table28_result_convertible_to_bool_Badge > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ table28_result_convertible_to_bool_Badge { id : 1 , } , table28_result_convertible_to_bool_Badge { id : 2 , } , table28_result_convertible_to_bool_Badge { id : 3 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<table28_result_convertible_to_bool_Badge >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(( ({ let __tmp_9 : Value<i32 > = Rc::new(RefCell::new(2 )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(CxxVector::begin((badges .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Badge , CxxStdAllocator<table28_result_convertible_to_bool_Badge > >>>()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(CxxVector::end((badges .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Badge , CxxStdAllocator<table28_result_convertible_to_bool_Badge > >>>()) )); while <RandomAccessIterator<table28_result_convertible_to_bool_Badge >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparable<i32 >>::is_equal( __it.borrow().iter_deref().bind(), __tmp_9.as_pointer().clone().bind(), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) .iter_deref() .with(|__s| __s . id ) == 2 ) );
    assert!(match (Rc::new(RefCell::new(({ let __tmp_11 : Value<i32 > = Rc::new(RefCell::new(8 )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(CxxVector::begin((badges .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Badge , CxxStdAllocator<table28_result_convertible_to_bool_Badge > >>>()) )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(CxxVector::end((badges .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Badge , CxxStdAllocator<table28_result_convertible_to_bool_Badge > >>>()) )); while <RandomAccessIterator<table28_result_convertible_to_bool_Badge >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparable<i32 >>::is_equal( __it.borrow().iter_deref().bind(), __tmp_11.as_pointer().clone().bind(), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(CxxVector::end((badges .as_pointer() ).bind::<LvalueRef<CxxVector<table28_result_convertible_to_bool_Badge , CxxStdAllocator<table28_result_convertible_to_bool_Badge > >>>()) )).as_pointer(),) { (__tmp_10, __tmp_12,) => { Cpp17EqualityComparable::is_equal(((__tmp_10 ).clone()).bind::<LvalueRef<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>>(), ((__tmp_12 ).clone()).bind::<LvalueRef<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>>()) } } );
}
thread_local!(
    pub static less_calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table29_member_operator_Version,
    is_less = |__lhs, __rhs| {
        ({ table29_member_operator_Version::operator_lt((__lhs).clone(), (__rhs).clone()) })
    },
);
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
        (if <table29_member_operator_Version as LessThanComparable>::is_less(
            old_version.as_pointer().clone().bind(),
            new_version.as_pointer().clone().bind()
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 2)
    );
    assert!(
        (if <table29_member_operator_Version as LessThanComparable>::is_less(
            new_version.as_pointer().clone().bind(),
            old_version.as_pointer().clone().bind()
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 1)
    );
    assert!((less_calls_2.with(|rc| *rc.borrow()) == 2));
    let versions: Value<
        CxxVector<
            table29_member_operator_Version,
            CxxStdAllocator<table29_member_operator_Version>,
        >,
    > = Rc::new(RefCell::new({
        object!(__v, CxxVector<table29_member_operator_Version , CxxStdAllocator<table29_member_operator_Version > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ table29_member_operator_Version { major : 2 , minor : 1 , } , table29_member_operator_Version { major : 1 , minor : 9 , } , table29_member_operator_Version { major : 2 , minor : 0 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<table29_member_operator_Version >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    {
        let mut __tmp_13 = {
            CxxVector::begin((versions.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_member_operator_Version,
                    CxxStdAllocator<table29_member_operator_Version>,
                >,
            >>())
        };
        let __n = CxxVector::end((versions.as_pointer()).bind::<LvalueRef<
            CxxVector<
                table29_member_operator_Version,
                CxxStdAllocator<table29_member_operator_Version>,
            >,
        >>())
        .iter_distance(&__tmp_13);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_13.iter_at(__x), &__tmp_13.iter_at(__y)));
        reorder(__order, |__i| __tmp_13.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (versions.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_member_operator_Version,
                    CxxStdAllocator<table29_member_operator_Version>,
                >,
            >>(),
            0_usize
        )
        .with(|__s| __s.major)
            == 1)
            && (CxxVector::element(
                (versions.as_pointer()).bind::<LvalueRef<
                    CxxVector<
                        table29_member_operator_Version,
                        CxxStdAllocator<table29_member_operator_Version>,
                    >,
                >>(),
                0_usize
            )
            .with(|__s| __s.minor)
                == 9)
    );
    assert!(
        (CxxVector::element(
            (versions.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_member_operator_Version,
                    CxxStdAllocator<table29_member_operator_Version>,
                >,
            >>(),
            1_usize
        )
        .with(|__s| __s.major)
            == 2)
            && (CxxVector::element(
                (versions.as_pointer()).bind::<LvalueRef<
                    CxxVector<
                        table29_member_operator_Version,
                        CxxStdAllocator<table29_member_operator_Version>,
                    >,
                >>(),
                1_usize
            )
            .with(|__s| __s.minor)
                == 0)
    );
    assert!(
        (CxxVector::element(
            (versions.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_member_operator_Version,
                    CxxStdAllocator<table29_member_operator_Version>,
                >,
            >>(),
            2_usize
        )
        .with(|__s| __s.major)
            == 2)
            && (CxxVector::element(
                (versions.as_pointer()).bind::<LvalueRef<
                    CxxVector<
                        table29_member_operator_Version,
                        CxxStdAllocator<table29_member_operator_Version>,
                    >,
                >>(),
                2_usize
            )
            .with(|__s| __s.minor)
                == 1)
    );
    assert!(( {let __it: Value<RandomAccessIterator<table29_member_operator_Version > > = Rc::new(RefCell::new(CxxVector::begin((versions .as_pointer() ).bind::<LvalueRef<CxxVector<table29_member_operator_Version , CxxStdAllocator<table29_member_operator_Version > >>>()) )); let __last: Value<RandomAccessIterator<table29_member_operator_Version > > = Rc::new(RefCell::new(CxxVector::end((versions .as_pointer() ).bind::<LvalueRef<CxxVector<table29_member_operator_Version , CxxStdAllocator<table29_member_operator_Version > >>>()) )); let mut __best = __it.borrow().clone(); if <RandomAccessIterator<table29_member_operator_Version >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) { __it.borrow_mut().iter_inc(); while <RandomAccessIterator<table29_member_operator_Version >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) { if <table29_member_operator_Version  as LessThanComparable>::is_less( __best.iter_deref().bind(), __it.borrow().iter_deref().bind(), ) { __best = __it.borrow().clone(); } __it.borrow_mut().iter_inc(); } } __best} .iter_deref() .with(|__s| __s . minor ) == 1 ) );
    let downloads: Value<
        Map<table29_member_operator_Version, (Value<table29_member_operator_Version>, Value<i32>)>,
    > = Rc::new(RefCell::new(Map::new()));
    match (new_version.as_pointer(),) {
        (__tmp_14,) => ({ (*downloads.borrow_mut()).subscript(__tmp_14, || 0_i32) }),
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_15,) => ({ (*downloads.borrow_mut()).subscript(__tmp_15, || 0_i32) }),
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_16,) => ({ (*downloads.borrow_mut()).subscript(__tmp_16, || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*downloads.borrow()).len() == 2_usize) }));
    assert!(
        ((*(*downloads
            .as_pointer()
            .with(
                |__m: &Map<
                    table29_member_operator_Version,
                    (Value<table29_member_operator_Version>, Value<i32>),
                >| __m.begin()
            )
            .iter_deref()
            .upgrade()
            .deref())
        .1
        .borrow())
            == 3)
    );
    assert!(
        ((match (new_version.as_pointer(),) {
            (__tmp_17,) => {
                ({ (*downloads.borrow_mut()).subscript(__tmp_17, || 0_i32) })
            }
        }
        .read())
            == 8)
    );
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table29_other_operator_shapes_Weight,
    is_less = |__lhs, __rhs| {
        ({
            table29_other_operator_shapes_Weight::operator_lt((__lhs).clone(), {
                (*__rhs.upgrade().deref())
            })
        })
    },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Height {
    #[offset(0)]
    pub millimeters: i32,
}
comparisons!(
    table29_other_operator_shapes_Height,
    is_less = |__lhs, __rhs| { ({ operator_lt_4((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn operator_lt_4(
    lhs: Ptr<table29_other_operator_shapes_Height>,
    rhs: Ptr<table29_other_operator_shapes_Height>,
) -> bool {
    return ({ lhs.with(|__s| __s.millimeters) } < { rhs.with(|__s| __s.millimeters) });
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table29_other_operator_shapes_Depth,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table29_other_operator_shapes_Length,
    is_equal = |__lhs, __rhs| {
        ({ table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({ table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_5() {
    assert!(
        ({
            let __tmp_18: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 3,
                }));
            let __tmp_19: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 5,
                }));
            if <table29_other_operator_shapes_Weight as LessThanComparable>::is_less(
                (__tmp_18.as_pointer()).clone().bind(),
                (__tmp_19.as_pointer()).clone().bind(),
            ) {
                (__tmp_19.as_pointer())
            } else {
                (__tmp_18.as_pointer())
            }
            .with(|__s| __s.grams)
        } == 5)
    );
    assert!(
        ({
            let __tmp_20: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 50,
                }));
            let __tmp_21: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 30,
                }));
            if <table29_other_operator_shapes_Height as LessThanComparable>::is_less(
                (__tmp_20.as_pointer()).clone().bind(),
                (__tmp_21.as_pointer()).clone().bind(),
            ) {
                (__tmp_20.as_pointer())
            } else {
                (__tmp_21.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 30)
    );
    assert!(
        ({
            let __tmp_22: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 7,
                }));
            let __tmp_23: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 4,
                }));
            if <table29_other_operator_shapes_Depth as LessThanComparable>::is_less(
                (__tmp_22.as_pointer()).clone().bind(),
                (__tmp_23.as_pointer()).clone().bind(),
            ) {
                (__tmp_23.as_pointer())
            } else {
                (__tmp_22.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 7)
    );
    assert!(
        ({
            let __tmp_24: Value<table29_other_operator_shapes_Length> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                    meters: 9,
                }));
            let __tmp_25: Value<table29_other_operator_shapes_Length> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                    meters: 2,
                }));
            if <table29_other_operator_shapes_Length as LessThanComparable>::is_less(
                (__tmp_24.as_pointer()).clone().bind(),
                (__tmp_25.as_pointer()).clone().bind(),
            ) {
                (__tmp_24.as_pointer())
            } else {
                (__tmp_25.as_pointer())
            }
            .with(|__s| __s.meters)
        } == 2)
    );
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_bool, LvalueRef<Const<table29_result_convertible_to_bool_Truth >>, bool )]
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
comparisons!(
    table29_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } == {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } != {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } < {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } > {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } <= {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } >= {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32),
            &(({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32),
        ))
    },
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    table29_result_convertible_to_bool_Priority,
    less = |__return, __lhs, __rhs| -> table29_result_convertible_to_bool_Truth {
        __return.write(
            ({
                table29_result_convertible_to_bool_Priority::operator_lt(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        ({
            table29_result_convertible_to_bool_Truth::to_bool(
                Rc::new(RefCell::new(
                    ({
                        table29_result_convertible_to_bool_Priority::operator_lt(
                            (__lhs).clone(),
                            (__rhs).clone(),
                        )
                    }),
                ))
                .as_pointer(),
            )
        })
    },
);
pub fn test_6() {
    assert!(
        ({
            let __tmp_26: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 2,
                }));
            let __tmp_27: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 6,
                }));
            if <table29_result_convertible_to_bool_Priority as LessThanComparable>::is_less(
                (__tmp_26.as_pointer()).clone().bind(),
                (__tmp_27.as_pointer()).clone().bind(),
            ) {
                (__tmp_27.as_pointer())
            } else {
                (__tmp_26.as_pointer())
            }
            .with(|__s| __s.level)
        } == 6)
    );
    assert!(
        ({
            let __tmp_28: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 6,
                }));
            let __tmp_29: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 2,
                }));
            if <table29_result_convertible_to_bool_Priority as LessThanComparable>::is_less(
                (__tmp_28.as_pointer()).clone().bind(),
                (__tmp_29.as_pointer()).clone().bind(),
            ) {
                (__tmp_28.as_pointer())
            } else {
                (__tmp_29.as_pointer())
            }
            .with(|__s| __s.level)
        } == 2)
    );
    let priorities: Value<
        CxxVector<
            table29_result_convertible_to_bool_Priority,
            CxxStdAllocator<table29_result_convertible_to_bool_Priority>,
        >,
    > = Rc::new(RefCell::new({
        object!(__v, CxxVector<table29_result_convertible_to_bool_Priority , CxxStdAllocator<table29_result_convertible_to_bool_Priority > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ table29_result_convertible_to_bool_Priority { level : 5 , } , table29_result_convertible_to_bool_Priority { level : 1 , } , table29_result_convertible_to_bool_Priority { level : 3 , } , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<table29_result_convertible_to_bool_Priority >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    {
        let mut __tmp_30 = {
            CxxVector::begin((priorities.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_result_convertible_to_bool_Priority,
                    CxxStdAllocator<table29_result_convertible_to_bool_Priority>,
                >,
            >>())
        };
        let __n = CxxVector::end((priorities.as_pointer()).bind::<LvalueRef<
            CxxVector<
                table29_result_convertible_to_bool_Priority,
                CxxStdAllocator<table29_result_convertible_to_bool_Priority>,
            >,
        >>())
        .iter_distance(&__tmp_30);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_30.iter_at(__x), &__tmp_30.iter_at(__y)));
        reorder(__order, |__i| __tmp_30.iter_at(__i));
    };
    assert!(
        (CxxVector::element(
            (priorities.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_result_convertible_to_bool_Priority,
                    CxxStdAllocator<table29_result_convertible_to_bool_Priority>,
                >,
            >>(),
            0_usize
        )
        .with(|__s| __s.level)
            == 1)
    );
    assert!(
        (CxxVector::element(
            (priorities.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_result_convertible_to_bool_Priority,
                    CxxStdAllocator<table29_result_convertible_to_bool_Priority>,
                >,
            >>(),
            1_usize
        )
        .with(|__s| __s.level)
            == 3)
    );
    assert!(
        (CxxVector::element(
            (priorities.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    table29_result_convertible_to_bool_Priority,
                    CxxStdAllocator<table29_result_convertible_to_bool_Priority>,
                >,
            >>(),
            2_usize
        )
        .with(|__s| __s.level)
            == 5)
    );
    assert!(( {let __it: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority > > = Rc::new(RefCell::new(CxxVector::begin((priorities .as_pointer() ).bind::<LvalueRef<CxxVector<table29_result_convertible_to_bool_Priority , CxxStdAllocator<table29_result_convertible_to_bool_Priority > >>>()) )); let __last: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority > > = Rc::new(RefCell::new(CxxVector::end((priorities .as_pointer() ).bind::<LvalueRef<CxxVector<table29_result_convertible_to_bool_Priority , CxxStdAllocator<table29_result_convertible_to_bool_Priority > >>>()) )); let mut __best = __it.borrow().clone(); if <RandomAccessIterator<table29_result_convertible_to_bool_Priority >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) { __it.borrow_mut().iter_inc(); while <RandomAccessIterator<table29_result_convertible_to_bool_Priority >  as NotEqualComparable>::is_not_equal( __it.as_pointer().bind(), __last.as_pointer().bind(), ) { if <table29_result_convertible_to_bool_Priority  as LessThanComparable>::is_less( __best.iter_deref().bind(), __it.borrow().iter_deref().bind(), ) { __best = __it.borrow().clone(); } __it.borrow_mut().iter_inc(); } } __best} .iter_deref() .with(|__s| __s . level ) == 5 ) );
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
comparisons!(
    pairs_spec_p3_members_order_pairs_Rank,
    is_less = |__lhs, __rhs| {
        ({ pairs_spec_p3_members_order_pairs_Rank::operator_lt((__lhs).clone(), (__rhs).clone()) })
    },
);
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
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less((low .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>(), (high .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>()) );
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less((high .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>(), (high_later .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>()) );
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less((low .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>(), (high_later .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>()) );
    assert!(!<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less((high .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>(), (low .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>()) );
    assert!(!<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less((high_later .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>(), (high .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>()) );
    assert!(! ( ( <(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less((high .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>(), (low .as_pointer() ).bind::<LvalueRef<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>>()) ) ) );
    assert!(
        ({
            ( (*(*if <(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)  as LessThanComparable>::is_less(low .as_pointer() .clone().bind(), high .as_pointer() .clone().bind()) { high .as_pointer()  } else { low .as_pointer()  } .upgrade().deref()) .1.borrow()) == 0 )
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
pub fn __cpp2rust_init_globals() {
    let _ = less_calls_2.with(|_| ());
}
