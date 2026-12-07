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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_eq(this: *const Self, o: *const P) -> bool {
        return (((*this).x) == ((*o).x));
    }
}
comparisons!(
    P,
    is_equal = |__lhs, __rhs| { P::operator_eq(&raw const (*__lhs), __rhs,) },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 1).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 2).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 3).bind(),
    );
    let mut v_begin: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    let mut v_end: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::end(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_3 = { (v_end).clone() };
        let mut __it = (v_begin).clone();
        while <UnsafeRandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
            (&__it).bind(),
            (&__tmp_3).bind(),
        ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
            __it.iter_deref().bind(),
            (&2).bind(),
        ) {
            __it.iter_inc();
        }
        __it
    };
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut it).bind(),
        (&mut {
            UnsafeCxxVector::end(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            )
        })
            .bind(),
    );
    let mut m: UnsafeMap<i32, (i32, f64)> = UnsafeMap::new();
    {
        let mut __tmp_5: i32;
        (*{
            __tmp_5 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_5, |__k| cpp_move!(__k), || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_6, |__k| cpp_move!(__k), || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_7: i32;
        (*{
            __tmp_7 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_7, |__k| cpp_move!(__k), || 0_f64))
        }) = 3_f64
    };
    let mut m_begin: UnsafeBidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: UnsafeBidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool =
        NotEqualComparable::is_not_equal((&mut m_begin).bind(), (&mut m_end).bind());
    assert!(
        ((v_result_true) && (m_result_true))
            && (Cpp17EqualityComparable::is_equal(
                (&mut {
                    {
                        let mut __tmp_9 = {
                            UnsafeCxxVector::begin(
                                (&mut v
                                    as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                                    .bind(),
                            )
                        };
                        let mut __tmp_10 = {
                            UnsafeCxxVector::begin(
                                (&mut v
                                    as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                                    .bind(),
                            )
                        };
                        let mut __it = (__tmp_9).clone();
                        while <UnsafeRandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                            (&__it).bind(),
                            (&__tmp_10).bind(),
                        ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                            __it.iter_deref().bind(),
                            (&2).bind(),
                        ) {
                            __it.iter_inc();
                        }
                        __it
                    }
                })
                    .bind(),
                (&mut {
                    UnsafeCxxVector::begin(
                        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                    )
                })
                    .bind()
            ))
    );
    let mut w: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1, 2, 3, 4, 5]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_13 = {
                    UnsafeCxxVector::begin(
                        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                    )
                    .iter_add(2_isize)
                };
                let mut __tmp_14 = {
                    UnsafeCxxVector::end(
                        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                    )
                };
                let mut __it = (__tmp_13).clone();
                while <UnsafeRandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                    (&__it).bind(),
                    (&__tmp_14).bind(),
                ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                    __it.iter_deref().bind(),
                    (&4).bind(),
                ) {
                    __it.iter_inc();
                }
                __it
            }
        })
            .bind(),
        (&mut {
            UnsafeCxxVector::begin(
                (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            )
            .iter_add(3_isize)
        })
            .bind()
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_17 = {
                    UnsafeCxxVector::begin(
                        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                    )
                    .iter_add(2_isize)
                };
                let mut __tmp_18 = {
                    UnsafeCxxVector::end(
                        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                    )
                };
                let mut __it = (__tmp_17).clone();
                while <UnsafeRandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                    (&__it).bind(),
                    (&__tmp_18).bind(),
                ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                    __it.iter_deref().bind(),
                    (&1).bind(),
                ) {
                    __it.iter_inc();
                }
                __it
            }
        })
            .bind(),
        (&mut {
            UnsafeCxxVector::end(
                (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            )
        })
            .bind()
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_21 = {
                    UnsafeCxxVector::begin(
                        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                    )
                    .iter_add(2_isize)
                };
                let mut __tmp_22 = {
                    UnsafeCxxVector::begin(
                        (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                    )
                    .iter_add(4_isize)
                };
                let mut __it = (__tmp_21).clone();
                while <UnsafeRandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
                    (&__it).bind(),
                    (&__tmp_22).bind(),
                ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
                    __it.iter_deref().bind(),
                    (&5).bind(),
                ) {
                    __it.iter_inc();
                }
                __it
            }
        })
            .bind(),
        (&mut {
            UnsafeCxxVector::begin(
                (&mut w as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            )
            .iter_add(4_isize)
        })
            .bind()
    ));
    let mut p: UnsafeCxxVector<P, UnsafeCxxStdAllocator<P>> = {
        let mut __v: UnsafeCxxVector<P, UnsafeCxxStdAllocator<P>> = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([P { x: 0 }, P { x: 1 }, P { x: 2 }]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_25 = {
                    UnsafeCxxVector::begin(
                        (&mut p as LvalueRef<UnsafeCxxVector<P, UnsafeCxxStdAllocator<P>>>).bind(),
                    )
                };
                let mut __tmp_26 = {
                    UnsafeCxxVector::end(
                        (&mut p as LvalueRef<UnsafeCxxVector<P, UnsafeCxxStdAllocator<P>>>).bind(),
                    )
                };
                let mut __it = (__tmp_25).clone();
                while <UnsafeRandomAccessIterator<P> as NotEqualComparable>::is_not_equal(
                    (&__it).bind(),
                    (&__tmp_26).bind(),
                ) && !<P as Cpp17EqualityComparable<P>>::is_equal(
                    __it.iter_deref().bind(),
                    (&(P { x: 1 })).bind(),
                ) {
                    __it.iter_inc();
                }
                __it
            }
        })
            .bind(),
        (&mut {
            UnsafeCxxVector::begin(
                (&mut p as LvalueRef<UnsafeCxxVector<P, UnsafeCxxStdAllocator<P>>>).bind(),
            )
            .iter_add(1_isize)
        })
            .bind()
    ));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
