#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub unsafe fn bar_1(x: *mut u32) {
    (*x) = (*x).wrapping_add(1_u32);
}
pub unsafe fn inc_2(x: *mut i32) {
    (*x).postfix_inc();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32, i32)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe { Point { x: 0, y: 0 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: Map<i16, (i16, u32)> = Map::new();
    {
        temporary!(__tmp_0: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_0 = 0_i16);
                &mut __tmp_0
            },
            || 0_u32,
        )) = 1_u32
    };
    {
        temporary!(__tmp_1: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_1 = 1_i16);
                &mut __tmp_1
            },
            || 0_u32,
        )) = 2_u32
    };
    {
        temporary!(__tmp_2: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_2 = 2_i16);
                &mut __tmp_2
            },
            || 0_u32,
        )) = 3_u32
    };
    assert!(((m.len()) == (3_usize)));
    {
        temporary!(__tmp_3: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_3 = 0_i16);
                    &mut __tmp_3
                },
                || 0_u32
            )) == (1_u32))
        )
    };
    {
        temporary!(__tmp_4: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_4 = 1_i16);
                    &mut __tmp_4
                },
                || 0_u32
            )) == (2_u32))
        )
    };
    {
        temporary!(__tmp_5: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_5 = 2_i16);
                    &mut __tmp_5
                },
                || 0_u32
            )) == (3_u32))
        )
    };
    let mut x: i32 = 4;
    {
        temporary!(__tmp_6: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_6 = 1_i16);
                &mut __tmp_6
            },
            || 0_u32,
        )) = (x as u32)
    };
    assert!(((m.len()) == (3_usize)));
    {
        temporary!(__tmp_7: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_7 = 0_i16);
                    &mut __tmp_7
                },
                || 0_u32
            )) == (1_u32))
        )
    };
    {
        temporary!(__tmp_8: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_8 = 1_i16);
                    &mut __tmp_8
                },
                || 0_u32
            )) == (4_u32))
        )
    };
    {
        temporary!(__tmp_9: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_9 = 2_i16);
                    &mut __tmp_9
                },
                || 0_u32
            )) == (3_u32))
        )
    };
    {
        temporary!(__tmp_10: i16 );
        foo_0(
            (*m.subscript_move(
                {
                    temporary!(__tmp_10 = 0_i16);
                    &mut __tmp_10
                },
                || 0_u32,
            )),
        )
    };
    {
        temporary!(__tmp_11: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_11 = 0_i16);
                    &mut __tmp_11
                },
                || 0_u32
            )) == (1_u32))
        )
    };
    {
        temporary!(__tmp_12: i16 );
        bar_1(
            &mut (*m.subscript_move(
                {
                    temporary!(__tmp_12 = 2_i16);
                    &mut __tmp_12
                },
                || 0_u32,
            )),
        )
    };
    {
        temporary!(__tmp_13: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_13 = 2_i16);
                    &mut __tmp_13
                },
                || 0_u32
            )) == (4_u32))
        )
    };
    {
        temporary!(__tmp_14: i16 );
        temporary!(__tmp_15: i16 );
        temporary!(__tmp_16: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_14 = 0_i16);
                &mut __tmp_14
            },
            || 0_u32,
        )) = (*m.subscript_move(
            {
                temporary!(__tmp_15 = 0_i16);
                &mut __tmp_15
            },
            || 0_u32,
        ))
        .wrapping_add(
            (*m.subscript_move(
                {
                    temporary!(__tmp_16 = 2_i16);
                    &mut __tmp_16
                },
                || 0_u32,
            )),
        )
    };
    {
        temporary!(__tmp_17: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_17 = 0_i16);
                    &mut __tmp_17
                },
                || 0_u32
            )) == (5_u32))
        )
    };
    let mut end: BidirectionalIterator<(i16, u32)> = m.end();
    let mut it: BidirectionalIterator<(i16, u32)> = {
        temporary!(__tmp_18: i16 );
        m.find(
            &(*{
                temporary!(__tmp_18 = 1_i16);
                &mut __tmp_18
            }),
        )
    };
    object!(const_it, BidirectionalIterator<(i16, u32)>, |const_it| {
        temporary!(__tmp_20: i16 );
        temporary!(__tmp_19: BidirectionalIterator<(i16, u32)> );
        CopyConstructible::copy_constructor(
            (const_it),
            ({
                temporary!(
                    __tmp_19 = m.find(
                        &(*{
                            temporary!(__tmp_20 = 10_i16);
                            &mut __tmp_20
                        })
                    )
                );
                &mut __tmp_19
            })
            .bind_lvalue_const(),
        )
    });
    let mut x1: u32 = if Cpp17EqualityComparable::is_equal(
        (&mut it).bind_lvalue_const(),
        (&mut end).bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).1
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = if {
        temporary!(__tmp_21: BidirectionalIterator<(i16, u32)>  = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_21,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_21),
                        (&mut end).bind_lvalue_const()
                    )
                );
                &mut __tmp_21
            })
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()).1
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = if {
        temporary!(__tmp_22: BidirectionalIterator<(i16, u32)> );
        Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            ({
                temporary!(__tmp_22 = m.end());
                &mut __tmp_22
            })
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).1
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = if {
        temporary!(__tmp_24: BidirectionalIterator<(i16, u32)> );
        temporary!(__tmp_23: BidirectionalIterator<(i16, u32)>  = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_23,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_23),
                        ({
                            temporary!(__tmp_24 = m.end());
                            &mut __tmp_24
                        })
                        .bind_lvalue_const()
                    )
                );
                &mut __tmp_23
            })
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()).1
    };
    assert!(((x4) == (0_u32)));
    {
        temporary!(__tmp_25: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_25 = 4_i16);
                &mut __tmp_25
            },
            || 0_u32,
        )) = 5_u32
    };
    let mut it4: BidirectionalIterator<(i16, u32)> = {
        temporary!(__tmp_26: i16 );
        m.find(
            &(*{
                temporary!(__tmp_26 = 4_i16);
                &mut __tmp_26
            }),
        )
    };
    let mut p: *mut u32 =
        (&mut (*Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()).1 as *mut u32);
    let mut x5: u32 = (*p);
    {
        temporary!(__tmp_27: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_27 = 4_i16);
                    &mut __tmp_27
                },
                || 0_u32
            )) == (5_u32))
        )
    };
    assert!((((*Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()).1) == (5_u32)));
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    {
        temporary!(__tmp_28: i16 );
        assert!(
            ((*m.subscript_move(
                {
                    temporary!(__tmp_28 = 4_i16);
                    &mut __tmp_28
                },
                || 0_u32
            )) == (6_u32))
        )
    };
    assert!((((*Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()).1) == (6_u32)));
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(const_it4, BidirectionalIterator<(i16, u32)>, |const_it4| {
        temporary!(__tmp_30: i16 );
        temporary!(__tmp_29: BidirectionalIterator<(i16, u32)> );
        CopyConstructible::copy_constructor(
            (const_it4),
            ({
                temporary!(
                    __tmp_29 = m.find(
                        &(*{
                            temporary!(__tmp_30 = 4_i16);
                            &mut __tmp_30
                        })
                    )
                );
                &mut __tmp_29
            })
            .bind_lvalue_const(),
        )
    });
    assert!(
        (((*Indirection::indirection((&mut const_it4).bind_lvalue_const()).as_ptr()).1) == (6_u32))
    );
    let r: *mut Map<i16, (i16, u32)> = &mut m;
    assert!((((*r).len()) == (4_usize)));
    {
        temporary!(__tmp_32: i16 );
        temporary!(__tmp_31: BidirectionalIterator<(i16, u32)> );
        temporary!(__tmp_33: BidirectionalIterator<(i16, u32)> );
        assert!(NotEqualComparable::is_not_equal(
            ({
                temporary!(
                    __tmp_31 = m.find(
                        &(*{
                            temporary!(__tmp_32 = 4_i16);
                            &mut __tmp_32
                        })
                    )
                );
                &mut __tmp_31
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_33 = m.end());
                &mut __tmp_33
            })
            .bind_lvalue_const()
        ))
    };
    (*r).erase(&{
        let mut __v: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor((&raw mut __v), (&mut it4).bind_lvalue_const());
        __v
    });
    assert!((((*r).len()) == (3_usize)));
    {
        temporary!(__tmp_35: i16 );
        temporary!(__tmp_34: BidirectionalIterator<(i16, u32)> );
        temporary!(__tmp_36: BidirectionalIterator<(i16, u32)> );
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_34 = m.find(
                        &(*{
                            temporary!(__tmp_35 = 4_i16);
                            &mut __tmp_35
                        })
                    )
                );
                &mut __tmp_34
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_36 = m.end());
                &mut __tmp_36
            })
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_37: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_37 = 7_i16);
                &mut __tmp_37
            },
            || 0_u32,
        )) = 7_u32
    };
    {
        temporary!(__tmp_38: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_38 = 8_i16);
                &mut __tmp_38
            },
            || 0_u32,
        )) = 8_u32
    };
    {
        temporary!(__tmp_39: i16 );
        (*m.subscript_move(
            {
                temporary!(__tmp_39 = 9_i16);
                &mut __tmp_39
            },
            || 0_u32,
        )) = 9_u32
    };
    assert!((((*r).len()) == (6_usize)));
    {
        temporary!(__tmp_40: i16 );
        assert!(
            ((m.erase_key(
                &(*{
                    temporary!(__tmp_40 = 10_i16);
                    &mut __tmp_40
                })
            )) == (0_usize))
        )
    };
    let mut key9: i32 = 9;
    {
        temporary!(__tmp_41: i16 );
        assert!(
            ((m.erase_key(
                &(*{
                    temporary!(__tmp_41 = (key9 as i16));
                    &mut __tmp_41
                })
            )) == (1_usize))
        )
    };
    assert!((((*r).len()) == (5_usize)));
    object!(cit, BidirectionalIterator<(i16, u32)>, |cit| {
        temporary!(__tmp_43: i16 );
        temporary!(__tmp_42: BidirectionalIterator<(i16, u32)> );
        CopyConstructible::copy_constructor(
            (cit),
            ({
                temporary!(
                    __tmp_42 = m.find(
                        &(*{
                            temporary!(__tmp_43 = 7_i16);
                            &mut __tmp_43
                        })
                    )
                );
                &mut __tmp_42
            })
            .bind_lvalue_const(),
        )
    });
    let mut next: BidirectionalIterator<(i16, u32)> = m.erase(&{
        let mut __v: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor((&raw mut __v), (&mut cit).bind_lvalue_const());
        __v
    });
    {
        temporary!(__tmp_45: i16 );
        temporary!(__tmp_44: BidirectionalIterator<(i16, u32)> );
        assert!(Cpp17EqualityComparable::is_equal(
            (&mut next).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_44 = m.find(
                        &(*{
                            temporary!(__tmp_45 = 8_i16);
                            &mut __tmp_45
                        })
                    )
                );
                &mut __tmp_44
            })
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_46: BidirectionalIterator<(i16, u32)> );
        &mut *MoveAssignable::move_assign(
            (&mut next).bind_lvalue().as_ptr(),
            ({
                temporary!(
                    __tmp_46 = m.erase(&{
                        let mut __v: BidirectionalIterator<(i16, u32)> =
                            ZeroInitialization::zero_init();
                        CopyConstructible::copy_constructor(
                            (&raw mut __v),
                            (&mut next).bind_lvalue_const(),
                        );
                        __v
                    })
                );
                &mut __tmp_46
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_47: BidirectionalIterator<(i16, u32)> );
        assert!(Cpp17EqualityComparable::is_equal(
            (&mut next).bind_lvalue_const(),
            ({
                temporary!(__tmp_47 = m.end());
                &mut __tmp_47
            })
            .bind_lvalue_const()
        ))
    };
    assert!((((*r).len()) == (3_usize)));
    {
        temporary!(__tmp_49: i16 );
        temporary!(__tmp_48: BidirectionalIterator<(i16, u32)> );
        temporary!(__tmp_50: BidirectionalIterator<(i16, u32)> );
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_48 = m.find(
                        &(*{
                            temporary!(__tmp_49 = 8_i16);
                            &mut __tmp_49
                        })
                    )
                );
                &mut __tmp_48
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_50 = m.end());
                &mut __tmp_50
            })
            .bind_lvalue_const()
        ))
    };
    let mut other_map: Map<(i32, i64), ((i32, i64), f64)> = Map::new();
    assert!(((other_map.len()) == (0_usize)));
    let mut key0: (i32, i64) = {
        temporary!(__tmp_51: i32 );
        (
            1,
            ((*{
                temporary!(__tmp_51 = 1);
                &mut __tmp_51
            }) as i64),
        )
    };
    let mut value: f64 = 2_f64;
    (*other_map.subscript(&key0, || 0_f64)) = value;
    value = (*other_map.subscript(&key0, || 0_f64));
    assert!(((other_map.len()) == (1_usize)));
    assert!(((*other_map.subscript(&key0, || 0_f64)) == (value)));
    assert!(((m.len()) == (3_usize)));
    let mut k: i32 = 0;
    {
        temporary!(__tmp_52: i16 );
        assert!(
            (((*m
                .get(
                    &(*{
                        temporary!(__tmp_52 = (k as i16));
                        &mut __tmp_52
                    })
                )
                .expect("out of range!"))
            .1) == (5_u32))
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_53: i16 );
        assert!(
            (((*m
                .get(
                    &(*{
                        temporary!(__tmp_53 = (k as i16));
                        &mut __tmp_53
                    })
                )
                .expect("out of range!"))
            .1) == (4_u32))
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_54: i16 );
        assert!(
            (((*m
                .get(
                    &(*{
                        temporary!(__tmp_54 = (k as i16));
                        &mut __tmp_54
                    })
                )
                .expect("out of range!"))
            .1) == (4_u32))
        )
    };
    let mut m2: Map<i32, (i32, bool)> = Map::new();
    assert!(((m2.len()) == (0_usize)));
    object!(indexes, CxxVector<i32>, |indexes| {
        DefaultConstructible::default_constructor((indexes))
    });
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                {
                    temporary!(__tmp_55: i32 );
                    CxxVector::push_back_rvalue(
                        (&mut indexes).bind_lvalue(),
                        ({
                            temporary!(__tmp_55 = (i as i32));
                            &mut __tmp_55
                        })
                        .bind_rvalue(),
                    )
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                {
                    temporary!(__tmp_56: i32 );
                    CxxVector::push_back_rvalue(
                        (&mut indexes).bind_lvalue(),
                        ({
                            temporary!(__tmp_56 = (i as i32));
                            &mut __tmp_56
                        })
                        .bind_rvalue(),
                    )
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                {
                    temporary!(__tmp_57: i32 );
                    CxxVector::push_back_rvalue(
                        (&mut indexes).bind_lvalue(),
                        ({
                            temporary!(__tmp_57 = (i as i32));
                            &mut __tmp_57
                        })
                        .bind_rvalue(),
                    )
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut indexes).bind_lvalue_const()))) {
            'for_body: {
                (*m2.subscript(
                    &(*CxxVector::element((&mut indexes).bind_lvalue(), (i as usize))),
                    || false,
                )) = ((i).wrapping_rem(2_u32) != 0);
            }
            i.prefix_inc();
        }
    }
    assert!(((m2.len()) == (CxxVector::size((&mut indexes).bind_lvalue_const()))));
    let mut last: i32 = -1_i32;
    {
        'loop_: for __begin1 in Iterator::new(m2.begin(), m2.end()) {
            let pair: *mut (i32, bool) =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            assert!((((*pair).0) > (last)));
            assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
            last = (*pair).0;
        }
    }
    let mut m3: Map<i32, (i32, i32)> = Map::new();
    let mut inserted: (BidirectionalIterator<(i32, i32)>, bool) = m3.emplace((1, 2));
    assert!(((inserted.1) as bool));
    assert!(
        (((*Indirection::indirection((&mut inserted.0).bind_lvalue_const()).as_ptr()).1) == (2))
    );
    let mut not_inserted: (BidirectionalIterator<(i32, i32)>, bool) = m3.emplace((1, 3));
    assert!(!(not_inserted.1));
    assert!(
        (((*Indirection::indirection((&mut not_inserted.0).bind_lvalue_const()).as_ptr()).1)
            == (2))
    );
    {
        temporary!(__tmp_59: (i32, i32) );
        m3.emplace({
            let mut __v: (i32, i32) = ZeroInitialization::zero_init();
            match (({
                temporary!(__tmp_59 = (4, 5));
                &mut __tmp_59
            } as *mut (i32, i32)),)
            {
                (__tmp_58,) => {
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(&raw mut __v)).0, (&raw mut (*__tmp_58).0,));
                        __return.write((*__arg0));
                    };
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(&raw mut __v)).1, (&raw mut (*__tmp_58).1,));
                        __return.write((*__arg0));
                    };
                }
            };
            __v
        })
    };
    assert!(((m3.len()) == (2_usize)));
    {
        temporary!(__tmp_60: i32 );
        assert!(
            ((*m3.subscript_move(
                {
                    temporary!(__tmp_60 = 1);
                    &mut __tmp_60
                },
                || 0_i32
            )) == (2))
        )
    };
    {
        temporary!(__tmp_61: i32 );
        assert!(
            ((*m3.subscript_move(
                {
                    temporary!(__tmp_61 = 4);
                    &mut __tmp_61
                },
                || 0_i32
            )) == (5))
        )
    };
    let mut hinted: BidirectionalIterator<(i32, i32)> = {
        temporary!(__tmp_62: BidirectionalIterator<(i32, i32)> );
        {
            let _ = {
                let mut __v: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_62 = m3.end());
                        &mut __tmp_62
                    })
                    .bind_lvalue_const(),
                );
                __v
            };
            m3.emplace((6, 7)).0
        }
    };
    assert!((((*Indirection::indirection((&mut hinted).bind_lvalue_const()).as_ptr()).1) == (7)));
    let mut key1: i32 = 1;
    let mut tried: (BidirectionalIterator<(i32, i32)>, bool) = {
        temporary!(__tmp_64: i32 );
        match (({
            temporary!(__tmp_64 = 9);
            &mut __tmp_64
        } as *mut i32),)
        {
            (__tmp_63,) => m3.try_emplace(key1, || (*__tmp_63)),
        }
    };
    assert!(!(tried.1));
    assert!((((*Indirection::indirection((&mut tried.0).bind_lvalue_const()).as_ptr()).1) == (2)));
    let mut key8: i32 = 8;
    let mut tried_new: (BidirectionalIterator<(i32, i32)>, bool) = {
        temporary!(__tmp_66: i32 );
        match (({
            temporary!(__tmp_66 = 9);
            &mut __tmp_66
        } as *mut i32),)
        {
            (__tmp_65,) => m3.try_emplace(key8, || (*__tmp_65)),
        }
    };
    assert!(((tried_new.1) as bool));
    {
        temporary!(__tmp_67: i32 );
        assert!(
            ((*m3.subscript_move(
                {
                    temporary!(__tmp_67 = 8);
                    &mut __tmp_67
                },
                || 0_i32
            )) == (9))
        )
    };
    assert!(((m3.len()) == (4_usize)));
    let mut points: Map<i32, (i32, Point)> = Map::new();
    let mut point_new: (BidirectionalIterator<(i32, Point)>, bool) = {
        temporary!(__tmp_69: i32 );
        temporary!(__tmp_71: i32 );
        match (
            ({
                temporary!(__tmp_69 = 3);
                &mut __tmp_69
            } as *mut i32),
            ({
                temporary!(__tmp_71 = 4);
                &mut __tmp_71
            } as *mut i32),
        ) {
            (__tmp_68, __tmp_70) => points.try_emplace(key1, || {
                let mut __v: Point = ZeroInitialization::zero_init();
                Point::constructor_2(&raw mut __v, (*__tmp_68), (*__tmp_70));
                __v
            }),
        }
    };
    assert!(((point_new.1) as bool));
    {
        temporary!(__tmp_72: i32 );
        assert!(
            (((*points.subscript_move(
                {
                    temporary!(__tmp_72 = 1);
                    &mut __tmp_72
                },
                || <Point>::default_constructed()
            ))
            .x) == (3))
        )
    };
    {
        temporary!(__tmp_73: i32 );
        assert!(
            (((*points.subscript_move(
                {
                    temporary!(__tmp_73 = 1);
                    &mut __tmp_73
                },
                || <Point>::default_constructed()
            ))
            .y) == (4))
        )
    };
    points.emplace((key8, {
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_2(&raw mut __v, 5, 6);
        __v
    }));
    {
        temporary!(__tmp_74: i32 );
        assert!(
            (((*points.subscript_move(
                {
                    temporary!(__tmp_74 = 8);
                    &mut __tmp_74
                },
                || <Point>::default_constructed()
            ))
            .x) == (5))
        )
    };
    {
        temporary!(__tmp_75: i32 );
        assert!(
            (((*points.subscript_move(
                {
                    temporary!(__tmp_75 = 8);
                    &mut __tmp_75
                },
                || <Point>::default_constructed()
            ))
            .y) == (6))
        )
    };
    assert!(((points.len()) == (2_usize)));
    let mut mi: BidirectionalIterator<(i32, i32)> = m3.begin();
    let mr: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*PrefixIncrement::prefix_increment((&mut mi).bind_lvalue()).as_ptr());
    assert!(
        ((mr) == (&mut mi as *mut BidirectionalIterator<(i32, i32)>))
            && (((*Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr()).0) == (4))
    );
    let md: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*PrefixDecrement::prefix_decrement((&mut mi).bind_lvalue()).as_ptr());
    assert!(
        ((md) == (&mut mi as *mut BidirectionalIterator<(i32, i32)>))
            && (((*Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr()).0) == (1))
    );
    k = 0;
    let value_0: *const u32 = {
        temporary!(__tmp_76: i16 );
        &raw const (*m
            .get(
                &(*{
                    temporary!(__tmp_76 = (k as i16));
                    &mut __tmp_76
                }),
            )
            .expect("out of range!"))
        .1
    };
    assert!(
        ((((((((m.len()).wrapping_add((x1 as usize))).wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
        .wrapping_add((x4 as usize)))
        .wrapping_add((x5 as usize)))
        .wrapping_add(((*value_0) as usize)))
            == (21_usize))
    );
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    let mut ptr_counts: Map<*mut i32, (*mut i32, i32)> = Map::new();
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) = 1;
    ptr_key = (&mut pk2 as *mut i32);
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) = 2;
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) += 3;
    assert!(((ptr_counts.len()) == (2_usize)));
    assert!(((*ptr_counts.subscript(&ptr_key, || 0_i32)) == (5)));
    ptr_key = (&mut pk1 as *mut i32);
    assert!(((*ptr_counts.subscript(&ptr_key, || 0_i32)) == (1)));
    {
        temporary!(__tmp_77: *mut i32 );
        (*ptr_counts.subscript_move(
            {
                temporary!(__tmp_77 = (&mut pk2 as *mut i32));
                &mut __tmp_77
            },
            || 0_i32,
        )) += 1
    };
    {
        temporary!(__tmp_78: *mut i32 );
        assert!(
            ((*ptr_counts.subscript_move(
                {
                    temporary!(__tmp_78 = (&mut pk2 as *mut i32));
                    &mut __tmp_78
                },
                || 0_i32
            )) == (6))
        )
    };
    assert!(((pk1) == (0)) && ((pk2) == (0)));
    {
        let mut t: Map<i64, (i64, i32)> = Map::new();
        {
            temporary!(__tmp_79: i64 );
            (*t.subscript_move(
                {
                    temporary!(__tmp_79 = 1_i64);
                    &mut __tmp_79
                },
                || 0_i32,
            )) = 5
        };
        {
            temporary!(__tmp_80: i64 );
            (*t.subscript_move(
                {
                    temporary!(__tmp_80 = 2_i64);
                    &mut __tmp_80
                },
                || 0_i32,
            )) += 3
        };
        {
            temporary!(__tmp_81: i64 );
            (*t.subscript_move(
                {
                    temporary!(__tmp_81 = 3_i64);
                    &mut __tmp_81
                },
                || 0_i32,
            ))
            .postfix_inc()
        };
        let r: *mut i32 = {
            temporary!(__tmp_82: i64 );
            &mut (*t.subscript_move(
                {
                    temporary!(__tmp_82 = 1_i64);
                    &mut __tmp_82
                },
                || 0_i32,
            ))
        };
        (*r) = 6;
        let mut p: *mut i32 = {
            temporary!(__tmp_83: i64 );
            (&mut (*t.subscript_move(
                {
                    temporary!(__tmp_83 = 2_i64);
                    &mut __tmp_83
                },
                || 0_i32,
            )) as *mut i32)
        };
        (*p) = 4;
        {
            temporary!(__tmp_84: i64 );
            inc_2(
                &mut (*t.subscript_move(
                    {
                        temporary!(__tmp_84 = 3_i64);
                        &mut __tmp_84
                    },
                    || 0_i32,
                )),
            )
        };
        {
            temporary!(__tmp_85: i64 );
            temporary!(__tmp_86: i64 );
            Swappable::swap(
                (&mut (*t.subscript_move(
                    {
                        temporary!(__tmp_85 = 1_i64);
                        &mut __tmp_85
                    },
                    || 0_i32,
                )))
                    .bind_lvalue(),
                (&mut (*t.subscript_move(
                    {
                        temporary!(__tmp_86 = 2_i64);
                        &mut __tmp_86
                    },
                    || 0_i32,
                )))
                    .bind_lvalue(),
            )
        };
        let mut x: i32 = {
            temporary!(__tmp_87: i64 );
            temporary!(__tmp_88: i64 );
            ((*t.subscript_move(
                {
                    temporary!(__tmp_87 = 1_i64);
                    &mut __tmp_87
                },
                || 0_i32,
            )) + (*t.subscript_move(
                {
                    temporary!(__tmp_88 = 2_i64);
                    &mut __tmp_88
                },
                || 0_i32,
            )))
        };
        {
            temporary!(__tmp_89: i64 );
            temporary!(__tmp_90: i64 );
            temporary!(__tmp_91: i64 );
            assert!(
                ((((x) == (10))
                    && ((*t.subscript_move(
                        {
                            temporary!(__tmp_89 = 1_i64);
                            &mut __tmp_89
                        },
                        || 0_i32
                    )) == (4)))
                    && ((*t.subscript_move(
                        {
                            temporary!(__tmp_90 = 2_i64);
                            &mut __tmp_90
                        },
                        || 0_i32
                    )) == (6)))
                    && ((*t.subscript_move(
                        {
                            temporary!(__tmp_91 = 3_i64);
                            &mut __tmp_91
                        },
                        || 0_i32
                    )) == (2))
            )
        };
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
