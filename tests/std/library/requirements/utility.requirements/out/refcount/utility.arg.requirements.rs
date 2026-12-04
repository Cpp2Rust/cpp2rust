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
pub struct table28_equal_operator_Ticket {
    #[offset(0)]
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<table28_equal_operator_Ticket>) -> bool {
        return ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) });
    }
}
impl Cpp17EqualityComparable for table28_equal_operator_Ticket {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for table28_equal_operator_Ticket {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn test_0() {
    let tickets: Value<Vec<table28_equal_operator_Ticket>> = Rc::new(RefCell::new(Vec::from([
        table28_equal_operator_Ticket { number: 4 },
        table28_equal_operator_Ticket { number: 4 },
        table28_equal_operator_Ticket { number: 7 },
        table28_equal_operator_Ticket { number: 9 },
        table28_equal_operator_Ticket { number: 9 },
    ])));
    assert!(( ({ let __tmp_0 : Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(table28_equal_operator_Ticket { number : 7 , } )); {let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(tickets .decay() .begin() )); let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(tickets .decay() .end() )); while <RandomAccessIterator<table28_equal_operator_Ticket >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__last.as_pointer()), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<table28_equal_operator_Ticket >>::is_equal( LvalueRef::<Const<table28_equal_operator_Ticket >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<table28_equal_operator_Ticket >>::bind((__tmp_0.as_pointer()).clone()), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) .iter_deref() .with(|__s| __s . number ) == 7 ) );
    assert!(match (Rc::new(RefCell::new(({ let __tmp_2 : Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(table28_equal_operator_Ticket { number : 5 , } )); {let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(tickets .decay() .begin() )); let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket > > = Rc::new(RefCell::new(tickets .decay() .end() )); while <RandomAccessIterator<table28_equal_operator_Ticket >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__last.as_pointer()), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparable<table28_equal_operator_Ticket >>::is_equal( LvalueRef::<Const<table28_equal_operator_Ticket >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<table28_equal_operator_Ticket >>::bind((__tmp_2.as_pointer()).clone()), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(tickets .decay() .end() )).as_pointer(),) { (__tmp_1, __tmp_3,) => { Cpp17EqualityComparable::is_equal( LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind((__tmp_1 ).clone()), LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind((__tmp_3 ).clone()), ) } } );
    let last: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(RefCell::new({
        let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(tickets.decay().begin()));
        let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(tickets.decay().end()));
        if <RandomAccessIterator<table28_equal_operator_Ticket >  as Cpp17EqualityComparable>::is_equal( LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__last.as_pointer()), ) { __last.borrow().clone() } else { let mut __write = __it.borrow().clone(); __it.borrow_mut().iter_inc(); while <RandomAccessIterator<table28_equal_operator_Ticket >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_equal_operator_Ticket > >>::bind(__last.as_pointer()), ) { if !<table28_equal_operator_Ticket  as Cpp17EqualityComparable>::is_equal( LvalueRef::<Const<table28_equal_operator_Ticket >>::bind(__write.iter_deref()), LvalueRef::<Const<table28_equal_operator_Ticket >>::bind(__it.borrow().iter_deref()), ) { __write.iter_inc(); __write.iter_deref().write(__it.borrow().iter_deref().read()); } __it.borrow_mut().iter_inc(); } __write.iter_inc(); __write }
    }));
    assert!(((*last.borrow()).iter_distance(&tickets.decay().begin()) == 3_isize));
    assert!(
        ({ { (*tickets.borrow())[1_usize] }.number } == 7)
            && ({ { (*tickets.borrow())[2_usize] }.number } == 9)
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
impl Cpp17EqualityComparable for table28_result_convertible_to_bool_Truth {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                == {
                    (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } == {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl WeaklyEqualityComparableWith for table28_result_convertible_to_bool_Truth {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                != {
                    (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } != {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl LessThanComparable for table28_result_convertible_to_bool_Truth {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                < {
                    (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } < {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl PartiallyOrderedWith for table28_result_convertible_to_bool_Truth {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                < {
                    (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } < {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                > {
                    (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } > {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                <= {
                    (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } <= {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                >= {
                    (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } >= {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl ThreeWayComparable for table28_result_convertible_to_bool_Truth {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32),
            &(({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32),
        ));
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
impl Cpp17EqualityComparable for table28_result_convertible_to_bool_Ticket {
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                table28_result_convertible_to_bool_Ticket::operator_eq(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
        __rhs: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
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
        });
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
impl Cpp17EqualityComparable<i32> for table28_result_convertible_to_bool_Badge {
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Badge>>,
        __rhs: LvalueRef<Const<i32>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                table28_result_convertible_to_bool_Badge::operator_eq(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<table28_result_convertible_to_bool_Badge>>,
        __rhs: LvalueRef<Const<i32>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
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
        });
    }
}
pub fn test_1() {
    let tickets: Value<Vec<table28_result_convertible_to_bool_Ticket>> =
        Rc::new(RefCell::new(Vec::from([
            table28_result_convertible_to_bool_Ticket { number: 4 },
            table28_result_convertible_to_bool_Ticket { number: 7 },
            table28_result_convertible_to_bool_Ticket { number: 9 },
        ])));
    assert!(( ({ let __tmp_4 : Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket { number : 9 , } )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(tickets .decay() .begin() )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(tickets .decay() .end() )); while <RandomAccessIterator<table28_result_convertible_to_bool_Ticket >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(__last.as_pointer()), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparable<table28_result_convertible_to_bool_Ticket >>::is_equal( LvalueRef::<Const<table28_result_convertible_to_bool_Ticket >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<table28_result_convertible_to_bool_Ticket >>::bind((__tmp_4.as_pointer()).clone()), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) .iter_deref() .with(|__s| __s . number ) == 9 ) );
    assert!(match (Rc::new(RefCell::new(({ let __tmp_6 : Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket { number : 5 , } )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(tickets .decay() .begin() )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > > = Rc::new(RefCell::new(tickets .decay() .end() )); while <RandomAccessIterator<table28_result_convertible_to_bool_Ticket >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(__last.as_pointer()), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparable<table28_result_convertible_to_bool_Ticket >>::is_equal( LvalueRef::<Const<table28_result_convertible_to_bool_Ticket >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<table28_result_convertible_to_bool_Ticket >>::bind((__tmp_6.as_pointer()).clone()), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(tickets .decay() .end() )).as_pointer(),) { (__tmp_5, __tmp_7,) => { Cpp17EqualityComparable::is_equal( LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind((__tmp_5 ).clone()), LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind((__tmp_7 ).clone()), ) } } );
    let badges: Value<Vec<table28_result_convertible_to_bool_Badge>> =
        Rc::new(RefCell::new(Vec::from([
            table28_result_convertible_to_bool_Badge { id: 1 },
            table28_result_convertible_to_bool_Badge { id: 2 },
            table28_result_convertible_to_bool_Badge { id: 3 },
        ])));
    assert!(( ({ let __tmp_8 : Value<i32 > = Rc::new(RefCell::new(2 )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(badges .decay() .begin() )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(badges .decay() .end() )); while <RandomAccessIterator<table28_result_convertible_to_bool_Badge >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(__last.as_pointer()), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparable<i32 >>::is_equal( LvalueRef::<Const<table28_result_convertible_to_bool_Badge >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<i32 >>::bind(__tmp_8.as_pointer().clone()), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) .iter_deref() .with(|__s| __s . id ) == 2 ) );
    assert!(match (Rc::new(RefCell::new(({ let __tmp_10 : Value<i32 > = Rc::new(RefCell::new(8 )); {let __it: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(badges .decay() .begin() )); let __last: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge > > = Rc::new(RefCell::new(badges .decay() .end() )); while <RandomAccessIterator<table28_result_convertible_to_bool_Badge >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(__last.as_pointer()), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparable<i32 >>::is_equal( LvalueRef::<Const<table28_result_convertible_to_bool_Badge >>::bind(__it.borrow().iter_deref()), LvalueRef::<Const<i32 >>::bind(__tmp_10.as_pointer().clone()), ) { __it.borrow_mut().iter_inc(); } __it.borrow().clone()}  }) )).as_pointer(), Rc::new(RefCell::new(badges .decay() .end() )).as_pointer(),) { (__tmp_9, __tmp_11,) => { Cpp17EqualityComparable::is_equal( LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind((__tmp_9 ).clone()), LvalueRef::<Const<RandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind((__tmp_11 ).clone()), ) } } );
}
thread_local!(
    pub static less_calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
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
impl LessThanComparable for table29_member_operator_Version {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_member_operator_Version>>,
        __rhs: LvalueRef<Const<table29_member_operator_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ table29_member_operator_Version::operator_lt((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_member_operator_Version>>,
        __rhs: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            table29_member_operator_Version::operator_lt((__lhs).clone(), (__rhs).clone())
        });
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
        (if <table29_member_operator_Version as LessThanComparable>::is_less(
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                old_version.as_pointer().clone()
            ),
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                new_version.as_pointer().clone()
            ),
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
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                new_version.as_pointer().clone()
            ),
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                old_version.as_pointer().clone()
            ),
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 1)
    );
    assert!((less_calls_2.with(|rc| *rc.borrow()) == 2));
    let versions: Value<Vec<table29_member_operator_Version>> = Rc::new(RefCell::new(Vec::from([
        table29_member_operator_Version { major: 2, minor: 1 },
        table29_member_operator_Version { major: 1, minor: 9 },
        table29_member_operator_Version { major: 2, minor: 0 },
    ])));
    {
        let mut __tmp_12 = { versions.decay().begin() };
        let __n = versions.decay().end().iter_distance(&__tmp_12);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_12.iter_at(__x), &__tmp_12.iter_at(__y)));
        reorder(__order, |__i| __tmp_12.iter_at(__i));
    };
    assert!(
        ({ { (*versions.borrow())[0_usize] }.major } == 1)
            && ({ { (*versions.borrow())[0_usize] }.minor } == 9)
    );
    assert!(
        ({ { (*versions.borrow())[1_usize] }.major } == 2)
            && ({ { (*versions.borrow())[1_usize] }.minor } == 0)
    );
    assert!(
        ({ { (*versions.borrow())[2_usize] }.major } == 2)
            && ({ { (*versions.borrow())[2_usize] }.minor } == 1)
    );
    assert!(( {let __it: Value<RandomAccessIterator<table29_member_operator_Version > > = Rc::new(RefCell::new(versions .decay() .begin() )); let __last: Value<RandomAccessIterator<table29_member_operator_Version > > = Rc::new(RefCell::new(versions .decay() .end() )); let mut __best = __it.borrow().clone(); if <RandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__last.as_pointer()), ) { __it.borrow_mut().iter_inc(); while <RandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__last.as_pointer()), ) { if <table29_member_operator_Version  as LessThanComparable>::is_less( LvalueRef::<Const<table29_member_operator_Version >>::bind(__best.iter_deref()), LvalueRef::<Const<table29_member_operator_Version >>::bind(__it.borrow().iter_deref()), ) { __best = __it.borrow().clone(); } __it.borrow_mut().iter_inc(); } } __best} .iter_deref() .with(|__s| __s . minor ) == 1 ) );
    let downloads: Value<
        Map<table29_member_operator_Version, (Value<table29_member_operator_Version>, Value<i32>)>,
    > = Rc::new(RefCell::new(Map::new()));
    match (new_version.as_pointer(),) {
        (__tmp_13,) => ({ (*downloads.borrow_mut()).subscript(__tmp_13, || 0_i32) }),
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_14,) => ({ (*downloads.borrow_mut()).subscript(__tmp_14, || 0_i32) }),
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_15,) => ({ (*downloads.borrow_mut()).subscript(__tmp_15, || 0_i32) }),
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
            (__tmp_16,) => {
                ({ (*downloads.borrow_mut()).subscript(__tmp_16, || 0_i32) })
            }
        }
        .read())
            == 8)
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
impl LessThanComparable for table29_other_operator_shapes_Weight {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                table29_other_operator_shapes_Weight::operator_lt((__lhs).clone(), {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            table29_other_operator_shapes_Weight::operator_lt((__lhs).clone(), {
                (*__rhs.upgrade().deref())
            })
        });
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
#[byte_size(4)]
pub struct table29_other_operator_shapes_Height {
    #[offset(0)]
    pub millimeters: i32,
}
impl LessThanComparable for table29_other_operator_shapes_Height {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_4((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_4((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_lt_4(
    lhs: Ptr<table29_other_operator_shapes_Height>,
    rhs: Ptr<table29_other_operator_shapes_Height>,
) -> bool {
    return ({ lhs.with(|__s| __s.millimeters) } < { rhs.with(|__s| __s.millimeters) });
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
impl LessThanComparable for table29_other_operator_shapes_Depth {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
}
impl PartiallyOrderedWith for table29_other_operator_shapes_Depth {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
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
impl Cpp17EqualityComparable for table29_other_operator_shapes_Length {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl WeaklyEqualityComparableWith for table29_other_operator_shapes_Length {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({
                table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for table29_other_operator_shapes_Length {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
}
impl PartiallyOrderedWith for table29_other_operator_shapes_Length {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
}
impl ThreeWayComparable for table29_other_operator_shapes_Length {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
        });
    }
}
pub fn test_5() {
    assert!(
        ({
            let __tmp_17: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 3,
                }));
            let __tmp_18: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 5,
                }));
            if <table29_other_operator_shapes_Weight as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_other_operator_shapes_Weight>>::bind(
                    (__tmp_17.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_other_operator_shapes_Weight>>::bind(
                    (__tmp_18.as_pointer()).clone(),
                ),
            ) {
                (__tmp_18.as_pointer())
            } else {
                (__tmp_17.as_pointer())
            }
            .with(|__s| __s.grams)
        } == 5)
    );
    assert!(
        ({
            let __tmp_19: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 50,
                }));
            let __tmp_20: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 30,
                }));
            if <table29_other_operator_shapes_Height as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_other_operator_shapes_Height>>::bind(
                    (__tmp_19.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_other_operator_shapes_Height>>::bind(
                    (__tmp_20.as_pointer()).clone(),
                ),
            ) {
                (__tmp_19.as_pointer())
            } else {
                (__tmp_20.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 30)
    );
    assert!(
        ({
            let __tmp_21: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 7,
                }));
            let __tmp_22: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 4,
                }));
            if <table29_other_operator_shapes_Depth as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_other_operator_shapes_Depth>>::bind(
                    (__tmp_21.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_other_operator_shapes_Depth>>::bind(
                    (__tmp_22.as_pointer()).clone(),
                ),
            ) {
                (__tmp_22.as_pointer())
            } else {
                (__tmp_21.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 7)
    );
    assert!(
        ({
            let __tmp_23: Value<table29_other_operator_shapes_Length> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                    meters: 9,
                }));
            let __tmp_24: Value<table29_other_operator_shapes_Length> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                    meters: 2,
                }));
            if <table29_other_operator_shapes_Length as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_other_operator_shapes_Length>>::bind(
                    (__tmp_23.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_other_operator_shapes_Length>>::bind(
                    (__tmp_24.as_pointer()).clone(),
                ),
            ) {
                (__tmp_23.as_pointer())
            } else {
                (__tmp_24.as_pointer())
            }
            .with(|__s| __s.meters)
        } == 2)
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
impl Cpp17EqualityComparable for table29_result_convertible_to_bool_Truth {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                == {
                    (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } == {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl WeaklyEqualityComparableWith for table29_result_convertible_to_bool_Truth {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                != {
                    (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } != {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl LessThanComparable for table29_result_convertible_to_bool_Truth {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                < {
                    (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } < {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl PartiallyOrderedWith for table29_result_convertible_to_bool_Truth {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                < {
                    (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } < {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                > {
                    (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } > {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                <= {
                    (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } <= {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) }
                >= {
                    (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) })
                        as i32)
                }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32)
        } >= {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl ThreeWayComparable for table29_result_convertible_to_bool_Truth {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32),
            &(({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32),
        ));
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
impl LessThanComparable for table29_result_convertible_to_bool_Priority {
    type Result = table29_result_convertible_to_bool_Truth;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                table29_result_convertible_to_bool_Priority::operator_lt(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
        __rhs: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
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
        });
    }
}
pub fn test_6() {
    assert!(
        ({
            let __tmp_25: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 2,
                }));
            let __tmp_26: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 6,
                }));
            if <table29_result_convertible_to_bool_Priority as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_result_convertible_to_bool_Priority>>::bind(
                    (__tmp_25.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_result_convertible_to_bool_Priority>>::bind(
                    (__tmp_26.as_pointer()).clone(),
                ),
            ) {
                (__tmp_26.as_pointer())
            } else {
                (__tmp_25.as_pointer())
            }
            .with(|__s| __s.level)
        } == 6)
    );
    assert!(
        ({
            let __tmp_27: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 6,
                }));
            let __tmp_28: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 2,
                }));
            if <table29_result_convertible_to_bool_Priority as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_result_convertible_to_bool_Priority>>::bind(
                    (__tmp_27.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_result_convertible_to_bool_Priority>>::bind(
                    (__tmp_28.as_pointer()).clone(),
                ),
            ) {
                (__tmp_27.as_pointer())
            } else {
                (__tmp_28.as_pointer())
            }
            .with(|__s| __s.level)
        } == 2)
    );
    let priorities: Value<Vec<table29_result_convertible_to_bool_Priority>> =
        Rc::new(RefCell::new(Vec::from([
            table29_result_convertible_to_bool_Priority { level: 5 },
            table29_result_convertible_to_bool_Priority { level: 1 },
            table29_result_convertible_to_bool_Priority { level: 3 },
        ])));
    {
        let mut __tmp_29 = { priorities.decay().begin() };
        let __n = priorities.decay().end().iter_distance(&__tmp_29);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_29.iter_at(__x), &__tmp_29.iter_at(__y)));
        reorder(__order, |__i| __tmp_29.iter_at(__i));
    };
    assert!(({ { (*priorities.borrow())[0_usize] }.level } == 1));
    assert!(({ { (*priorities.borrow())[1_usize] }.level } == 3));
    assert!(({ { (*priorities.borrow())[2_usize] }.level } == 5));
    assert!(( {let __it: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority > > = Rc::new(RefCell::new(priorities .decay() .begin() )); let __last: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority > > = Rc::new(RefCell::new(priorities .decay() .end() )); let mut __best = __it.borrow().clone(); if <RandomAccessIterator<table29_result_convertible_to_bool_Priority >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(__last.as_pointer()), ) { __it.borrow_mut().iter_inc(); while <RandomAccessIterator<table29_result_convertible_to_bool_Priority >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(__last.as_pointer()), ) { if <table29_result_convertible_to_bool_Priority  as LessThanComparable>::is_less( LvalueRef::<Const<table29_result_convertible_to_bool_Priority >>::bind(__best.iter_deref()), LvalueRef::<Const<table29_result_convertible_to_bool_Priority >>::bind(__it.borrow().iter_deref()), ) { __best = __it.borrow().clone(); } __it.borrow_mut().iter_inc(); } } __best} .iter_deref() .with(|__s| __s . level ) == 5 ) );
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
impl LessThanComparable for pairs_spec_p3_members_order_pairs_Rank {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                pairs_spec_p3_members_order_pairs_Rank::operator_lt(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            pairs_spec_p3_members_order_pairs_Rank::operator_lt((__lhs).clone(), (__rhs).clone())
        });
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
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), ) );
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high_later .as_pointer() ), ) );
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high_later .as_pointer() ), ) );
    assert!(!<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), ) );
    assert!(!<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high_later .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), ) );
    assert!(! ( ( <(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), ) ) ) );
    assert!(
        ({
            ( (*(*if <(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)  as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) >>::bind(low .as_pointer() .clone()), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) >>::bind(high .as_pointer() .clone()), ) { high .as_pointer()  } else { low .as_pointer()  } .upgrade().deref()) .1.borrow()) == 0 )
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
