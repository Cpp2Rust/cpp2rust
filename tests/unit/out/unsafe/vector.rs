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
pub struct S {
    pub x: i32,
}
pub unsafe fn copy_0(copy_vector: ParameterObject<CxxVector<i32>>) {
    let copy_vector = (copy_vector.as_ptr() as *mut CxxVector<i32>);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Foo {
    pub a: CxxVector<i32>,
    pub b: CxxVector<i32>,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).a));
        DefaultConstructible::default_constructor((&raw mut (*this).b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Wrapped {
    pub v: i32,
}
impl Wrapped {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
pub unsafe fn exchange_1(x: *mut CxxVector<i32>, y: *mut CxxVector<i32>) {
    Swappable::swap((x).bind_lvalue(), (y).bind_lvalue());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v1, CxxVector<i32>, |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (0_usize)));
    assert!(CxxVector::empty((&mut v1).bind_lvalue_const()));
    {
        temporary!(__tmp_0: i32 );
        CxxVector::push_back_rvalue(
            (&mut v1).bind_lvalue(),
            ({
                temporary!(__tmp_0 = 1);
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    assert!(!(CxxVector::empty((&mut v1).bind_lvalue_const())));
    CxxVector::pop_back((&mut v1).bind_lvalue());
    assert!(CxxVector::empty((&mut v1).bind_lvalue_const()));
    let mut s1: usize = CxxVector::size((&mut v1).bind_lvalue_const());
    CxxVector::resize((&mut v1).bind_lvalue(), 100_usize);
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (100_usize)));
    assert!(((*CxxVector::element((&mut v1).bind_lvalue(), 99_usize)) == (0)));
    (*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)) = 40;
    (*CxxVector::element((&mut v1).bind_lvalue(), 99_usize)) = 50;
    assert!(((*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)) == (40)));
    assert!(((*CxxVector::element((&mut v1).bind_lvalue(), 99_usize)) == (50)));
    object!(v2, CxxVector<i32>, |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (0_usize)));
    {
        temporary!(__tmp_1: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_1 = 1);
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_2 = 2);
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_3 = 3);
                &mut __tmp_3
            })
            .bind_rvalue(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> );
        CxxVector::erase((&mut v2).bind_lvalue(), {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(
                (&raw mut __v),
                ({
                    temporary!(__tmp_4 = CxxVector::begin((&mut v2).bind_lvalue()));
                    &mut __tmp_4
                })
                .bind_lvalue_const(),
            );
            __v
        })
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (2_usize)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (2)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (3)));
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> );
        temporary!(__tmp_6: i32 );
        CxxVector::insert_rvalue(
            (&mut v2).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_5 = CxxVector::begin((&mut v2).bind_lvalue()));
                        &mut __tmp_5
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            ({
                temporary!(__tmp_6 = 100);
                &mut __tmp_6
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_7: CxxVector<i32>  = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_7,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_7),
                    (&mut v2).bind_lvalue_const()
                )
            );
            copy_0(ParameterObject::bind(&mut __tmp_7))
        })
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (100)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (2)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (3)));
    let mut x: i32 = 7;
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> );
        temporary!(__tmp_8: RandomAccessIterator<i32>  = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v2).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(
                            __tmp_8,
                            Addition::addition(
                                (&raw mut __tmp_8),
                                ({
                                    temporary!(__tmp_9 = CxxVector::begin((&mut v2).bind_lvalue()));
                                    &mut __tmp_9
                                })
                                .bind_lvalue_const(),
                                (&1_isize).bind_lvalue_const()
                            )
                        );
                        &mut __tmp_8
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            (&mut x).bind_lvalue_const(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (4_usize)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (100)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (7)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (2)));
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> );
        temporary!(__tmp_11: i32 );
        CxxVector::insert_fill(
            (&mut v2).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_10 = CxxVector::end((&mut v2).bind_lvalue()));
                        &mut __tmp_10
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            2_usize,
            ({
                temporary!(__tmp_11 = 9);
                &mut __tmp_11
            })
            .bind_lvalue_const(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (6_usize)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 4_usize)) == (9)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 5_usize)) == (9)));
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> );
        temporary!(__tmp_12: RandomAccessIterator<i32>  = ZeroInitialization::zero_init());
        temporary!(__tmp_15: [ i32 ; 3] );
        temporary!(__tmp_14: CxxInitializerList<i32> );
        CxxVector::insert_list(
            (&mut v2).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(
                            __tmp_12,
                            Addition::addition(
                                (&raw mut __tmp_12),
                                ({
                                    temporary!(
                                        __tmp_13 = CxxVector::begin((&mut v2).bind_lvalue())
                                    );
                                    &mut __tmp_13
                                })
                                .bind_lvalue_const(),
                                (&2_isize).bind_lvalue_const()
                            )
                        );
                        &mut __tmp_12
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            ({
                temporary!(
                    __tmp_14 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_15 = [11, 12, 13,]);
                            &mut __tmp_15
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_14
            })
            .bind_parameter_object(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (9_usize)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (7)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (11)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 3_usize)) == (12)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 4_usize)) == (13)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 5_usize)) == (2)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 8_usize)) == (9)));
    object!(src, CxxVector<i32>, |src| {
        temporary!(__tmp_17: [ i32 ; 2] );
        temporary!(__tmp_16: CxxInitializerList<i32> );
        Constructor::constructor(
            (src),
            (({
                temporary!(
                    __tmp_16 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_17 = [21, 22,]);
                            &mut __tmp_17
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_16
            })
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> );
        CxxVector::insert_iterators(
            (&mut v2).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_18 = CxxVector::begin((&mut v2).bind_lvalue()));
                        &mut __tmp_18
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            CxxVector::begin((&mut src).bind_lvalue()),
            CxxVector::end((&mut src).bind_lvalue()),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write((*__arg0));
            },
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (11_usize)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (21)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (22)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (100)));
    {
        temporary!(__tmp_19: RandomAccessIterator<i32> );
        CxxVector::erase((&mut v2).bind_lvalue(), {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(
                (&raw mut __v),
                ({
                    temporary!(__tmp_19 = CxxVector::begin((&mut v2).bind_lvalue()));
                    &mut __tmp_19
                })
                .bind_lvalue_const(),
            );
            __v
        })
    };
    {
        temporary!(__tmp_20: RandomAccessIterator<i32> );
        CxxVector::erase((&mut v2).bind_lvalue(), {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(
                (&raw mut __v),
                ({
                    temporary!(__tmp_20 = CxxVector::begin((&mut v2).bind_lvalue()));
                    &mut __tmp_20
                })
                .bind_lvalue_const(),
            );
            __v
        })
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    temporary!(__tmp_22: RandomAccessIterator<i32> );
                    temporary!(__tmp_21: RandomAccessIterator<i32>  = ZeroInitialization::zero_init());
                    CxxVector::erase((&mut v2).bind_lvalue(), {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        CopyConstructible::copy_constructor(
                            (&raw mut __v),
                            ({
                                temporary!(
                                    __tmp_21,
                                    Addition::addition(
                                        (&raw mut __tmp_21),
                                        ({
                                            temporary!(
                                                __tmp_22 =
                                                    CxxVector::begin((&mut v2).bind_lvalue())
                                            );
                                            &mut __tmp_22
                                        })
                                        .bind_lvalue_const(),
                                        (&1_isize).bind_lvalue_const()
                                    )
                                );
                                &mut __tmp_21
                            })
                            .bind_lvalue_const(),
                        );
                        __v
                    })
                };
            }
            i.prefix_inc();
        }
    }
    CxxVector::pop_back((&mut v2).bind_lvalue());
    CxxVector::pop_back((&mut v2).bind_lvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (100)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (2)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (3)));
    let mut s2: usize = CxxVector::size((&mut v2).bind_lvalue_const());
    object!(v3, CxxVector<i32>, |v3| {
        temporary!(__tmp_23: i32 );
        Constructor::constructor(
            (v3),
            (
                100_usize,
                ({
                    temporary!(__tmp_23 = 1);
                    &mut __tmp_23
                })
                .bind_lvalue_const(),
            ),
        )
    });
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(((*CxxVector::element((&mut v3).bind_lvalue(), (i as usize))) == (1)));
            }
            i.prefix_inc();
        }
    }
    object!(v4, CxxVector<*mut i32>, |v4| Constructor::constructor(
        (v4),
        (100_usize,)
    ));
    assert!(((CxxVector::size((&mut v4).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v4).bind_lvalue_const()))) {
            'for_body: {
                assert!((*CxxVector::element((&mut v4).bind_lvalue(), (i as usize))).is_null());
            }
            i.prefix_inc();
        }
    }
    object!(v5, CxxVector<*const i32>, |v5| Constructor::constructor(
        (v5),
        (100_usize,)
    ));
    assert!(((CxxVector::size((&mut v5).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v5).bind_lvalue_const()))) {
            'for_body: {
                assert!((*CxxVector::element((&mut v5).bind_lvalue(), (i as usize))).is_null());
            }
            i.prefix_inc();
        }
    }
    object!(v6, CxxVector<f64>, |v6| {
        temporary!(__tmp_24: f64 );
        Constructor::constructor(
            (v6),
            (
                s2,
                ({
                    temporary!(__tmp_24 = 2_f64);
                    &mut __tmp_24
                })
                .bind_lvalue_const(),
            ),
        )
    });
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(((*CxxVector::element((&mut v6).bind_lvalue(), (i as usize))) == (2_f64)));
            }
            i.prefix_inc();
        }
    }
    object!(v7, CxxVector<(*const i32, i32)>, |v7| {
        Constructor::constructor((v7), (200_usize,))
    });
    assert!(((CxxVector::size((&mut v7).bind_lvalue_const())) == (200_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (200_u32)) {
            'for_body: {
                assert!(
                    (((*CxxVector::element((&mut v7).bind_lvalue(), (i as usize))).0).is_null())
                        && (((*CxxVector::element((&mut v7).bind_lvalue(), (i as usize))).1)
                            == (0))
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = (CxxVector::data((&mut v6).bind_lvalue())).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = CxxVector::data((&mut v3).bind_lvalue());
    assert!(((*p2) == (1)));
    assert!(((*CxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (1)));
    assert!(((*CxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (1)));
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(((*CxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (99)));
    assert!(((*CxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (1)));
    p2.prefix_inc();
    (*p2) = 98;
    assert!(((*CxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (99)));
    assert!(((*CxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (98)));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), 200_usize);
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), 50_usize);
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), 200_usize);
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), 201_usize);
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (201_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((*CxxVector::back((&mut v2).bind_lvalue())) == (3)));
    assert!(((*CxxVector::back((&mut v3).bind_lvalue())) == (1)));
    assert!((*CxxVector::back((&mut v4).bind_lvalue())).is_null());
    assert!((*CxxVector::back((&mut v5).bind_lvalue())).is_null());
    assert!(((*CxxVector::back((&mut v6).bind_lvalue())) == (2_f64)));
    let ref0: *mut f64 = &mut *CxxVector::back((&mut v6).bind_lvalue());
    (*ref0) = 5_f64;
    assert!(((*CxxVector::back((&mut v6).bind_lvalue())) == (5_f64)));
    let mut x0: f64 = (*CxxVector::back((&mut v6).bind_lvalue()));
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(((*CxxVector::back((&mut v6).bind_lvalue())) == (5_f64)));
    let mut idx: i32 = 0;
    assert!(((*CxxVector::at((&mut v6).bind_lvalue(), (idx as usize))) == (2_f64)));
    assert!(((*CxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize))) == (5_f64)));
    let ref1: *mut f64 = &mut *CxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize));
    (*ref1) += 1.5_f64;
    assert!(((*CxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize))) == (6.5_f64)));
    let mut x1: f64 = (*CxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize)));
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(((*CxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize))) == (6.5_f64)));
    assert!(
        ((((s1).wrapping_add(s2))
            .wrapping_add(((*CxxVector::at((&mut v2).bind_lvalue(), 0_usize)) as usize)))
            == (103_usize))
    );
    let mut a: S = S { x: 1 };
    let mut pa: *mut S = (&mut a as *mut S);
    object!(v8, CxxVector<*const *mut S>, |v8| {
        DefaultConstructible::default_constructor((v8))
    });
    {
        temporary!(__tmp_25: *const *mut S );
        CxxVector::push_back_rvalue(
            (&mut v8).bind_lvalue(),
            ({
                temporary!(__tmp_25 = (&mut pa as *mut *mut S).cast_const());
                &mut __tmp_25
            })
            .bind_rvalue(),
        )
    };
    assert!((((*(*(*CxxVector::element((&mut v8).bind_lvalue(), 0_usize)))).x) == (1)));
    let mut ppa: *mut *mut S = (&mut pa as *mut *mut S);
    object!(v9, CxxVector<*mut *mut *mut S>, |v9| {
        DefaultConstructible::default_constructor((v9))
    });
    {
        temporary!(__tmp_26: *mut *mut *mut S );
        CxxVector::push_back_rvalue(
            (&mut v9).bind_lvalue(),
            ({
                temporary!(__tmp_26 = (&mut ppa as *mut *mut *mut S));
                &mut __tmp_26
            })
            .bind_rvalue(),
        )
    };
    (*(*(*(*CxxVector::element((&mut v9).bind_lvalue(), 0_usize))))).x = 2;
    assert!(((a.x) == (2)));
    object!(v10, CxxVector<i32>, |v10| {
        temporary!(__tmp_28: [ i32 ; 3] );
        temporary!(__tmp_27: CxxInitializerList<i32> );
        Constructor::constructor(
            (v10),
            (({
                temporary!(
                    __tmp_27 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_28 = [1, 2, 3,]);
                            &mut __tmp_28
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_27
            })
            .bind_parameter_object(),),
        )
    });
    object!(v11, CxxVector<i32>, |v11| {
        temporary!(__tmp_30: [ i32 ; 1] );
        temporary!(__tmp_29: CxxInitializerList<i32> );
        Constructor::constructor(
            (v11),
            (({
                temporary!(
                    __tmp_29 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_30 = [4,]);
                            &mut __tmp_30
                        } as *const i32),
                        1
                    )
                );
                &mut __tmp_29
            })
            .bind_parameter_object(),),
        )
    });
    Swappable::swap((&mut v10).bind_lvalue(), (&mut v11).bind_lvalue());
    assert!(
        ((((CxxVector::size((&mut v10).bind_lvalue_const())) == (1_usize))
            && ((*CxxVector::element((&mut v10).bind_lvalue(), 0_usize)) == (4)))
            && ((CxxVector::size((&mut v11).bind_lvalue_const())) == (3_usize)))
            && ((*CxxVector::element((&mut v11).bind_lvalue(), 2_usize)) == (3))
    );
    object!(foo, Foo::constructor_1());
    {
        temporary!(__tmp_31: i32 );
        CxxVector::push_back_rvalue(
            (&mut (*&mut foo).a).bind_lvalue(),
            ({
                temporary!(__tmp_31 = 5);
                &mut __tmp_31
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_32: i32 );
        CxxVector::push_back_rvalue(
            (&mut (*&mut foo).b).bind_lvalue(),
            ({
                temporary!(__tmp_32 = 6);
                &mut __tmp_32
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_33: i32 );
        CxxVector::push_back_rvalue(
            (&mut (*&mut foo).b).bind_lvalue(),
            ({
                temporary!(__tmp_33 = 7);
                &mut __tmp_33
            })
            .bind_rvalue(),
        )
    };
    Swappable::swap(
        (&mut (*&mut foo).a).bind_lvalue(),
        (&mut (*&mut foo).b).bind_lvalue(),
    );
    assert!(
        (((CxxVector::size((&mut (*&mut foo).a).bind_lvalue_const())) == (2_usize))
            && ((*CxxVector::element((&mut (*&mut foo).a).bind_lvalue(), 1_usize)) == (7)))
            && ((*CxxVector::element((&mut (*&mut foo).b).bind_lvalue(), 0_usize)) == (5))
    );
    exchange_1(&mut foo.a, &mut v10);
    assert!(
        (((CxxVector::size((&mut (*&mut foo).a).bind_lvalue_const())) == (1_usize))
            && ((*CxxVector::element((&mut (*&mut foo).a).bind_lvalue(), 0_usize)) == (4)))
            && ((*CxxVector::element((&mut v10).bind_lvalue(), 1_usize)) == (7))
    );
    object!(v12, CxxVector<i32>, |v12| {
        DefaultConstructible::default_constructor((v12))
    });
    let mut moved: i32 = 5;
    CxxVector::push_back_rvalue((&mut v12).bind_lvalue(), (&mut moved).bind_rvalue());
    assert!(((*CxxVector::element((&mut v12).bind_lvalue(), 0_usize)) == (5)) && ((moved) == (5)));
    object!(v13, CxxVector<*mut i32>, |v13| {
        DefaultConstructible::default_constructor((v13))
    });
    let mut moved_ptr: *mut i32 = (&mut moved as *mut i32);
    CxxVector::push_back_rvalue((&mut v13).bind_lvalue(), (&mut moved_ptr).bind_rvalue());
    assert!(
        ((*CxxVector::element((&mut v13).bind_lvalue(), 0_usize)) == (&mut moved as *mut i32))
            && ((moved_ptr) == (&mut moved as *mut i32))
    );
    object!(v14, CxxVector<i32>, |v14| {
        temporary!(__tmp_35: [ i32 ; 3] );
        temporary!(__tmp_34: CxxInitializerList<i32> );
        Constructor::constructor(
            (v14),
            (({
                temporary!(
                    __tmp_34 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_35 = [1, 2, 3,]);
                            &mut __tmp_35
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_34
            })
            .bind_parameter_object(),),
        )
    });
    (*CxxVector::at((&mut v14).bind_lvalue(), 0_usize)) =
        ((*CxxVector::at((&mut v14).bind_lvalue(), 1_usize))
            + (*CxxVector::back((&mut v14).bind_lvalue())));
    (*CxxVector::front((&mut v14).bind_lvalue())) += 1;
    assert!(
        ((*CxxVector::element((&mut v14).bind_lvalue(), 0_usize)) == (6))
            && ((*CxxVector::at((&mut v14).bind_lvalue(), 2_usize)) == (3))
    );
    object!(v15, CxxVector<i32>, |v15| {
        temporary!(__tmp_37: [ i32 ; 3] );
        temporary!(__tmp_36: CxxInitializerList<i32> );
        Constructor::constructor(
            (v15),
            (({
                temporary!(
                    __tmp_36 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_37 = [1, 2, 3,]);
                            &mut __tmp_37
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_36
            })
            .bind_parameter_object(),),
        )
    });
    let front: *mut i32 = &mut *CxxVector::front((&mut v15).bind_lvalue());
    (*front) += 1;
    let mut vp: *mut CxxVector<i32> = (&mut v15 as *mut CxxVector<i32>);
    (*CxxVector::back((vp).bind_lvalue())) = (*CxxVector::at((vp).bind_lvalue(), 0_usize));
    let mut last: *mut i32 = (&mut *CxxVector::back((vp).bind_lvalue()));
    (*last) += 1;
    assert!(
        ((*CxxVector::element((&mut v15).bind_lvalue(), 0_usize)) == (2))
            && ((*CxxVector::element((&mut v15).bind_lvalue(), 2_usize)) == (3))
    );
    object!(v16, CxxVector<i32>, |v16| {
        temporary!(__tmp_39: [ i32 ; 8] );
        temporary!(__tmp_38: CxxInitializerList<i32> );
        Constructor::constructor(
            (v16),
            (({
                temporary!(
                    __tmp_38 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_39 = [1, 2, 3, 4, 5, 6, 7, 8,]);
                            &mut __tmp_39
                        } as *const i32),
                        8
                    )
                );
                &mut __tmp_38
            })
            .bind_parameter_object(),),
        )
    });
    object!(after_v16, CxxVector<i32>, |after_v16| {
        temporary!(__tmp_41: [ i32 ; 1] );
        temporary!(__tmp_40: CxxInitializerList<i32> );
        Constructor::constructor(
            (after_v16),
            (({
                temporary!(
                    __tmp_40 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_41 = [0,]);
                            &mut __tmp_41
                        } as *const i32),
                        1
                    )
                );
                &mut __tmp_40
            })
            .bind_parameter_object(),),
        )
    });
    let mut inserted: RandomAccessIterator<i32> = {
        temporary!(__tmp_43: RandomAccessIterator<i32> );
        temporary!(__tmp_42: RandomAccessIterator<i32>  = ZeroInitialization::zero_init());
        temporary!(__tmp_44: i32 );
        CxxVector::insert_rvalue(
            (&mut v16).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(
                            __tmp_42,
                            Addition::addition(
                                (&raw mut __tmp_42),
                                ({
                                    temporary!(
                                        __tmp_43 = CxxVector::begin((&mut v16).bind_lvalue())
                                    );
                                    &mut __tmp_43
                                })
                                .bind_lvalue_const(),
                                (&1_isize).bind_lvalue_const()
                            )
                        );
                        &mut __tmp_42
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            ({
                temporary!(__tmp_44 = 7);
                &mut __tmp_44
            })
            .bind_rvalue(),
        )
    };
    (*Indirection::indirection((&mut inserted).bind_lvalue_const()).as_ptr()) += 1;
    let mut nine: i32 = 9;
    let mut inserted_copy: RandomAccessIterator<i32> = {
        temporary!(__tmp_45: RandomAccessIterator<i32> );
        CxxVector::insert(
            (&mut v16).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_45 = CxxVector::begin((&mut v16).bind_lvalue()));
                        &mut __tmp_45
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            (&mut nine).bind_lvalue_const(),
        )
    };
    (*Indirection::indirection((&mut inserted_copy).bind_lvalue_const()).as_ptr()) += 1;
    assert!(
        (((*CxxVector::element((&mut v16).bind_lvalue(), 0_usize)) == (10))
            && ((*CxxVector::element((&mut v16).bind_lvalue(), 2_usize)) == (8)))
            && ((*CxxVector::element((&mut after_v16).bind_lvalue(), 0_usize)) == (0))
    );
    {
        let mut ints: [i32; 3] = [1, 2, 3];
        object!(longs, CxxVector<i64>, |longs| {
            temporary!(__tmp_47: [ i64 ; 2] );
            temporary!(__tmp_46: CxxInitializerList<i64> );
            Constructor::constructor(
                (longs),
                (({
                    temporary!(
                        __tmp_46 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_47 = [10_i64, 20_i64,]);
                                &mut __tmp_47
                            } as *const i64),
                            2
                        )
                    );
                    &mut __tmp_46
                })
                .bind_parameter_object(),),
            )
        });
        let mut pos: RandomAccessIterator<i64> = {
            temporary!(__tmp_49: RandomAccessIterator<i64> );
            temporary!(__tmp_48: RandomAccessIterator<i64>  = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                {
                    let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        ({
                            temporary!(
                                __tmp_48,
                                Addition::addition(
                                    (&raw mut __tmp_48),
                                    ({
                                        temporary!(
                                            __tmp_49 = CxxVector::begin((&mut longs).bind_lvalue())
                                        );
                                        &mut __tmp_49
                                    })
                                    .bind_lvalue_const(),
                                    (&1_isize).bind_lvalue_const()
                                )
                            );
                            &mut __tmp_48
                        })
                        .bind_lvalue_const(),
                    );
                    __v
                },
                ints.as_mut_ptr(),
                ints.as_mut_ptr().offset((3) as isize),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write(((*__arg0) as i64));
                },
            )
        };
        assert!(
            ((((CxxVector::size((&mut longs).bind_lvalue_const())) == (5_usize))
                && ((*Indirection::indirection((&mut pos).bind_lvalue_const()).as_ptr())
                    == (1_i64)))
                && ((*CxxVector::element((&mut longs).bind_lvalue(), 3_usize)) == (3_i64)))
                && ((*CxxVector::element((&mut longs).bind_lvalue(), 4_usize)) == (20_i64))
        );
        object!(more, CxxVector<i32>, |more| {
            temporary!(__tmp_51: [ i32 ; 2] );
            temporary!(__tmp_50: CxxInitializerList<i32> );
            Constructor::constructor(
                (more),
                (({
                    temporary!(
                        __tmp_50 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_51 = [4, 5,]);
                                &mut __tmp_51
                            } as *const i32),
                            2
                        )
                    );
                    &mut __tmp_50
                })
                .bind_parameter_object(),),
            )
        });
        {
            temporary!(__tmp_52: RandomAccessIterator<i64> );
            CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                {
                    let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        ({
                            temporary!(__tmp_52 = CxxVector::end((&mut longs).bind_lvalue()));
                            &mut __tmp_52
                        })
                        .bind_lvalue_const(),
                    );
                    __v
                },
                CxxVector::begin((&mut more).bind_lvalue()),
                CxxVector::end((&mut more).bind_lvalue()),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write(((*__arg0) as i64));
                },
            )
        };
        assert!(
            ((CxxVector::size((&mut longs).bind_lvalue_const())) == (7_usize))
                && ((*CxxVector::element((&mut longs).bind_lvalue(), 6_usize)) == (5_i64))
        );
        object!(doubles, CxxVector<f64>, |doubles| {
            DefaultConstructible::default_constructor((doubles))
        });
        {
            temporary!(__tmp_53: RandomAccessIterator<f64> );
            CxxVector::insert_iterators(
                (&mut doubles).bind_lvalue(),
                {
                    let mut __v: RandomAccessIterator<f64> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        ({
                            temporary!(__tmp_53 = CxxVector::begin((&mut doubles).bind_lvalue()));
                            &mut __tmp_53
                        })
                        .bind_lvalue_const(),
                    );
                    __v
                },
                ints.as_mut_ptr(),
                ints.as_mut_ptr().offset((2) as isize),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write(((*__arg0) as f64));
                },
            )
        };
        assert!(
            ((CxxVector::size((&mut doubles).bind_lvalue_const())) == (2_usize))
                && ((*CxxVector::element((&mut doubles).bind_lvalue(), 1_usize)) == (2_f64))
        );
        object!(wrapped, CxxVector<Wrapped>, |wrapped| {
            DefaultConstructible::default_constructor((wrapped))
        });
        {
            temporary!(__tmp_54: RandomAccessIterator<Wrapped> );
            CxxVector::insert_iterators(
                (&mut wrapped).bind_lvalue(),
                {
                    let mut __v: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        ({
                            temporary!(__tmp_54 = CxxVector::begin((&mut wrapped).bind_lvalue()));
                            &mut __tmp_54
                        })
                        .bind_lvalue_const(),
                    );
                    __v
                },
                ints.as_mut_ptr(),
                ints.as_mut_ptr().offset((3) as isize),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    Wrapped::constructor_1(__return, (*__arg0));
                },
            )
        };
        assert!(
            ((CxxVector::size((&mut wrapped).bind_lvalue_const())) == (3_usize))
                && (((*CxxVector::element((&mut wrapped).bind_lvalue(), 2_usize)).v) == (3))
        );
        object!(same, CxxVector<i32>, |same| {
            temporary!(__tmp_56: [ i32 ; 1] );
            temporary!(__tmp_55: CxxInitializerList<i32> );
            Constructor::constructor(
                (same),
                (({
                    temporary!(
                        __tmp_55 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_56 = [7,]);
                                &mut __tmp_56
                            } as *const i32),
                            1
                        )
                    );
                    &mut __tmp_55
                })
                .bind_parameter_object(),),
            )
        });
        {
            temporary!(__tmp_57: RandomAccessIterator<i32> );
            CxxVector::insert_iterators(
                (&mut same).bind_lvalue(),
                {
                    let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        ({
                            temporary!(__tmp_57 = CxxVector::begin((&mut same).bind_lvalue()));
                            &mut __tmp_57
                        })
                        .bind_lvalue_const(),
                    );
                    __v
                },
                CxxVector::begin((&mut more).bind_lvalue()),
                CxxVector::end((&mut more).bind_lvalue()),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write((*__arg0));
                },
            )
        };
        assert!(
            (((CxxVector::size((&mut same).bind_lvalue_const())) == (3_usize))
                && ((*CxxVector::element((&mut same).bind_lvalue(), 0_usize)) == (4)))
                && ((*CxxVector::element((&mut same).bind_lvalue(), 2_usize)) == (7))
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
