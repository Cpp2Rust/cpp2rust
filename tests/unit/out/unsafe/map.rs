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
pub unsafe fn bar_1(x: LvalueRef<u32>) {
    let x = (x.as_ptr() as *mut u32);
    (*x) = (*x).wrapping_add(1_u32);
}
pub unsafe fn inc_2(x: LvalueRef<i32>) {
    let x = (x.as_ptr() as *mut i32);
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
    object!(m, (Map<i16, (i16, u32)>), |m| (m).write(Map::new()));
    (*(m).subscript_move((&mut (0_i16)), || 0_u32)) = 1_u32;
    (*(m).subscript_move((&mut (1_i16)), || 0_u32)) = 2_u32;
    (*(m).subscript_move((&mut (2_i16)), || 0_u32)) = 3_u32;
    {
        temporary!(__tmp_0: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_0, (&raw mut __tmp_0).write((m).len()))) == (3_usize)))
    };
    assert!(((*(m).subscript_move((&mut (0_i16)), || 0_u32)) == (1_u32)));
    assert!(((*(m).subscript_move((&mut (1_i16)), || 0_u32)) == (2_u32)));
    assert!(((*(m).subscript_move((&mut (2_i16)), || 0_u32)) == (3_u32)));
    let mut x: i32 = 4;
    (*(m).subscript_move((&mut (1_i16)), || 0_u32)) = (x as u32);
    {
        temporary!(__tmp_1: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_1, (&raw mut __tmp_1).write((m).len()))) == (3_usize)))
    };
    assert!(((*(m).subscript_move((&mut (0_i16)), || 0_u32)) == (1_u32)));
    assert!(((*(m).subscript_move((&mut (1_i16)), || 0_u32)) == (4_u32)));
    assert!(((*(m).subscript_move((&mut (2_i16)), || 0_u32)) == (3_u32)));
    foo_0((*(m).subscript_move((&mut (0_i16)), || 0_u32)));
    assert!(((*(m).subscript_move((&mut (0_i16)), || 0_u32)) == (1_u32)));
    bar_1(LvalueRef::bind(
        &mut (*(m).subscript_move((&mut (2_i16)), || 0_u32)),
    ));
    assert!(((*(m).subscript_move((&mut (2_i16)), || 0_u32)) == (4_u32)));
    (*(m).subscript_move((&mut (0_i16)), || 0_u32)) = (*(m)
        .subscript_move((&mut (0_i16)), || 0_u32))
    .wrapping_add((*(m).subscript_move((&mut (2_i16)), || 0_u32)));
    assert!(((*(m).subscript_move((&mut (0_i16)), || 0_u32)) == (5_u32)));
    object!(end, (BidirectionalIterator<(i16, u32)>), |end| (end)
        .write((m).end()));
    object!(it, (BidirectionalIterator<(i16, u32)>), |it| (it)
        .write((m).find(&(1_i16))));
    object!(const_it, (BidirectionalIterator<(i16, u32)>), |const_it| {
        temporary!(__tmp_2: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        CopyConstructible::copy_constructor(
            (const_it),
            (temporary!(__tmp_2, (&raw mut __tmp_2).write((m).find(&(10_i16)))))
                .bind_lvalue_const(),
        )
    });
    let mut x1: u32 = {
        temporary!(__tmp_3: *mut (i16, u32) = ZeroInitialization::zero_init());
        if Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (&mut end).bind_lvalue_const(),
        ) {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_3,
                (&raw mut __tmp_3)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .1
        }
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = {
        temporary!(__tmp_5: *const (i16, u32) = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_4: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut const_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_4,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_4),
                        (&mut end).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_5,
                (&raw mut __tmp_5)
                    .write(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr())
            )))
            .1
        }
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = {
        temporary!(__tmp_7: *mut (i16, u32) = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_6: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(__tmp_6, (&raw mut __tmp_6).write((m).end()))).bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_7,
                (&raw mut __tmp_7)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .1
        }
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = {
        temporary!(__tmp_10: *const (i16, u32) = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_9: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            temporary!(__tmp_8: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut const_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_8),
                        (temporary!(__tmp_9, (&raw mut __tmp_9).write((m).end())))
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_10,
                (&raw mut __tmp_10)
                    .write(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr())
            )))
            .1
        }
    };
    assert!(((x4) == (0_u32)));
    (*(m).subscript_move((&mut (4_i16)), || 0_u32)) = 5_u32;
    object!(it4, (BidirectionalIterator<(i16, u32)>), |it4| (it4)
        .write((m).find(&(4_i16))));
    let mut p: *mut u32 = {
        temporary!(__tmp_11: *mut (i16, u32) = ZeroInitialization::zero_init());
        (&mut (*(*temporary!(
            __tmp_11,
            (&raw mut __tmp_11)
                .write(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr())
        )))
        .1 as *mut u32)
    };
    let mut x5: u32 = (*p);
    assert!(((*(m).subscript_move((&mut (4_i16)), || 0_u32)) == (5_u32)));
    {
        temporary!(__tmp_12: *mut (i16, u32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_12,
                (&raw mut __tmp_12)
                    .write(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr())
            )))
            .1) == (5_u32))
        )
    };
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    assert!(((*(m).subscript_move((&mut (4_i16)), || 0_u32)) == (6_u32)));
    {
        temporary!(__tmp_13: *mut (i16, u32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_13,
                (&raw mut __tmp_13)
                    .write(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr())
            )))
            .1) == (6_u32))
        )
    };
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(
        const_it4,
        (BidirectionalIterator<(i16, u32)>),
        |const_it4| {
            temporary!(__tmp_14: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            CopyConstructible::copy_constructor(
                (const_it4),
                (temporary!(__tmp_14, (&raw mut __tmp_14).write((m).find(&(4_i16)))))
                    .bind_lvalue_const(),
            )
        }
    );
    assert!(
        (((*Indirection::indirection((&mut const_it4).bind_lvalue_const()).as_ptr()).1) == (6_u32))
    );
    let r: *mut Map<i16, (i16, u32)> = &mut m;
    {
        temporary!(__tmp_15: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_15, (&raw mut __tmp_15).write((*r).len()))) == (4_usize)))
    };
    {
        temporary!(__tmp_16: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_16, (&raw mut __tmp_16).write((m).find(&(4_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_17, (&raw mut __tmp_17).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_18: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        {
            let mut __v: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                (*r).erase(
                    &*(temporary!(
                        __tmp_18,
                        CopyConstructible::copy_constructor(
                            (&raw mut __tmp_18),
                            (&mut it4).bind_lvalue_const()
                        )
                    ))
                    .bind_parameter_object()
                    .as_ptr(),
                ),
            );
        }
    };
    {
        temporary!(__tmp_19: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_19, (&raw mut __tmp_19).write((*r).len()))) == (3_usize)))
    };
    {
        temporary!(__tmp_20: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_20, (&raw mut __tmp_20).write((m).find(&(4_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_21, (&raw mut __tmp_21).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    (*(m).subscript_move((&mut (7_i16)), || 0_u32)) = 7_u32;
    (*(m).subscript_move((&mut (8_i16)), || 0_u32)) = 8_u32;
    (*(m).subscript_move((&mut (9_i16)), || 0_u32)) = 9_u32;
    {
        temporary!(__tmp_22: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_22, (&raw mut __tmp_22).write((*r).len()))) == (6_usize)))
    };
    assert!((((m).erase_key(&(10_i16))) == (0_usize)));
    let mut key9: i32 = 9;
    assert!((((m).erase_key(&(key9 as i16))) == (1_usize)));
    {
        temporary!(__tmp_23: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_23, (&raw mut __tmp_23).write((*r).len()))) == (5_usize)))
    };
    object!(cit, (BidirectionalIterator<(i16, u32)>), |cit| {
        temporary!(__tmp_24: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        CopyConstructible::copy_constructor(
            (cit),
            (temporary!(__tmp_24, (&raw mut __tmp_24).write((m).find(&(7_i16)))))
                .bind_lvalue_const(),
        )
    });
    object!(next, (BidirectionalIterator<(i16, u32)>), |next| {
        temporary!(__tmp_25: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        (next).write(
            (m).erase(
                &*(temporary!(
                    __tmp_25,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_25),
                        (&mut cit).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object()
                .as_ptr(),
            ),
        )
    });
    {
        temporary!(__tmp_26: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(__tmp_26, (&raw mut __tmp_26).write((m).find(&(8_i16)))))
                    .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_28: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        &mut *MoveAssignable::move_assign(
            (&mut next).bind_lvalue(),
            (temporary!(
                __tmp_27,
                (&raw mut __tmp_27).write(
                    (m).erase(
                        &*(temporary!(
                            __tmp_28,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_28),
                                (&mut next).bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object()
                        .as_ptr()
                    )
                )
            ))
            .bind_rvalue(),
        )
        .as_ptr()
    };
    {
        temporary!(__tmp_29: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(__tmp_29, (&raw mut __tmp_29).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_30: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_30, (&raw mut __tmp_30).write((*r).len()))) == (3_usize)))
    };
    {
        temporary!(__tmp_31: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_31, (&raw mut __tmp_31).write((m).find(&(8_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_32, (&raw mut __tmp_32).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    object!(
        other_map,
        (Map<(i32, i64), ((i32, i64), f64)>),
        |other_map| (other_map).write(Map::new())
    );
    {
        temporary!(__tmp_33: usize = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_33, (&raw mut __tmp_33).write((other_map).len()))) == (0_usize))
        )
    };
    object!(key0, ((i32, i64)), |key0| (key0).write(((1), (1 as i64))));
    let mut value: f64 = 2_f64;
    (*(other_map).subscript(&(key0), || 0_f64)) = value;
    value = (*(other_map).subscript(&(key0), || 0_f64));
    {
        temporary!(__tmp_34: usize = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_34, (&raw mut __tmp_34).write((other_map).len()))) == (1_usize))
        )
    };
    assert!(((*(other_map).subscript(&(key0), || 0_f64)) == (value)));
    {
        temporary!(__tmp_35: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_35, (&raw mut __tmp_35).write((m).len()))) == (3_usize)))
    };
    let mut k: i32 = 0;
    assert!((((*(m).get(&(k as i16)).expect("out of range!")).1) == (5_u32)));
    k.prefix_inc();
    assert!((((*(m).get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    k.prefix_inc();
    assert!((((*(m).get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    object!(m2, (Map<i32, (i32, bool)>), |m2| (m2).write(Map::new()));
    {
        temporary!(__tmp_36: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_36, (&raw mut __tmp_36).write((m2).len()))) == (0_usize)))
    };
    object!(indexes, (CxxVector<i32>), |indexes| {
        DefaultConstructible::default_constructor((indexes))
    });
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut indexes).bind_lvalue_const()))) {
            'for_body: {
                (*(m2).subscript(
                    &(*CxxVector::element((&mut indexes).bind_lvalue(), (i as usize))),
                    || false,
                )) = ((i).wrapping_rem(2_u32) != 0);
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_37: usize = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_37, (&raw mut __tmp_37).write((m2).len())))
                == (CxxVector::size((&mut indexes).bind_lvalue_const())))
        )
    };
    let mut last: i32 = -1_i32;
    {
        object!(__begin1, (BidirectionalIterator<(i32, bool)>), |__begin1| {
            (__begin1).write((m2).begin())
        });
        object!(__end1, (BidirectionalIterator<(i32, bool)>), |__end1| {
            (__end1).write((m2).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let pair: *mut (i32, bool) =
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            assert!((((*pair).0) > (last)));
            assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
            last = (*pair).0;
        }
    }
    object!(m3, (Map<i32, (i32, i32)>), |m3| (m3).write(Map::new()));
    object!(
        inserted,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |inserted| (inserted).write((m3).emplace({
            let mut __v: (i32, i32) = ZeroInitialization::zero_init();
            (&raw mut __v).write(((1), (2)));
            __v
        }))
    );
    assert!((((inserted).1) as bool));
    {
        temporary!(__tmp_38: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_38,
                (&raw mut __tmp_38).write(
                    Indirection::indirection((&mut (inserted).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1) == (2))
        )
    };
    object!(
        not_inserted,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |not_inserted| (not_inserted).write((m3).emplace({
            let mut __v: (i32, i32) = ZeroInitialization::zero_init();
            (&raw mut __v).write(((1), (3)));
            __v
        }))
    );
    assert!((!((not_inserted).1)));
    {
        temporary!(__tmp_39: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_39,
                (&raw mut __tmp_39).write(
                    Indirection::indirection((&mut (not_inserted).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1) == (2))
        )
    };
    {
        temporary!(__tmp_41: (i32, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                ZeroInitialization::zero_init();
            (&raw mut __v).write((m3).emplace({
                let mut __v: (i32, i32) = ZeroInitialization::zero_init();
                match ((temporary!(__tmp_41, (&raw mut __tmp_41).write(((4), (5))))
                    as *mut (i32, i32)),)
                {
                    (__tmp_40,) => {
                        {
                            let (__return, (__arg0,)) = (
                                &raw mut (*(&raw mut __v)).0,
                                ((&mut (*__tmp_40).0).bind_rvalue(),),
                            );
                            let __arg0 = (__arg0.as_ptr() as *mut i32);
                            __return.write((*__arg0));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                &raw mut (*(&raw mut __v)).1,
                                ((&mut (*__tmp_40).1).bind_rvalue(),),
                            );
                            let __arg0 = (__arg0.as_ptr() as *mut i32);
                            __return.write((*__arg0));
                        };
                    }
                };
                __v
            }));
        }
    };
    {
        temporary!(__tmp_42: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_42, (&raw mut __tmp_42).write((m3).len()))) == (2_usize)))
    };
    assert!(((*(m3).subscript_move((&mut (1)), || 0_i32)) == (2)));
    assert!(((*(m3).subscript_move((&mut (4)), || 0_i32)) == (5)));
    object!(hinted, (BidirectionalIterator<(i32, i32)>), |hinted| {
        temporary!(__tmp_44: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            let _ = (temporary!(
                __tmp_43,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_43),
                    (temporary!(__tmp_44, (&raw mut __tmp_44).write((m3).end())))
                        .bind_lvalue_const()
                )
            ))
            .bind_parameter_object();
            (hinted).write(
                (m3).emplace({
                    let mut __v: (i32, i32) = ZeroInitialization::zero_init();
                    (&raw mut __v).write(((6), (7)));
                    __v
                })
                .0,
            )
        }
    });
    {
        temporary!(__tmp_45: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_45,
                (&raw mut __tmp_45)
                    .write(Indirection::indirection((&mut hinted).bind_lvalue_const()).as_ptr())
            )))
            .1) == (7))
        )
    };
    let mut key1: i32 = 1;
    object!(
        tried,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |tried| {
            temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
            match ((temporary!(__tmp_47 = 9) as *mut i32),) {
                (__tmp_46,) => (tried).write((m3).try_emplace((key1), || (*__tmp_46))),
            }
        }
    );
    assert!((!((tried).1)));
    {
        temporary!(__tmp_48: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_48,
                (&raw mut __tmp_48)
                    .write(Indirection::indirection((&mut (tried).0).bind_lvalue_const()).as_ptr())
            )))
            .1) == (2))
        )
    };
    let mut key8: i32 = 8;
    object!(
        tried_new,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |tried_new| {
            temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
            match ((temporary!(__tmp_50 = 9) as *mut i32),) {
                (__tmp_49,) => (tried_new).write((m3).try_emplace((key8), || (*__tmp_49))),
            }
        }
    );
    assert!((((tried_new).1) as bool));
    assert!(((*(m3).subscript_move((&mut (8)), || 0_i32)) == (9)));
    {
        temporary!(__tmp_51: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_51, (&raw mut __tmp_51).write((m3).len()))) == (4_usize)))
    };
    object!(points, (Map<i32, (i32, Point)>), |points| (points)
        .write(Map::new()));
    object!(
        point_new,
        ((BidirectionalIterator<(i32, Point)>, bool)),
        |point_new| {
            temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_55: i32 = ZeroInitialization::zero_init());
            match (
                (temporary!(__tmp_53 = 3) as *mut i32),
                (temporary!(__tmp_55 = 4) as *mut i32),
            ) {
                (__tmp_52, __tmp_54) => (point_new).write((points).try_emplace((key1), || {
                    let mut __v: Point = ZeroInitialization::zero_init();
                    Point::constructor_2(&raw mut __v, (*__tmp_52), (*__tmp_54));
                    __v
                })),
            }
        }
    );
    assert!((((point_new).1) as bool));
    assert!((((*(points).subscript_move((&mut (1)), || <Point>::default_constructed())).x) == (3)));
    assert!((((*(points).subscript_move((&mut (1)), || <Point>::default_constructed())).y) == (4)));
    {
        let mut __v: (BidirectionalIterator<(i32, Point)>, bool) = ZeroInitialization::zero_init();
        (&raw mut __v).write((points).emplace({
            let mut __v: (i32, Point) = ZeroInitialization::zero_init();
            (&raw mut __v).write((
                (key8),
                ({
                    let mut __v: Point = ZeroInitialization::zero_init();
                    Point::constructor_2(&raw mut __v, 5, 6);
                    __v
                }),
            ));
            __v
        }));
    };
    assert!((((*(points).subscript_move((&mut (8)), || <Point>::default_constructed())).x) == (5)));
    assert!((((*(points).subscript_move((&mut (8)), || <Point>::default_constructed())).y) == (6)));
    {
        temporary!(__tmp_56: usize = ZeroInitialization::zero_init());
        assert!(((*temporary!(__tmp_56, (&raw mut __tmp_56).write((points).len()))) == (2_usize)))
    };
    object!(mi, (BidirectionalIterator<(i32, i32)>), |mi| (mi)
        .write((m3).begin()));
    let mr: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*PrefixIncrement::prefix_increment((&mut mi).bind_lvalue()).as_ptr());
    {
        temporary!(__tmp_57: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((mr) == (&mut mi as *mut BidirectionalIterator<(i32, i32)>))
                && (((*(*temporary!(
                    __tmp_57,
                    (&raw mut __tmp_57)
                        .write(Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr())
                )))
                .0) == (4)))
        )
    };
    let md: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*PrefixDecrement::prefix_decrement((&mut mi).bind_lvalue()).as_ptr());
    {
        temporary!(__tmp_58: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((md) == (&mut mi as *mut BidirectionalIterator<(i32, i32)>))
                && (((*(*temporary!(
                    __tmp_58,
                    (&raw mut __tmp_58)
                        .write(Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr())
                )))
                .0) == (1)))
        )
    };
    k = 0;
    let value_0: *const u32 = &raw const (*(m).get(&(k as i16)).expect("out of range!")).1;
    {
        temporary!(__tmp_59: usize = ZeroInitialization::zero_init());
        assert!(
            ((((((((*temporary!(__tmp_59, (&raw mut __tmp_59).write((m).len())))
                .wrapping_add((x1 as usize)))
            .wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
            .wrapping_add((x4 as usize)))
            .wrapping_add((x5 as usize)))
            .wrapping_add(((*value_0) as usize)))
                == (21_usize))
        )
    };
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    object!(ptr_counts, (Map<*mut i32, (*mut i32, i32)>), |ptr_counts| {
        (ptr_counts).write(Map::new())
    });
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    (*(ptr_counts).subscript(&(ptr_key), || 0_i32)) = 1;
    ptr_key = (&mut pk2 as *mut i32);
    (*(ptr_counts).subscript(&(ptr_key), || 0_i32)) = 2;
    (*(ptr_counts).subscript(&(ptr_key), || 0_i32)) += 3;
    {
        temporary!(__tmp_60: usize = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_60, (&raw mut __tmp_60).write((ptr_counts).len()))) == (2_usize))
        )
    };
    assert!(((*(ptr_counts).subscript(&(ptr_key), || 0_i32)) == (5)));
    ptr_key = (&mut pk1 as *mut i32);
    assert!(((*(ptr_counts).subscript(&(ptr_key), || 0_i32)) == (1)));
    (*(ptr_counts).subscript_move((&mut (&mut pk2 as *mut i32)), || 0_i32)) += 1;
    assert!(((*(ptr_counts).subscript_move((&mut (&mut pk2 as *mut i32)), || 0_i32)) == (6)));
    assert!((((pk1) == (0)) && ((pk2) == (0))));
    {
        object!(t, (Map<i64, (i64, i32)>), |t| (t).write(Map::new()));
        (*(t).subscript_move((&mut (1_i64)), || 0_i32)) = 5;
        (*(t).subscript_move((&mut (2_i64)), || 0_i32)) += 3;
        (*(t).subscript_move((&mut (3_i64)), || 0_i32)).postfix_inc();
        let r: *mut i32 = &mut (*(t).subscript_move((&mut (1_i64)), || 0_i32));
        (*r) = 6;
        let mut p: *mut i32 = (&mut (*(t).subscript_move((&mut (2_i64)), || 0_i32)) as *mut i32);
        (*p) = 4;
        inc_2(LvalueRef::bind(
            &mut (*(t).subscript_move((&mut (3_i64)), || 0_i32)),
        ));
        Swappable::swap(
            (&mut (*(t).subscript_move((&mut (1_i64)), || 0_i32))).bind_lvalue(),
            (&mut (*(t).subscript_move((&mut (2_i64)), || 0_i32))).bind_lvalue(),
        );
        let mut x: i32 = ((*(t).subscript_move((&mut (1_i64)), || 0_i32))
            + (*(t).subscript_move((&mut (2_i64)), || 0_i32)));
        assert!(
            (((((x) == (10)) && ((*(t).subscript_move((&mut (1_i64)), || 0_i32)) == (4)))
                && ((*(t).subscript_move((&mut (2_i64)), || 0_i32)) == (6)))
                && ((*(t).subscript_move((&mut (3_i64)), || 0_i32)) == (2)))
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
