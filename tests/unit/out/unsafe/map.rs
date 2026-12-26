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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
    assert!((((m).len()) == (3_usize)));
    assert!(((*(m).subscript_move((&mut (0_i16)), || 0_u32)) == (1_u32)));
    assert!(((*(m).subscript_move((&mut (1_i16)), || 0_u32)) == (2_u32)));
    assert!(((*(m).subscript_move((&mut (2_i16)), || 0_u32)) == (3_u32)));
    let mut x: i32 = 4;
    (*(m).subscript_move((&mut (1_i16)), || 0_u32)) = (x as u32);
    assert!((((m).len()) == (3_usize)));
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
        temporary!(__tmp_0: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Constructor::construct(
            (const_it),
            (
                (temporary!(__tmp_0, (&raw mut __tmp_0).write((m).find(&(10_i16)))))
                    .bind_lvalue_const(),
            ),
        )
    });
    let mut x1: u32 = {
        temporary!(__tmp_1: *mut (i16, u32) = ZeroInitialization::zero_init());
        if Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (&mut end).bind_lvalue_const(),
        ) {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_1,
                (&raw mut __tmp_1)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .1
        }
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = {
        temporary!(__tmp_3: *const (i16, u32) = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_2: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut const_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_2,
                    Constructor::construct((&raw mut __tmp_2), ((&mut end).bind_lvalue_const(),))
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_3,
                (&raw mut __tmp_3)
                    .write(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr())
            )))
            .1
        }
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = {
        temporary!(__tmp_5: *mut (i16, u32) = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_4: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(__tmp_4, (&raw mut __tmp_4).write((m).end()))).bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_5,
                (&raw mut __tmp_5)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .1
        }
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = {
        temporary!(__tmp_8: *const (i16, u32) = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_7: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut const_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_6,
                    Constructor::construct(
                        (&raw mut __tmp_6),
                        ((temporary!(__tmp_7, (&raw mut __tmp_7).write((m).end())))
                            .bind_lvalue_const(),)
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_8,
                (&raw mut __tmp_8)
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
        temporary!(__tmp_9: *mut (i16, u32) = ZeroInitialization::zero_init());
        (&mut (*(*temporary!(
            __tmp_9,
            (&raw mut __tmp_9)
                .write(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr())
        )))
        .1 as *mut u32)
    };
    let mut x5: u32 = (*p);
    assert!(((*(m).subscript_move((&mut (4_i16)), || 0_u32)) == (5_u32)));
    {
        temporary!(__tmp_10: *mut (i16, u32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_10,
                (&raw mut __tmp_10)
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
        temporary!(__tmp_11: *mut (i16, u32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_11,
                (&raw mut __tmp_11)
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
            temporary!(__tmp_12: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Constructor::construct(
                (const_it4),
                (
                    (temporary!(__tmp_12, (&raw mut __tmp_12).write((m).find(&(4_i16)))))
                        .bind_lvalue_const(),
                ),
            )
        }
    );
    assert!(
        (((*((Indirection::indirection((&mut const_it4).bind_lvalue_const())).as_ptr()
            as *const (i16, u32)))
            .1)
            == (6_u32))
    );
    let r: *mut Map<i16, (i16, u32)> = &mut m;
    assert!((((*r).len()) == (4_usize)));
    {
        temporary!(__tmp_13: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_13, (&raw mut __tmp_13).write((m).find(&(4_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_14, (&raw mut __tmp_14).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_15: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        {
            let mut __v: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                (*r).erase(
                    &*(temporary!(
                        __tmp_15,
                        Constructor::construct(
                            (&raw mut __tmp_15),
                            ((&mut it4).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object()
                    .as_ptr(),
                ),
            );
        }
    };
    assert!((((*r).len()) == (3_usize)));
    {
        temporary!(__tmp_16: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_16, (&raw mut __tmp_16).write((m).find(&(4_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_17, (&raw mut __tmp_17).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    (*(m).subscript_move((&mut (7_i16)), || 0_u32)) = 7_u32;
    (*(m).subscript_move((&mut (8_i16)), || 0_u32)) = 8_u32;
    (*(m).subscript_move((&mut (9_i16)), || 0_u32)) = 9_u32;
    assert!((((*r).len()) == (6_usize)));
    assert!((((m).erase_key(&(10_i16))) == (0_usize)));
    let mut key9: i32 = 9;
    assert!((((m).erase_key(&(key9 as i16))) == (1_usize)));
    assert!((((*r).len()) == (5_usize)));
    object!(cit, (BidirectionalIterator<(i16, u32)>), |cit| {
        temporary!(__tmp_18: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Constructor::construct(
            (cit),
            (
                (temporary!(__tmp_18, (&raw mut __tmp_18).write((m).find(&(7_i16)))))
                    .bind_lvalue_const(),
            ),
        )
    });
    object!(next, (BidirectionalIterator<(i16, u32)>), |next| {
        temporary!(__tmp_19: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        (next).write(
            (m).erase(
                &*(temporary!(
                    __tmp_19,
                    Constructor::construct((&raw mut __tmp_19), ((&mut cit).bind_lvalue_const(),))
                ))
                .bind_parameter_object()
                .as_ptr(),
            ),
        )
    });
    {
        temporary!(__tmp_20: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(__tmp_20, (&raw mut __tmp_20).write((m).find(&(8_i16)))))
                    .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_22: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut next).bind_lvalue(),
            (temporary!(
                __tmp_21,
                (&raw mut __tmp_21).write(
                    (m).erase(
                        &*(temporary!(
                            __tmp_22,
                            Constructor::construct(
                                (&raw mut __tmp_22),
                                ((&mut next).bind_lvalue_const(),)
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
        temporary!(__tmp_23: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(__tmp_23, (&raw mut __tmp_23).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    assert!((((*r).len()) == (3_usize)));
    {
        temporary!(__tmp_24: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_24, (&raw mut __tmp_24).write((m).find(&(8_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_25, (&raw mut __tmp_25).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    object!(
        other_map,
        (Map<(i32, i64), ((i32, i64), f64)>),
        |other_map| (other_map).write(Map::new())
    );
    assert!((((other_map).len()) == (0_usize)));
    object!(key0, ((i32, i64)), |key0| (key0).write(((1), (1 as i64))));
    let mut value: f64 = 2_f64;
    (*(other_map).subscript(&(key0), || 0_f64)) = value;
    value = (*(other_map).subscript(&(key0), || 0_f64));
    assert!((((other_map).len()) == (1_usize)));
    assert!(((*(other_map).subscript(&(key0), || 0_f64)) == (value)));
    assert!((((m).len()) == (3_usize)));
    let mut k: i32 = 0;
    assert!((((*(m).get(&(k as i16)).expect("out of range!")).1) == (5_u32)));
    k.prefix_inc();
    assert!((((*(m).get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    k.prefix_inc();
    assert!((((*(m).get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    object!(m2, (Map<i32, (i32, bool)>), |m2| (m2).write(Map::new()));
    assert!((((m2).len()) == (0_usize)));
    object!(indexes, (CxxVector<i32>), |indexes| Constructor::construct(
        (indexes),
        ()
    ));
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
    assert!((((m2).len()) == (CxxVector::size((&mut indexes).bind_lvalue_const()))));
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
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, bool)));
            assert!((((*pair).0) > (last)));
            assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
            last = (*pair).0;
        }
    }
    object!(m3, (Map<i32, (i32, i32)>), |m3| (m3).write(Map::new()));
    object!(
        inserted,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |inserted| (inserted).write((m3).emplace(map_emplace_constructed::<
            (i32, i32),
            CxxAllocator<(i32, i32)>,
            _,
            _,
        >((
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (2)),
        ))))
    );
    assert!((((inserted).1) as bool));
    {
        temporary!(__tmp_26: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_26,
                (&raw mut __tmp_26).write(
                    Indirection::indirection((&mut (inserted).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1) == (2))
        )
    };
    object!(
        not_inserted,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |not_inserted| (not_inserted).write((m3).emplace(map_emplace_constructed::<
            (i32, i32),
            CxxAllocator<(i32, i32)>,
            _,
            _,
        >((
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (3)),
        ))))
    );
    assert!((!((not_inserted).1)));
    {
        temporary!(__tmp_27: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_27,
                (&raw mut __tmp_27).write(
                    Indirection::indirection((&mut (not_inserted).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1) == (2))
        )
    };
    {
        temporary!(__tmp_28: (i32, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                ZeroInitialization::zero_init();
            (&raw mut __v).write((m3).emplace(map_emplace_constructed::<
                (i32, i32),
                CxxAllocator<(i32, i32)>,
                _,
                _,
            >((<RvalueRef<(i32, i32)>>::bind(
                temporary!(__tmp_28, (&raw mut __tmp_28).write(((4), (5)))),
            ),))));
        }
    };
    assert!((((m3).len()) == (2_usize)));
    assert!(((*(m3).subscript_move((&mut (1)), || 0_i32)) == (2)));
    assert!(((*(m3).subscript_move((&mut (4)), || 0_i32)) == (5)));
    object!(hinted, (BidirectionalIterator<(i32, i32)>), |hinted| {
        temporary!(__tmp_30: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        {
            let _ = (temporary!(
                __tmp_29,
                Constructor::construct(
                    (&raw mut __tmp_29),
                    (
                        (temporary!(__tmp_30, (&raw mut __tmp_30).write((m3).end())))
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object();
            (hinted).write(
                (m3).emplace(map_emplace_constructed::<
                    (i32, i32),
                    CxxAllocator<(i32, i32)>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_31 = 6)),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_32 = 7)),
                )))
                .0,
            )
        }
    });
    {
        temporary!(__tmp_33: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_33,
                (&raw mut __tmp_33)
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
            let __args = 9;
            (tried).write((m3).try_emplace((key1), || {
                map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
            }))
        }
    );
    assert!((!((tried).1)));
    {
        temporary!(__tmp_34: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_34,
                (&raw mut __tmp_34)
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
            let __args = 9;
            (tried_new).write((m3).try_emplace((key8), || {
                map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args)
            }))
        }
    );
    assert!((((tried_new).1) as bool));
    assert!(((*(m3).subscript_move((&mut (8)), || 0_i32)) == (9)));
    assert!((((m3).len()) == (4_usize)));
    object!(points, (Map<i32, (i32, Point)>), |points| (points)
        .write(Map::new()));
    object!(
        point_new,
        ((BidirectionalIterator<(i32, Point)>, bool)),
        |point_new| {
            let __args = {
                let mut __v: Point = ZeroInitialization::zero_init();
                Point::constructor_2(&raw mut __v, 3, 4);
                __v
            };
            (point_new).write((points).try_emplace((key1), || {
                map_emplace_constructed::<Point, CxxAllocator<(i32, Point)>, _, _>(__args)
            }))
        }
    );
    assert!((((point_new).1) as bool));
    assert!((((*(points).subscript_move((&mut (1)), || <Point>::default_constructed())).x) == (3)));
    assert!((((*(points).subscript_move((&mut (1)), || <Point>::default_constructed())).y) == (4)));
    {
        temporary!(__tmp_35: Point = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Point)>, bool) =
                ZeroInitialization::zero_init();
            (&raw mut __v).write((points).emplace(map_emplace_constructed::<
                (i32, Point),
                CxxAllocator<(i32, Point)>,
                _,
                _,
            >((
                <LvalueRef<i32>>::bind(&mut key8),
                <RvalueRef<Point>>::bind(temporary!(
                    __tmp_35,
                    Point::constructor_2(&raw mut __tmp_35, 5, 6)
                )),
            ))));
        }
    };
    assert!((((*(points).subscript_move((&mut (8)), || <Point>::default_constructed())).x) == (5)));
    assert!((((*(points).subscript_move((&mut (8)), || <Point>::default_constructed())).y) == (6)));
    assert!((((points).len()) == (2_usize)));
    object!(mi, (BidirectionalIterator<(i32, i32)>), |mi| (mi)
        .write((m3).begin()));
    let mr: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*PrefixIncrement::prefix_increment((&mut mi).bind_lvalue()).as_ptr());
    {
        temporary!(__tmp_36: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((mr) == (&mut mi as *mut BidirectionalIterator<(i32, i32)>))
                && (((*(*temporary!(
                    __tmp_36,
                    (&raw mut __tmp_36)
                        .write(Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr())
                )))
                .0) == (4)))
        )
    };
    let md: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*PrefixDecrement::prefix_decrement((&mut mi).bind_lvalue()).as_ptr());
    {
        temporary!(__tmp_37: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((md) == (&mut mi as *mut BidirectionalIterator<(i32, i32)>))
                && (((*(*temporary!(
                    __tmp_37,
                    (&raw mut __tmp_37)
                        .write(Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr())
                )))
                .0) == (1)))
        )
    };
    k = 0;
    let value_0: *const u32 = &raw const (*(m).get(&(k as i16)).expect("out of range!")).1;
    assert!(
        (((((((((m).len()).wrapping_add((x1 as usize))).wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
        .wrapping_add((x4 as usize)))
        .wrapping_add((x5 as usize)))
        .wrapping_add(((*value_0) as usize)))
            == (21_usize))
    );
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
    assert!((((ptr_counts).len()) == (2_usize)));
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
        swap(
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
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, i32)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (i32, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut (i32, i32),
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write(((cpp_move!(args_2)), (cpp_move!(args_3))));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, i32)>, (RvalueRef<(i32, i32)>,), OrphanRuleMarker>
    for (i32, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut (i32, i32),
        __args: (RvalueRef<(i32, i32)>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args = (args.as_ptr() as *mut (i32, i32));
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ((args).bind_rvalue(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Point)>,
        (LvalueRef<i32>, RvalueRef<Point>),
        OrphanRuleMarker,
    > for (i32, Point)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Point)>>,
        p: *mut (i32, Point),
        __args: (LvalueRef<i32>, RvalueRef<Point>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Point)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut Point);
        &({
            let __p: *mut (i32, Point) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
impl Constructor<()> for Point {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
