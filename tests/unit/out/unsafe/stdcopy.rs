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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub hits: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Tally {
    pub seen: i32,
    pub mutated: bool,
}
impl Tally {
    pub unsafe fn operator_assign_1(this: *mut Self, c: *mut Counter) -> *mut Tally {
        (*this).seen = (*c).hits.postfix_inc();
        (*this).mutated = true;
        return &mut (*this);
    }
    pub unsafe fn operator_assign_2(this: *mut Self, c: *const Counter) -> *mut Tally {
        (*this).seen = (*c).hits;
        (*this).mutated = false;
        return &mut (*this);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Tally {
    fn default() -> Self {
        unsafe {
            Tally {
                seen: 0,
                mutated: false,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut input: [i32; 3] = [1, 2, 3];
    let mut output: [i32; 3] = [0_i32; 3];
    {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: *mut i32 = ZeroInitialization::zero_init());
        {
            let mut __v: *mut i32 = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_0 = input.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_1 = input.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(__tmp_2 = output.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <i32 as AssignableFrom<_>>::assign_from(
                        {
                            let mut __r: <*mut i32 as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __out.bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <*mut i32 as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __first.bind_lvalue_const());
                            __r
                        },
                    );
                    let mut __r: <*mut i32 as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __first.bind_lvalue());
                    let mut __r: <*mut i32 as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    object!(widened, (CxxVector<i64>), |widened| {
        Constructor::constructor((widened), (3_usize, (&mut (0_i64)).bind_lvalue_const()))
    });
    {
        temporary!(__tmp_3: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_4: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_3 = input.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_4 = input.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(
                    __tmp_5,
                    (&raw mut __tmp_5).write(CxxVector::begin((&mut widened).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <i64 as AssignableFrom<_>>::assign_from(
                        {
                            let mut __r: <RandomAccessIterator<i64>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __out.bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <*mut i32 as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __first.bind_lvalue_const());
                            __r
                        },
                    );
                    let mut __r: <*mut i32 as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __first.bind_lvalue());
                    let mut __r: <RandomAccessIterator<i64>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(
        ((*CxxVector::element((&mut widened).bind_lvalue(), 0_usize)) == (1_i64))
            && ((*CxxVector::element((&mut widened).bind_lvalue(), 2_usize)) == (3_i64))
    );
    object!(constructed, (CxxVector<Degrees>), |constructed| {
        temporary!(__tmp_6: Degrees = ZeroInitialization::zero_init());
        Constructor::constructor(
            (constructed),
            (
                3_usize,
                (temporary!(__tmp_6, Degrees::constructor_1(&raw mut __tmp_6, 0)))
                    .bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_7: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<Degrees> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Degrees> = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_7 = input.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_8 = input.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(
                    __tmp_9,
                    (&raw mut __tmp_9).write(CxxVector::begin((&mut constructed).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <Degrees as AssignableFrom<_>>::assign_from(
                        {
                            let mut __r: <RandomAccessIterator<Degrees>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __out.bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <*mut i32 as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __first.bind_lvalue_const());
                            __r
                        },
                    );
                    let mut __r: <*mut i32 as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __first.bind_lvalue());
                    let mut __r: <RandomAccessIterator<Degrees>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(
        (((*CxxVector::element((&mut constructed).bind_lvalue(), 0_usize)).value) == (1))
            && (((*CxxVector::element((&mut constructed).bind_lvalue(), 2_usize)).value) == (3))
    );
    let mut wide: [i64; 2] = [7_i64, 8_i64];
    object!(floating, (CxxVector<f64>), |floating| {
        Constructor::constructor((floating), (2_usize, (&mut (0_f64)).bind_lvalue_const()))
    });
    {
        temporary!(__tmp_10: *mut i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: *mut i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<f64> = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_10 = wide.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_11 = wide.as_mut_ptr().offset((2) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(
                    __tmp_12,
                    (&raw mut __tmp_12).write(CxxVector::begin((&mut floating).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <f64 as AssignableFrom<_>>::assign_from(
                        {
                            let mut __r: <RandomAccessIterator<f64>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __out.bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <*mut i64 as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __first.bind_lvalue_const());
                            __r
                        },
                    );
                    let mut __r: <*mut i64 as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __first.bind_lvalue());
                    let mut __r: <RandomAccessIterator<f64>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(((*CxxVector::element((&mut floating).bind_lvalue(), 1_usize)) == (8_f64)));
    let mut counters: [Counter; 2] = [Counter { hits: 1 }, Counter { hits: 2 }];
    object!(tallies, (CxxVector<Tally>), |tallies| {
        Constructor::constructor((tallies), (2_usize,))
    });
    {
        temporary!(__tmp_13: *mut Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_14: *mut Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<Tally> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Tally> = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_13 = counters.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_14 = counters.as_mut_ptr().offset((2) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(
                    __tmp_15,
                    (&raw mut __tmp_15).write(CxxVector::begin((&mut tallies).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <Tally as AssignableFrom<_>>::assign_from(
                        {
                            let mut __r: <RandomAccessIterator<Tally>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __out.bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <*mut Counter as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __first.bind_lvalue_const());
                            __r
                        },
                    );
                    let mut __r: <*mut Counter as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __first.bind_lvalue());
                    let mut __r: <RandomAccessIterator<Tally>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(
        (((*CxxVector::element((&mut tallies).bind_lvalue(), 0_usize)).mutated)
            && (((*CxxVector::element((&mut tallies).bind_lvalue(), 1_usize)).seen) == (2)))
            && ((counters[(1) as usize].hits) == (3))
    );
    let mut const_counters: *const Counter = (counters.as_mut_ptr()).cast_const();
    {
        temporary!(__tmp_16: *const Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_17: *const Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<Tally> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Tally> = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_16 = const_counters))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_17 = const_counters.offset((2) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(
                    __tmp_18,
                    (&raw mut __tmp_18).write(CxxVector::begin((&mut tallies).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <Tally as AssignableFrom<_>>::assign_from(
                        {
                            let mut __r: <RandomAccessIterator<Tally>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __out.bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <*const Counter as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __first.bind_lvalue_const());
                            __r
                        },
                    );
                    let mut __r: <*const Counter as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __first.bind_lvalue());
                    let mut __r: <RandomAccessIterator<Tally>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(
        ((!((*CxxVector::element((&mut tallies).bind_lvalue(), 0_usize)).mutated))
            && (((*CxxVector::element((&mut tallies).bind_lvalue(), 1_usize)).seen) == (3)))
            && ((counters[(1) as usize].hits) == (3))
    );
    return 0;
}
impl AssignableFrom<LvalueRef<i32>> for Degrees {
    unsafe fn assign_from(lhs: LvalueRef<Degrees>, rhs: LvalueRef<i32>) -> LvalueRef<Degrees> {
        let lhs = (lhs.as_ptr() as *mut Degrees);
        let rhs = (rhs.as_ptr() as *mut i32);
        LvalueRef::bind({
            (*lhs) = {
                let mut __v: Degrees = ZeroInitialization::zero_init();
                Degrees::constructor_1(&raw mut __v, (*rhs));
                __v
            };
            lhs
        })
    }
}
impl AssignableFrom<LvalueRef<Counter>> for Tally {
    unsafe fn assign_from(lhs: LvalueRef<Tally>, rhs: LvalueRef<Counter>) -> LvalueRef<Tally> {
        let lhs = (lhs.as_ptr() as *mut Tally);
        let rhs = (rhs.as_ptr() as *mut Counter);
        LvalueRef::bind(&mut (*Tally::operator_assign_1(&raw mut (*lhs), rhs)))
    }
}
impl AssignableFrom<LvalueRef<Const<Counter>>> for Tally {
    unsafe fn assign_from(
        lhs: LvalueRef<Tally>,
        rhs: LvalueRef<Const<Counter>>,
    ) -> LvalueRef<Tally> {
        let lhs = (lhs.as_ptr() as *mut Tally);
        let rhs = (rhs.as_ptr() as *const Counter);
        LvalueRef::bind(&mut (*Tally::operator_assign_2(&raw mut (*lhs), rhs)))
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
