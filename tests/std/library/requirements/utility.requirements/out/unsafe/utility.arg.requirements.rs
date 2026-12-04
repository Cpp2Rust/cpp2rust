extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl Cpp17EqualityComparableUnsafe for table28_equal_operator_Ticket {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_equal_operator_Ticket);
        let __rhs = (__rhs.as_ptr() as *const table28_equal_operator_Ticket);
        __return.write(
            (unsafe { table28_equal_operator_Ticket::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_equal_operator_Ticket);
        let __rhs = (__rhs.as_ptr() as *const table28_equal_operator_Ticket);
        return (unsafe { table28_equal_operator_Ticket::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for table28_equal_operator_Ticket {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_equal_operator_Ticket);
        let __rhs = (__rhs.as_ptr() as *const table28_equal_operator_Ticket);
        __return.write(
            !(unsafe { table28_equal_operator_Ticket::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
        __rhs: LvalueRefUnsafe<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_equal_operator_Ticket);
        let __rhs = (__rhs.as_ptr() as *const table28_equal_operator_Ticket);
        return !(unsafe {
            table28_equal_operator_Ticket::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
pub unsafe fn test_0() {
    let mut tickets: Vec<table28_equal_operator_Ticket> = Vec::from([
        table28_equal_operator_Ticket { number: 4 },
        table28_equal_operator_Ticket { number: 4 },
        table28_equal_operator_Ticket { number: 7 },
        table28_equal_operator_Ticket { number: 9 },
        table28_equal_operator_Ticket { number: 9 },
    ]);
    assert!(( ( ( * { let mut __tmp_0 = { tickets .begin()  };let mut __tmp_1 = { tickets .end()  }; let mut __it = (__tmp_0 ).clone(); while <UnsafeRandomAccessIterator<table28_equal_operator_Ticket >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__tmp_1 ), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparableUnsafe<table28_equal_operator_Ticket >>::is_equal( LvalueRefUnsafe::<Const<table28_equal_operator_Ticket >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<table28_equal_operator_Ticket >>::bind(&(table28_equal_operator_Ticket { number : 7 , } )), ) { __it.iter_inc(); } __it } .iter_deref() ) . number ) == ( 7 ) ) );
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket>>>::bind(
            &{
                let mut __tmp_2 = { tickets.begin() };
                let mut __tmp_3 = { tickets.end() };
                let mut __it = (__tmp_2).clone();
                while <UnsafeRandomAccessIterator<table28_equal_operator_Ticket >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__tmp_3 ), ) && !<table28_equal_operator_Ticket  as Cpp17EqualityComparableUnsafe<table28_equal_operator_Ticket >>::is_equal( LvalueRefUnsafe::<Const<table28_equal_operator_Ticket >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<table28_equal_operator_Ticket >>::bind(&(table28_equal_operator_Ticket { number : 5 , } )), ) { __it.iter_inc(); }
                __it
            }
        ),
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket>>>::bind(
            &tickets.end()
        ),
    ));
    let mut last: UnsafeRandomAccessIterator<table28_equal_operator_Ticket> = {
        let mut __tmp_4 = { tickets.begin() };
        let mut __tmp_5 = { tickets.end() };
        if <UnsafeRandomAccessIterator<table28_equal_operator_Ticket >  as Cpp17EqualityComparableUnsafe>::is_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__tmp_4 ), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__tmp_5 ), ) { (__tmp_5 ).clone() } else { let mut __write = __tmp_4 .clone(); let mut __it = (__tmp_4 ).clone(); __it.iter_inc(); while <UnsafeRandomAccessIterator<table28_equal_operator_Ticket >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_equal_operator_Ticket > >>::bind(&__tmp_5 ), ) { if !<table28_equal_operator_Ticket  as Cpp17EqualityComparableUnsafe>::is_equal( LvalueRefUnsafe::<Const<table28_equal_operator_Ticket >>::bind(__write.iter_deref()), LvalueRefUnsafe::<Const<table28_equal_operator_Ticket >>::bind(__it.iter_deref()), ) { __write.iter_inc(); *__write.iter_deref() = (*__it.iter_deref()).clone(); } __it.iter_inc(); } __write.iter_inc(); __write }
    };
    assert!(((last.iter_distance(&tickets.begin())) == (3_isize)));
    assert!(((tickets[(1_usize)].number) == (7)) && ((tickets[(2_usize)].number) == (9)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(to_bool, LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth >>, bool )]
pub struct table28_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
impl Cpp17EqualityComparableUnsafe for table28_result_convertible_to_bool_Truth {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                == ((unsafe {
                    table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            == ((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl WeaklyEqualityComparableWithUnsafe for table28_result_convertible_to_bool_Truth {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                != ((unsafe {
                    table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            != ((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl LessThanComparableUnsafe for table28_result_convertible_to_bool_Truth {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                < ((unsafe {
                    table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            < ((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl PartiallyOrderedWithUnsafe for table28_result_convertible_to_bool_Truth {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                < ((unsafe {
                    table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            < ((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                > ((unsafe {
                    table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            > ((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                <= ((unsafe {
                    table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            <= ((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                >= ((unsafe {
                    table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            >= ((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl ThreeWayComparableUnsafe for table28_result_convertible_to_bool_Truth {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Truth>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32),
            &((unsafe { table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32),
        ));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl Cpp17EqualityComparableUnsafe for table28_result_convertible_to_bool_Ticket {
    type EqualResult = table28_result_convertible_to_bool_Truth;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Ticket>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Ticket>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        __return.write(
            (unsafe {
                table28_result_convertible_to_bool_Ticket::operator_eq(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Ticket>>,
        __rhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        let __rhs = (__rhs.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        return (unsafe {
            table28_result_convertible_to_bool_Truth::to_bool(
                &(unsafe {
                    table28_result_convertible_to_bool_Ticket::operator_eq(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl Cpp17EqualityComparableUnsafe<i32> for table28_result_convertible_to_bool_Badge {
    type EqualResult = table28_result_convertible_to_bool_Truth;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Badge>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Badge);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return.write(
            (unsafe {
                table28_result_convertible_to_bool_Badge::operator_eq(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<table28_result_convertible_to_bool_Badge>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table28_result_convertible_to_bool_Badge);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return (unsafe {
            table28_result_convertible_to_bool_Truth::to_bool(
                &(unsafe {
                    table28_result_convertible_to_bool_Badge::operator_eq(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        });
    }
}
pub unsafe fn test_1() {
    let mut tickets: Vec<table28_result_convertible_to_bool_Ticket> = Vec::from([
        table28_result_convertible_to_bool_Ticket { number: 4 },
        table28_result_convertible_to_bool_Ticket { number: 7 },
        table28_result_convertible_to_bool_Ticket { number: 9 },
    ]);
    assert!(( ( ( * { let mut __tmp_6 = { tickets .begin()  };let mut __tmp_7 = { tickets .end()  }; let mut __it = (__tmp_6 ).clone(); while <UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(&__tmp_7 ), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparableUnsafe<table28_result_convertible_to_bool_Ticket >>::is_equal( LvalueRefUnsafe::<Const<table28_result_convertible_to_bool_Ticket >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<table28_result_convertible_to_bool_Ticket >>::bind(&(table28_result_convertible_to_bool_Ticket { number : 9 , } )), ) { __it.iter_inc(); } __it } .iter_deref() ) . number ) == ( 9 ) ) );
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<
            Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket>>,
        >::bind(&{
            let mut __tmp_8 = { tickets.begin() };
            let mut __tmp_9 = { tickets.end() };
            let mut __it = (__tmp_8).clone();
            while <UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket > >>::bind(&__tmp_9 ), ) && !<table28_result_convertible_to_bool_Ticket  as Cpp17EqualityComparableUnsafe<table28_result_convertible_to_bool_Ticket >>::is_equal( LvalueRefUnsafe::<Const<table28_result_convertible_to_bool_Ticket >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<table28_result_convertible_to_bool_Ticket >>::bind(&(table28_result_convertible_to_bool_Ticket { number : 5 , } )), ) { __it.iter_inc(); }
            __it
        }),
        LvalueRefUnsafe::<
            Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Ticket>>,
        >::bind(&tickets.end()),
    ));
    let mut badges: Vec<table28_result_convertible_to_bool_Badge> = Vec::from([
        table28_result_convertible_to_bool_Badge { id: 1 },
        table28_result_convertible_to_bool_Badge { id: 2 },
        table28_result_convertible_to_bool_Badge { id: 3 },
    ]);
    assert!(( ( ( * { let mut __tmp_10 = { badges .begin()  };let mut __tmp_11 = { badges .end()  }; let mut __it = (__tmp_10 ).clone(); while <UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(&__tmp_11 ), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparableUnsafe<i32 >>::is_equal( LvalueRefUnsafe::<Const<table28_result_convertible_to_bool_Badge >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<i32 >>::bind(&2 ), ) { __it.iter_inc(); } __it } .iter_deref() ) . id ) == ( 2 ) ) );
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<
            Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge>>,
        >::bind(&{
            let mut __tmp_12 = { badges.begin() };
            let mut __tmp_13 = { badges.end() };
            let mut __it = (__tmp_12).clone();
            while <UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge > >>::bind(&__tmp_13 ), ) && !<table28_result_convertible_to_bool_Badge  as Cpp17EqualityComparableUnsafe<i32 >>::is_equal( LvalueRefUnsafe::<Const<table28_result_convertible_to_bool_Badge >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<i32 >>::bind(&8 ), ) { __it.iter_inc(); }
            __it
        }),
        LvalueRefUnsafe::<
            Const<UnsafeRandomAccessIterator<table28_result_convertible_to_bool_Badge>>,
        >::bind(&badges.end()),
    ));
}
pub static mut less_calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl LessThanComparableUnsafe for table29_member_operator_Version {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
        __rhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_member_operator_Version);
        let __rhs = (__rhs.as_ptr() as *const table29_member_operator_Version);
        __return.write(
            (unsafe { table29_member_operator_Version::operator_lt(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
        __rhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_member_operator_Version);
        let __rhs = (__rhs.as_ptr() as *const table29_member_operator_Version);
        return (unsafe {
            table29_member_operator_Version::operator_lt(&raw const (*__lhs), __rhs)
        });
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
            if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
            ) {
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
            if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
            ) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2)) == (2)));
    let mut versions: Vec<table29_member_operator_Version> = Vec::from([
        table29_member_operator_Version { major: 2, minor: 1 },
        table29_member_operator_Version { major: 1, minor: 9 },
        table29_member_operator_Version { major: 2, minor: 0 },
    ]);
    {
        let mut __tmp_14 = { versions.begin() };
        let __n = versions.end().iter_distance(&__tmp_14);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_14.iter_at(__x) as *const table29_member_operator_Version;
            let __b = __tmp_14.iter_at(__y) as *const table29_member_operator_Version;
            if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_14.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_14.iter_at(__i), __v);
        }
    };
    assert!(((versions[(0_usize)].major) == (1)) && ((versions[(0_usize)].minor) == (9)));
    assert!(((versions[(1_usize)].major) == (2)) && ((versions[(1_usize)].minor) == (0)));
    assert!(((versions[(2_usize)].major) == (2)) && ((versions[(2_usize)].minor) == (1)));
    assert!(( ( ( * { let mut __tmp_15 = { versions .begin()  };let mut __tmp_16 = { versions .end()  }; let mut __best = __tmp_15 .clone(); if <UnsafeRandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__tmp_15 ), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__tmp_16 ), ) { let mut __it = (__tmp_15 ).clone(); __it.iter_inc(); while <UnsafeRandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__tmp_16 ), ) { if <table29_member_operator_Version  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<table29_member_operator_Version >>::bind(__best.iter_deref()), LvalueRefUnsafe::<Const<table29_member_operator_Version >>::bind(__it.iter_deref()), ) { __best = __it.clone(); } __it.iter_inc(); } } __best } .iter_deref() ) . minor ) == ( 1 ) ) );
    let mut downloads: UnsafeMap<
        table29_member_operator_Version,
        (table29_member_operator_Version, i32),
    > = UnsafeMap::new();
    (*downloads.subscript(&new_version, || 0_i32)) = 7;
    (*downloads.subscript(&old_version, || 0_i32)) = 3;
    (*downloads.subscript(&new_version, || 0_i32)) += 1;
    assert!(((downloads.len()) == (2_usize)));
    assert!((((*downloads.begin().iter_deref()).1) == (3)));
    assert!(((*downloads.subscript(&new_version, || 0_i32)) == (8)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl LessThanComparableUnsafe for table29_other_operator_shapes_Weight {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        __return.write(
            (unsafe {
                table29_other_operator_shapes_Weight::operator_lt(&raw const (*__lhs), (*__rhs))
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        return (unsafe {
            table29_other_operator_shapes_Weight::operator_lt(&raw const (*__lhs), (*__rhs))
        });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct table29_other_operator_shapes_Height {
    pub millimeters: i32,
}
impl LessThanComparableUnsafe for table29_other_operator_shapes_Height {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Height);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Height);
        __return.write(
            (unsafe {
                let _lhs: *const table29_other_operator_shapes_Height = __lhs;
                operator_lt_4(_lhs, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Height);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Height);
        return (unsafe {
            let _lhs: *const table29_other_operator_shapes_Height = __lhs;
            operator_lt_4(_lhs, __rhs)
        });
    }
}
pub unsafe fn operator_lt_4(
    lhs: *const table29_other_operator_shapes_Height,
    rhs: *const table29_other_operator_shapes_Height,
) -> bool {
    return (((*lhs).millimeters) < ((*rhs).millimeters));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl LessThanComparableUnsafe for table29_other_operator_shapes_Depth {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for table29_other_operator_shapes_Depth {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_gt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_gt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_lteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_lteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_gteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_gteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(
        this: *const Self,
        _a0: *const table29_other_operator_shapes_Length,
    ) -> bool {
        return (((*this).meters) == ((*_a0).meters));
    }
}
impl Cpp17EqualityComparableUnsafe for table29_other_operator_shapes_Length {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(
            (unsafe {
                table29_other_operator_shapes_Length::operator_eq(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return (unsafe {
            table29_other_operator_shapes_Length::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for table29_other_operator_shapes_Length {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(
            !(unsafe {
                table29_other_operator_shapes_Length::operator_eq(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return !(unsafe {
            table29_other_operator_shapes_Length::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl LessThanComparableUnsafe for table29_other_operator_shapes_Length {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for table29_other_operator_shapes_Length {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(libcc2rs::is_gt(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return libcc2rs::is_gt(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(libcc2rs::is_lteq(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return libcc2rs::is_lteq(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        __return.write(libcc2rs::is_gteq(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return libcc2rs::is_gteq(
            (unsafe {
                table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl ThreeWayComparableUnsafe for table29_other_operator_shapes_Length {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Length>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Length);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Length);
        return (unsafe {
            table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
        });
    }
}
pub unsafe fn test_5() {
    assert!(
        (({
            let mut __tmp_17: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 3 };
            let mut __tmp_18: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 5 };
            (*{
                let __a: *const _ = (&mut __tmp_17);
                let __b: *const _ = (&mut __tmp_18);
                if <table29_other_operator_shapes_Weight as LessThanComparableUnsafe>::is_less(
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Weight>>::bind(__a),
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Weight>>::bind(__b),
                ) {
                    __b
                } else {
                    __a
                }
            })
            .grams
        }) == (5))
    );
    assert!(
        (({
            let mut __tmp_19: table29_other_operator_shapes_Height =
                table29_other_operator_shapes_Height { millimeters: 30 };
            let mut __tmp_20: table29_other_operator_shapes_Height =
                table29_other_operator_shapes_Height { millimeters: 50 };
            (*{
                let __a: *const _ = (&mut __tmp_19);
                let __b: *const _ = (&mut __tmp_20);
                if <table29_other_operator_shapes_Height as LessThanComparableUnsafe>::is_less(
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Height>>::bind(__b),
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Height>>::bind(__a),
                ) {
                    __b
                } else {
                    __a
                }
            })
            .millimeters
        }) == (30))
    );
    assert!(
        (({
            let mut __tmp_21: table29_other_operator_shapes_Depth =
                table29_other_operator_shapes_Depth { millimeters: 7 };
            let mut __tmp_22: table29_other_operator_shapes_Depth =
                table29_other_operator_shapes_Depth { millimeters: 4 };
            (*{
                let __a: *const _ = (&mut __tmp_21);
                let __b: *const _ = (&mut __tmp_22);
                if <table29_other_operator_shapes_Depth as LessThanComparableUnsafe>::is_less(
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Depth>>::bind(__a),
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Depth>>::bind(__b),
                ) {
                    __b
                } else {
                    __a
                }
            })
            .millimeters
        }) == (7))
    );
    assert!(
        (({
            let mut __tmp_23: table29_other_operator_shapes_Length =
                table29_other_operator_shapes_Length { meters: 2 };
            let mut __tmp_24: table29_other_operator_shapes_Length =
                table29_other_operator_shapes_Length { meters: 9 };
            (*{
                let __a: *const _ = (&mut __tmp_23);
                let __b: *const _ = (&mut __tmp_24);
                if <table29_other_operator_shapes_Length as LessThanComparableUnsafe>::is_less(
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Length>>::bind(__b),
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Length>>::bind(__a),
                ) {
                    __b
                } else {
                    __a
                }
            })
            .meters
        }) == (2))
    );
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(to_bool, LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth >>, bool )]
pub struct table29_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
impl Cpp17EqualityComparableUnsafe for table29_result_convertible_to_bool_Truth {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                == ((unsafe {
                    table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            == ((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl WeaklyEqualityComparableWithUnsafe for table29_result_convertible_to_bool_Truth {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                != ((unsafe {
                    table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            != ((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl LessThanComparableUnsafe for table29_result_convertible_to_bool_Truth {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                < ((unsafe {
                    table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            < ((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl PartiallyOrderedWithUnsafe for table29_result_convertible_to_bool_Truth {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                < ((unsafe {
                    table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            < ((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                > ((unsafe {
                    table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            > ((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                <= ((unsafe {
                    table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            <= ((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        __return.write(
            (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32)
                >= ((unsafe {
                    table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs))
                }) as i32)),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
            as i32)
            >= ((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32));
    }
}
impl ThreeWayComparableUnsafe for table29_result_convertible_to_bool_Truth {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Truth>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) })
                as i32),
            &((unsafe { table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) })
                as i32),
        ));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl LessThanComparableUnsafe for table29_result_convertible_to_bool_Priority {
    type Result = table29_result_convertible_to_bool_Truth;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Priority>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Priority>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        __return.write(
            (unsafe {
                table29_result_convertible_to_bool_Priority::operator_lt(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Priority>>,
        __rhs: LvalueRefUnsafe<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        let __rhs = (__rhs.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        return (unsafe {
            table29_result_convertible_to_bool_Truth::to_bool(
                &(unsafe {
                    table29_result_convertible_to_bool_Priority::operator_lt(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        });
    }
}
pub unsafe fn test_6() {
    assert!(
        (({
            let mut __tmp_25: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 2 };
            let mut __tmp_26: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 6 };
            ( * {let __a: *const _ = (& mut __tmp_25); let __b: *const _ = (& mut __tmp_26); if <table29_result_convertible_to_bool_Priority  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__a), LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__b), ) { __b } else { __a }} ) . level
        }) == (6))
    );
    assert!(
        (({
            let mut __tmp_27: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 2 };
            let mut __tmp_28: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 6 };
            ( * {let __a: *const _ = (& mut __tmp_27); let __b: *const _ = (& mut __tmp_28); if <table29_result_convertible_to_bool_Priority  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__b), LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__a), ) { __b } else { __a }} ) . level
        }) == (2))
    );
    let mut priorities: Vec<table29_result_convertible_to_bool_Priority> = Vec::from([
        table29_result_convertible_to_bool_Priority { level: 5 },
        table29_result_convertible_to_bool_Priority { level: 1 },
        table29_result_convertible_to_bool_Priority { level: 3 },
    ]);
    {
        let mut __tmp_29 = { priorities.begin() };
        let __n = priorities.end().iter_distance(&__tmp_29);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| { let __a = __tmp_29 .iter_at(__x) as *const table29_result_convertible_to_bool_Priority ; let __b = __tmp_29 .iter_at(__y) as *const table29_result_convertible_to_bool_Priority ; if <table29_result_convertible_to_bool_Priority  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__a), LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__b), ) { std::cmp::Ordering::Less } else if <table29_result_convertible_to_bool_Priority  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__b), LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__a), ) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal } });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_29.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_29.iter_at(__i), __v);
        }
    };
    assert!(((priorities[(0_usize)].level) == (1)));
    assert!(((priorities[(1_usize)].level) == (3)));
    assert!(((priorities[(2_usize)].level) == (5)));
    assert!(( ( ( * { let mut __tmp_30 = { priorities .begin()  };let mut __tmp_31 = { priorities .end()  }; let mut __best = __tmp_30 .clone(); if <UnsafeRandomAccessIterator<table29_result_convertible_to_bool_Priority >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(&__tmp_30 ), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(&__tmp_31 ), ) { let mut __it = (__tmp_30 ).clone(); __it.iter_inc(); while <UnsafeRandomAccessIterator<table29_result_convertible_to_bool_Priority >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_result_convertible_to_bool_Priority > >>::bind(&__tmp_31 ), ) { if <table29_result_convertible_to_bool_Priority  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__best.iter_deref()), LvalueRefUnsafe::<Const<table29_result_convertible_to_bool_Priority >>::bind(__it.iter_deref()), ) { __best = __it.clone(); } __it.iter_inc(); } } __best } .iter_deref() ) . level ) == ( 5 ) ) );
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl LessThanComparableUnsafe for pairs_spec_p3_members_order_pairs_Rank {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let __rhs = (__rhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        __return.write(
            (unsafe {
                pairs_spec_p3_members_order_pairs_Rank::operator_lt(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let __rhs = (__rhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        return (unsafe {
            pairs_spec_p3_members_order_pairs_Rank::operator_lt(&raw const (*__lhs), __rhs)
        });
    }
}
pub unsafe fn test_7() {
    let mut low: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 1 }), 9);
    let mut high: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 0);
    let mut high_later: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 5);
    assert!(
        <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
        )
    );
    assert!(
        <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(
                &high_later
            ),
        )
    );
    assert!(
        <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(
                &high_later
            ),
        )
    );
    assert!(
        !<(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
        )
    );
    assert!(
        !<(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(
                &high_later
            ),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
        )
    );
    assert!(
        !(<(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
        ))
    );
    assert!(
        (((*{
            let __a: *const _ = &mut low;
            let __b: *const _ = &mut high;
            if <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(__a),
                LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(__b),
            ) {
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
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_3() });
    (unsafe { test_5() });
    (unsafe { test_6() });
    (unsafe { test_7() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const less_calls_2);
}
