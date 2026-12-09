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
        let mut __tmp_0: i16;
        (*{
            __tmp_0 = 0_i16;
            &raw mut (*m.subscript_move(&mut __tmp_0, || 0_u32))
        }) = 1_u32
    };
    {
        let mut __tmp_1: i16;
        (*{
            __tmp_1 = 1_i16;
            &raw mut (*m.subscript_move(&mut __tmp_1, || 0_u32))
        }) = 2_u32
    };
    {
        let mut __tmp_2: i16;
        (*{
            __tmp_2 = 2_i16;
            &raw mut (*m.subscript_move(&mut __tmp_2, || 0_u32))
        }) = 3_u32
    };
    assert!(((m.len()) == (3_usize)));
    {
        let mut __tmp_3: i16;
        assert!(
            ((*{
                __tmp_3 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_3, || 0_u32))
            }) == (1_u32))
        )
    };
    {
        let mut __tmp_4: i16;
        assert!(
            ((*{
                __tmp_4 = 1_i16;
                &raw mut (*m.subscript_move(&mut __tmp_4, || 0_u32))
            }) == (2_u32))
        )
    };
    {
        let mut __tmp_5: i16;
        assert!(
            ((*{
                __tmp_5 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_5, || 0_u32))
            }) == (3_u32))
        )
    };
    let mut x: i32 = 4;
    {
        let mut __tmp_6: i16;
        (*{
            __tmp_6 = 1_i16;
            &raw mut (*m.subscript_move(&mut __tmp_6, || 0_u32))
        }) = (x as u32)
    };
    assert!(((m.len()) == (3_usize)));
    {
        let mut __tmp_7: i16;
        assert!(
            ((*{
                __tmp_7 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_7, || 0_u32))
            }) == (1_u32))
        )
    };
    {
        let mut __tmp_8: i16;
        assert!(
            ((*{
                __tmp_8 = 1_i16;
                &raw mut (*m.subscript_move(&mut __tmp_8, || 0_u32))
            }) == (4_u32))
        )
    };
    {
        let mut __tmp_9: i16;
        assert!(
            ((*{
                __tmp_9 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_9, || 0_u32))
            }) == (3_u32))
        )
    };
    {
        let mut __tmp_10: i16;
        foo_0(
            (*{
                __tmp_10 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_10, || 0_u32))
            }),
        )
    };
    {
        let mut __tmp_11: i16;
        assert!(
            ((*{
                __tmp_11 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_11, || 0_u32))
            }) == (1_u32))
        )
    };
    {
        let mut __tmp_12: i16;
        bar_1(
            &mut (*{
                __tmp_12 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_12, || 0_u32))
            }),
        )
    };
    {
        let mut __tmp_13: i16;
        assert!(
            ((*{
                __tmp_13 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_13, || 0_u32))
            }) == (4_u32))
        )
    };
    {
        let mut __tmp_14: i16;
        let mut __tmp_15: i16;
        let mut __tmp_16: i16;
        (*{
            __tmp_14 = 0_i16;
            &raw mut (*m.subscript_move(&mut __tmp_14, || 0_u32))
        }) = (*{
            __tmp_15 = 0_i16;
            &raw mut (*m.subscript_move(&mut __tmp_15, || 0_u32))
        })
        .wrapping_add(
            (*{
                __tmp_16 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_16, || 0_u32))
            }),
        )
    };
    {
        let mut __tmp_17: i16;
        assert!(
            ((*{
                __tmp_17 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_17, || 0_u32))
            }) == (5_u32))
        )
    };
    object!(end, BidirectionalIterator<(i16, u32)>, |end| (end)
        .write(m.end()));
    object!(it, BidirectionalIterator<(i16, u32)>, |it| (it)
        .write(m.find(&1_i16)));
    object!(const_it, BidirectionalIterator<(i16, u32)>, |const_it| {
        let mut __tmp_18: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(
            (const_it),
            ({
                (&raw mut __tmp_18).write(m.find(&10_i16));
                &mut __tmp_18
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
    let mut x2: u32 = if Cpp17EqualityComparable::is_equal(
        (&mut const_it).bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| {
            CopyConstructible::copy_constructor((__this), (&mut end).bind_lvalue_const())
        }))
        .bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()).1
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = if Cpp17EqualityComparable::is_equal(
        (&mut it).bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.end())))
        .bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).1
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = if {
        let mut __tmp_22: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            (temporary!(BidirectionalIterator<(i16, u32)>, |__this| {
                CopyConstructible::copy_constructor(
                    (__this),
                    ({
                        (&raw mut __tmp_22).write(m.end());
                        &mut __tmp_22
                    })
                    .bind_lvalue_const(),
                )
            }))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()).1
    };
    assert!(((x4) == (0_u32)));
    {
        let mut __tmp_23: i16;
        (*{
            __tmp_23 = 4_i16;
            &raw mut (*m.subscript_move(&mut __tmp_23, || 0_u32))
        }) = 5_u32
    };
    object!(it4, BidirectionalIterator<(i16, u32)>, |it4| (it4)
        .write(m.find(&4_i16)));
    let mut p: *mut u32 =
        (&mut (*Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()).1 as *mut u32);
    let mut x5: u32 = (*p);
    {
        let mut __tmp_24: i16;
        assert!(
            ((*{
                __tmp_24 = 4_i16;
                &raw mut (*m.subscript_move(&mut __tmp_24, || 0_u32))
            }) == (5_u32))
        )
    };
    assert!((((*Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()).1) == (5_u32)));
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    {
        let mut __tmp_25: i16;
        assert!(
            ((*{
                __tmp_25 = 4_i16;
                &raw mut (*m.subscript_move(&mut __tmp_25, || 0_u32))
            }) == (6_u32))
        )
    };
    assert!((((*Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()).1) == (6_u32)));
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(const_it4, BidirectionalIterator<(i16, u32)>, |const_it4| {
        let mut __tmp_26: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(
            (const_it4),
            ({
                (&raw mut __tmp_26).write(m.find(&4_i16));
                &mut __tmp_26
            })
            .bind_lvalue_const(),
        )
    });
    assert!(
        (((*Indirection::indirection((&mut const_it4).bind_lvalue_const()).as_ptr()).1) == (6_u32))
    );
    let r: *mut Map<i16, (i16, u32)> = &mut m;
    assert!((((*r).len()) == (4_usize)));
    assert!(NotEqualComparable::is_not_equal(
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.find(&4_i16))))
        .bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.end())))
        .bind_lvalue_const()
    ));
    {
        let mut __v: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        (&raw mut __v).write((*r).erase(&*(&mut it4).bind_parameter_object().as_ptr()));
    };
    assert!((((*r).len()) == (3_usize)));
    assert!(Cpp17EqualityComparable::is_equal(
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.find(&4_i16))))
        .bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.end())))
        .bind_lvalue_const()
    ));
    {
        let mut __tmp_31: i16;
        (*{
            __tmp_31 = 7_i16;
            &raw mut (*m.subscript_move(&mut __tmp_31, || 0_u32))
        }) = 7_u32
    };
    {
        let mut __tmp_32: i16;
        (*{
            __tmp_32 = 8_i16;
            &raw mut (*m.subscript_move(&mut __tmp_32, || 0_u32))
        }) = 8_u32
    };
    {
        let mut __tmp_33: i16;
        (*{
            __tmp_33 = 9_i16;
            &raw mut (*m.subscript_move(&mut __tmp_33, || 0_u32))
        }) = 9_u32
    };
    assert!((((*r).len()) == (6_usize)));
    assert!(((m.erase_key(&10_i16)) == (0_usize)));
    let mut key9: i32 = 9;
    assert!(((m.erase_key(&(key9 as i16))) == (1_usize)));
    assert!((((*r).len()) == (5_usize)));
    object!(cit, BidirectionalIterator<(i16, u32)>, |cit| {
        let mut __tmp_34: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(
            (cit),
            ({
                (&raw mut __tmp_34).write(m.find(&7_i16));
                &mut __tmp_34
            })
            .bind_lvalue_const(),
        )
    });
    object!(next, BidirectionalIterator<(i16, u32)>, |next| (next)
        .write(m.erase(&*(&mut cit).bind_parameter_object().as_ptr())));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut next).bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.find(&8_i16))))
        .bind_lvalue_const()
    ));
    {
        let mut __tmp_37: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
        match (({
            (&raw mut __tmp_37).write(m.erase(&*(&mut next).bind_parameter_object().as_ptr()));
            &mut __tmp_37
        } as *mut BidirectionalIterator<(i16, u32)>),)
        {
            (__tmp_36,) => &mut *MoveAssignable::move_assign(
                (&mut next).bind_lvalue().as_ptr(),
                (__tmp_36).bind_rvalue(),
            ),
        }
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut next).bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.end())))
        .bind_lvalue_const()
    ));
    assert!((((*r).len()) == (3_usize)));
    assert!(Cpp17EqualityComparable::is_equal(
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.find(&8_i16))))
        .bind_lvalue_const(),
        (temporary!(BidirectionalIterator<(i16, u32)>, |__this| (__this)
            .write(m.end())))
        .bind_lvalue_const()
    ));
    let mut other_map: Map<(i32, i64), ((i32, i64), f64)> = Map::new();
    assert!(((other_map.len()) == (0_usize)));
    let mut key0: (i32, i64) = (1, (1 as i64));
    let mut value: f64 = 2_f64;
    (*other_map.subscript(&key0, || 0_f64)) = value;
    value = (*other_map.subscript(&key0, || 0_f64));
    assert!(((other_map.len()) == (1_usize)));
    assert!(((*other_map.subscript(&key0, || 0_f64)) == (value)));
    assert!(((m.len()) == (3_usize)));
    let mut k: i32 = 0;
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (5_u32)));
    k.prefix_inc();
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    k.prefix_inc();
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    let mut m2: Map<i32, (i32, bool)> = Map::new();
    assert!(((m2.len()) == (0_usize)));
    object!(indexes, CxxVector<i32>, |indexes| {
        DefaultConstructible::default_constructor((indexes))
    });
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut { (i as i32) }).bind_rvalue(),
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
                    (&mut { (i as i32) }).bind_rvalue(),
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
                    (&mut { (i as i32) }).bind_rvalue(),
                );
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
    'loop_: for __begin1 in Iterator::new(
        {
            let mut __v: BidirectionalIterator<(i32, bool)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(m2.begin());
            __v
        },
        {
            let mut __v: BidirectionalIterator<(i32, bool)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(m2.end());
            __v
        },
    ) {
        let pair: *mut (i32, bool) =
            &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        assert!((((*pair).0) > (last)));
        assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
        last = (*pair).0;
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
    m3.emplace({
        let mut __v: (i32, i32) = ZeroInitialization::zero_init();
        match ((&mut { (4, 5) } as *mut (i32, i32)),) {
            (__tmp_44,) => {
                {
                    let (__return, (__arg0,)) =
                        (&raw mut (*(&raw mut __v)).0, (&raw mut (*__tmp_44).0,));
                    __return.write((*__arg0));
                };
                {
                    let (__return, (__arg0,)) =
                        (&raw mut (*(&raw mut __v)).1, (&raw mut (*__tmp_44).1,));
                    __return.write((*__arg0));
                };
            }
        };
        __v
    });
    assert!(((m3.len()) == (2_usize)));
    {
        let mut __tmp_45: i32;
        assert!(
            ((*{
                __tmp_45 = 1;
                &raw mut (*m3.subscript_move(&mut __tmp_45, || 0_i32))
            }) == (2))
        )
    };
    {
        let mut __tmp_46: i32;
        assert!(
            ((*{
                __tmp_46 = 4;
                &raw mut (*m3.subscript_move(&mut __tmp_46, || 0_i32))
            }) == (5))
        )
    };
    object!(hinted, BidirectionalIterator<(i32, i32)>, |hinted| {
        let mut __tmp_48: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
        let mut __tmp_47: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init();
        {
            let _ = ({
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_47),
                    ({
                        (&raw mut __tmp_48).write(m3.end());
                        &mut __tmp_48
                    })
                    .bind_lvalue_const(),
                );
                &mut __tmp_47
            })
            .bind_parameter_object();
            (hinted).write(m3.emplace((6, 7)).0)
        }
    });
    assert!((((*Indirection::indirection((&mut hinted).bind_lvalue_const()).as_ptr()).1) == (7)));
    let mut key1: i32 = 1;
    let mut tried: (BidirectionalIterator<(i32, i32)>, bool) = m3.try_emplace(key1, || 9);
    assert!(!(tried.1));
    assert!((((*Indirection::indirection((&mut tried.0).bind_lvalue_const()).as_ptr()).1) == (2)));
    let mut key8: i32 = 8;
    let mut tried_new: (BidirectionalIterator<(i32, i32)>, bool) = m3.try_emplace(key8, || 9);
    assert!(((tried_new.1) as bool));
    {
        let mut __tmp_49: i32;
        assert!(
            ((*{
                __tmp_49 = 8;
                &raw mut (*m3.subscript_move(&mut __tmp_49, || 0_i32))
            }) == (9))
        )
    };
    assert!(((m3.len()) == (4_usize)));
    let mut points: Map<i32, (i32, Point)> = Map::new();
    let mut point_new: (BidirectionalIterator<(i32, Point)>, bool) =
        points.try_emplace(key1, || {
            let mut __v: Point = ZeroInitialization::zero_init();
            Point::constructor_2(&raw mut __v, 3, 4);
            __v
        });
    assert!(((point_new.1) as bool));
    {
        let mut __tmp_50: i32;
        assert!(
            (({
                __tmp_50 = 1;
                (*points.subscript_move(&mut __tmp_50, || <Point>::default_constructed())).x
            }) == (3))
        )
    };
    {
        let mut __tmp_51: i32;
        assert!(
            (({
                __tmp_51 = 1;
                (*points.subscript_move(&mut __tmp_51, || <Point>::default_constructed())).y
            }) == (4))
        )
    };
    points.emplace((key8, {
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_2(&raw mut __v, 5, 6);
        __v
    }));
    {
        let mut __tmp_52: i32;
        assert!(
            (({
                __tmp_52 = 8;
                (*points.subscript_move(&mut __tmp_52, || <Point>::default_constructed())).x
            }) == (5))
        )
    };
    {
        let mut __tmp_53: i32;
        assert!(
            (({
                __tmp_53 = 8;
                (*points.subscript_move(&mut __tmp_53, || <Point>::default_constructed())).y
            }) == (6))
        )
    };
    assert!(((points.len()) == (2_usize)));
    object!(mi, BidirectionalIterator<(i32, i32)>, |mi| (mi)
        .write(m3.begin()));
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
    let value_0: *const u32 = &raw const (*m.get(&(k as i16)).expect("out of range!")).1;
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
        let mut __tmp_54: *mut i32;
        (*{
            __tmp_54 = (&mut pk2 as *mut i32);
            &raw mut (*ptr_counts.subscript_move(&mut __tmp_54, || 0_i32))
        }) += 1
    };
    {
        let mut __tmp_55: *mut i32;
        assert!(
            ((*{
                __tmp_55 = (&mut pk2 as *mut i32);
                &raw mut (*ptr_counts.subscript_move(&mut __tmp_55, || 0_i32))
            }) == (6))
        )
    };
    assert!(((pk1) == (0)) && ((pk2) == (0)));
    {
        let mut t: Map<i64, (i64, i32)> = Map::new();
        {
            let mut __tmp_56: i64;
            (*{
                __tmp_56 = 1_i64;
                &raw mut (*t.subscript_move(&mut __tmp_56, || 0_i32))
            }) = 5
        };
        {
            let mut __tmp_57: i64;
            (*{
                __tmp_57 = 2_i64;
                &raw mut (*t.subscript_move(&mut __tmp_57, || 0_i32))
            }) += 3
        };
        {
            let mut __tmp_58: i64;
            (*{
                __tmp_58 = 3_i64;
                &raw mut (*t.subscript_move(&mut __tmp_58, || 0_i32))
            })
            .postfix_inc()
        };
        let r: *mut i32 = {
            let mut __tmp_59: i64;
            &mut (*{
                __tmp_59 = 1_i64;
                &raw mut (*t.subscript_move(&mut __tmp_59, || 0_i32))
            })
        };
        (*r) = 6;
        let mut p: *mut i32 = {
            let mut __tmp_60: i64;
            (&mut (*{
                __tmp_60 = 2_i64;
                &raw mut (*t.subscript_move(&mut __tmp_60, || 0_i32))
            }) as *mut i32)
        };
        (*p) = 4;
        {
            let mut __tmp_61: i64;
            inc_2(
                &mut (*{
                    __tmp_61 = 3_i64;
                    &raw mut (*t.subscript_move(&mut __tmp_61, || 0_i32))
                }),
            )
        };
        {
            let mut __tmp_62: i64;
            let mut __tmp_63: i64;
            Swappable::swap(
                ({
                    __tmp_62 = 1_i64;
                    &mut (*t.subscript_move(&mut __tmp_62, || 0_i32))
                })
                .bind_lvalue(),
                ({
                    __tmp_63 = 2_i64;
                    &mut (*t.subscript_move(&mut __tmp_63, || 0_i32))
                })
                .bind_lvalue(),
            )
        };
        let mut x: i32 = {
            let mut __tmp_64: i64;
            let mut __tmp_65: i64;
            ((*{
                __tmp_64 = 1_i64;
                &raw mut (*t.subscript_move(&mut __tmp_64, || 0_i32))
            }) + (*{
                __tmp_65 = 2_i64;
                &raw mut (*t.subscript_move(&mut __tmp_65, || 0_i32))
            }))
        };
        assert!(
            ((((x) == (10))
                && ({
                    let mut __tmp_66: i64;
                    ((*{
                        __tmp_66 = 1_i64;
                        &raw mut (*t.subscript_move(&mut __tmp_66, || 0_i32))
                    }) == (4))
                }))
                && ({
                    let mut __tmp_67: i64;
                    ((*{
                        __tmp_67 = 2_i64;
                        &raw mut (*t.subscript_move(&mut __tmp_67, || 0_i32))
                    }) == (6))
                }))
                && ({
                    let mut __tmp_68: i64;
                    ((*{
                        __tmp_68 = 3_i64;
                        &raw mut (*t.subscript_move(&mut __tmp_68, || 0_i32))
                    }) == (2))
                })
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
