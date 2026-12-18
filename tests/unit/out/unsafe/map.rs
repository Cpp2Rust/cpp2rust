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
    let mut m: Map<i16, (i16, u32)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) = 1_u32;
    (*(((m).subscript_move((&mut (1_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) = 2_u32;
    (*(((m).subscript_move((&mut (2_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) = 3_u32;
    assert!((((m).len()) == (3_usize)));
    assert!(
        ((*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (1_u32))
    );
    assert!(
        ((*(((m).subscript_move((&mut (1_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (2_u32))
    );
    assert!(
        ((*(((m).subscript_move((&mut (2_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (3_u32))
    );
    let mut x: i32 = 4;
    (*(((m).subscript_move((&mut (1_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) =
        (x as u32);
    assert!((((m).len()) == (3_usize)));
    assert!(
        ((*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (1_u32))
    );
    assert!(
        ((*(((m).subscript_move((&mut (1_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (4_u32))
    );
    assert!(
        ((*(((m).subscript_move((&mut (2_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (3_u32))
    );
    foo_0((*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)));
    assert!(
        ((*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (1_u32))
    );
    bar_1(LvalueRef::bind(
        &mut (*(((m).subscript_move((&mut (2_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)),
    ));
    assert!(
        ((*(((m).subscript_move((&mut (2_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (4_u32))
    );
    (*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) =
        (*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            .wrapping_add(
                (*(((m).subscript_move((&mut (2_i16)), || 0_u32).bind_lvalue()).as_ptr()
                    as *mut u32)),
            );
    assert!(
        ((*(((m).subscript_move((&mut (0_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (5_u32))
    );
    object!(end, (BidirectionalIterator<(i16, u32)>), |end| (end)
        .write((m).end()));
    object!(it, (BidirectionalIterator<(i16, u32)>), |it| (it)
        .write((m).find(&(1_i16))));
    object!(const_it, (BidirectionalIterator<(i16, u32)>), |const_it| {
        temporary!(__tmp_0: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Constructor::constructor(
            (const_it),
            (
                (temporary!(__tmp_0, (&raw mut __tmp_0).write((m).find(&(10_i16)))))
                    .bind_lvalue_const(),
            ),
        )
    });
    let mut x1: u32 = if Cpp17EqualityComparable::is_equal(
        (&mut it).bind_lvalue_const(),
        (&mut end).bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = if {
        temporary!(__tmp_1: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            (temporary!(
                __tmp_1,
                Constructor::constructor((&raw mut __tmp_1), ((&mut end).bind_lvalue_const(),))
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *const u32))
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = if {
        temporary!(__tmp_2: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (temporary!(__tmp_2, (&raw mut __tmp_2).write((m).end()))).bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = if {
        temporary!(__tmp_4: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (&mut const_it).bind_lvalue_const(),
            (temporary!(
                __tmp_3,
                Constructor::constructor(
                    (&raw mut __tmp_3),
                    ((temporary!(__tmp_4, (&raw mut __tmp_4).write((m).end())))
                        .bind_lvalue_const(),)
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(((&raw const (*(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *const u32))
    };
    assert!(((x4) == (0_u32)));
    (*(((m).subscript_move((&mut (4_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) = 5_u32;
    object!(it4, (BidirectionalIterator<(i16, u32)>), |it4| (it4)
        .write((m).find(&(4_i16))));
    let mut p: *mut u32 =
        (&mut (*(((&raw const (*(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32)) as *mut u32);
    let mut x5: u32 = (*p);
    assert!(
        ((*(((m).subscript_move((&mut (4_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (5_u32))
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
            == (5_u32))
    );
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    assert!(
        ((*(((m).subscript_move((&mut (4_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32))
            == (6_u32))
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr()
            as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut u32))
            == (6_u32))
    );
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(
        const_it4,
        (BidirectionalIterator<(i16, u32)>),
        |const_it4| {
            temporary!(__tmp_5: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
            Constructor::constructor(
                (const_it4),
                (
                    (temporary!(__tmp_5, (&raw mut __tmp_5).write((m).find(&(4_i16)))))
                        .bind_lvalue_const(),
                ),
            )
        }
    );
    assert!(
        ((*(((&raw const (*(((Indirection::indirection((&mut const_it4).bind_lvalue_const()))
            .as_ptr() as *const (i16, u32)) as *const (i16, u32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *const u32))
            == (6_u32))
    );
    let r: *mut Map<i16, (i16, u32)> = &mut m;
    assert!((((*r).len()) == (4_usize)));
    {
        temporary!(__tmp_6: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_6, (&raw mut __tmp_6).write((m).find(&(4_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_7, (&raw mut __tmp_7).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_8: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        {
            let mut __v: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                (*r).erase(
                    &*(temporary!(
                        __tmp_8,
                        CopyConstructible::copy_constructor(
                            (&raw mut __tmp_8),
                            (&mut it4).bind_lvalue_const()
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
        temporary!(__tmp_9: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_9, (&raw mut __tmp_9).write((m).find(&(4_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_10, (&raw mut __tmp_10).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    (*(((m).subscript_move((&mut (7_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) = 7_u32;
    (*(((m).subscript_move((&mut (8_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) = 8_u32;
    (*(((m).subscript_move((&mut (9_i16)), || 0_u32).bind_lvalue()).as_ptr() as *mut u32)) = 9_u32;
    assert!((((*r).len()) == (6_usize)));
    assert!((((m).erase_key(&(10_i16))) == (0_usize)));
    let mut key9: i32 = 9;
    assert!((((m).erase_key(&(key9 as i16))) == (1_usize)));
    assert!((((*r).len()) == (5_usize)));
    object!(cit, (BidirectionalIterator<(i16, u32)>), |cit| {
        temporary!(__tmp_11: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        Constructor::constructor(
            (cit),
            (
                (temporary!(__tmp_11, (&raw mut __tmp_11).write((m).find(&(7_i16)))))
                    .bind_lvalue_const(),
            ),
        )
    });
    object!(next, (BidirectionalIterator<(i16, u32)>), |next| {
        temporary!(__tmp_12: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        (next).write(
            (m).erase(
                &*(temporary!(
                    __tmp_12,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_12),
                        (&mut cit).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object()
                .as_ptr(),
            ),
        )
    });
    {
        temporary!(__tmp_13: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(__tmp_13, (&raw mut __tmp_13).write((m).find(&(8_i16)))))
                    .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_15: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut next).bind_lvalue(),
            (temporary!(
                __tmp_14,
                (&raw mut __tmp_14).write(
                    (m).erase(
                        &*(temporary!(
                            __tmp_15,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_15),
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
    };
    {
        temporary!(__tmp_16: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(__tmp_16, (&raw mut __tmp_16).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    assert!((((*r).len()) == (3_usize)));
    {
        temporary!(__tmp_17: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: BidirectionalIterator<(i16, u32)> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_17, (&raw mut __tmp_17).write((m).find(&(8_i16)))))
                    .bind_lvalue_const(),
                (temporary!(__tmp_18, (&raw mut __tmp_18).write((m).end()))).bind_lvalue_const()
            ))
        )
    };
    let mut other_map: Map<(i32, i64), ((i32, i64), f64)> = Map::new();
    let _dtor_other_map = std::mem::DropGuard::new(&raw mut other_map, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((other_map).len()) == (0_usize)));
    let mut key0: (i32, i64) = ((1), (1 as i64));
    let mut value: f64 = 2_f64;
    (*(((other_map).subscript(&(key0), || 0_f64).bind_lvalue()).as_ptr() as *mut f64)) = value;
    value = (*(((other_map).subscript(&(key0), || 0_f64).bind_lvalue()).as_ptr() as *mut f64));
    assert!((((other_map).len()) == (1_usize)));
    assert!(
        ((*(((other_map).subscript(&(key0), || 0_f64).bind_lvalue()).as_ptr() as *mut f64))
            == (value))
    );
    assert!((((m).len()) == (3_usize)));
    let mut k: i32 = 0;
    assert!(
        ((*(((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1).bind_lvalue()).as_ptr()
            as *mut u32))
            == (5_u32))
    );
    k.prefix_inc();
    assert!(
        ((*(((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1).bind_lvalue()).as_ptr()
            as *mut u32))
            == (4_u32))
    );
    k.prefix_inc();
    assert!(
        ((*(((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1).bind_lvalue()).as_ptr()
            as *mut u32))
            == (4_u32))
    );
    let mut m2: Map<i32, (i32, bool)> = Map::new();
    let _dtor_m2 = std::mem::DropGuard::new(&raw mut m2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((m2).len()) == (0_usize)));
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
                (*(((m2)
                    .subscript(
                        &(*((CxxVector::element((&mut indexes).bind_lvalue(), (i as usize))
                            .bind_lvalue())
                        .as_ptr() as *mut i32)),
                        || false,
                    )
                    .bind_lvalue())
                .as_ptr() as *mut bool)) = ((i).wrapping_rem(2_u32) != 0);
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
            assert!(
                ((*(((&raw const (*(pair as *const (i32, bool))).0).bind_lvalue_const()).as_ptr()
                    as *const i32))
                    > (last))
            );
            assert!(
                (((*(((&raw const (*(pair as *const (i32, bool))).1).bind_lvalue_const()).as_ptr()
                    as *mut bool)) as i32)
                    == ((*(((&raw const (*(pair as *const (i32, bool))).0).bind_lvalue_const())
                        .as_ptr() as *const i32))
                        % (2)))
            );
            last = (*(((&raw const (*(pair as *const (i32, bool))).0).bind_lvalue_const()).as_ptr()
                as *const i32));
        }
    }
    let mut m3: Map<i32, (i32, i32)> = Map::new();
    let _dtor_m3 = std::mem::DropGuard::new(&raw mut m3, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut inserted: (BidirectionalIterator<(i32, i32)>, bool) = (m3).emplace(((1), (2)));
    assert!(
        ((*(((&raw const (*(&mut inserted as *const (BidirectionalIterator<(i32, i32)>, bool))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)) as bool)
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut inserted
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (2))
    );
    let mut not_inserted: (BidirectionalIterator<(i32, i32)>, bool) = (m3).emplace(((1), (3)));
    assert!(
        (!(*(((&raw const (*(&mut not_inserted
            as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)))
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut not_inserted
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (2))
    );
    {
        temporary!(__tmp_20: (i32, i32) = ZeroInitialization::zero_init());
        (m3).emplace({
            let mut __v: (i32, i32) = ZeroInitialization::zero_init();
            match ((temporary!(__tmp_20 = ((4), (5))) as *mut (i32, i32)),) {
                (__tmp_19,) => {
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(&raw mut __v)).0,
                            ((&mut (*__tmp_19).0).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        __return.write((*__arg0));
                    };
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(&raw mut __v)).1,
                            ((&mut (*__tmp_19).1).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        __return.write((*__arg0));
                    };
                }
            };
            __v
        })
    };
    assert!((((m3).len()) == (2_usize)));
    assert!(
        ((*(((m3).subscript_move((&mut (1)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            == (2))
    );
    assert!(
        ((*(((m3).subscript_move((&mut (4)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            == (5))
    );
    object!(hinted, (BidirectionalIterator<(i32, i32)>), |hinted| {
        temporary!(__tmp_22: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            let _ = (temporary!(
                __tmp_21,
                Constructor::constructor(
                    (&raw mut __tmp_21),
                    (
                        (temporary!(__tmp_22, (&raw mut __tmp_22).write((m3).end())))
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object();
            (hinted).write((m3).emplace(((6), (7))).0)
        }
    });
    assert!(
        ((*(((&raw const (*(Indirection::indirection((&mut hinted).bind_lvalue_const()).as_ptr()
            as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (7))
    );
    let mut key1: i32 = 1;
    let mut tried: (BidirectionalIterator<(i32, i32)>, bool) = {
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_24 = 9) as *mut i32),) {
            (__tmp_23,) => (m3).try_emplace((key1), || (*__tmp_23)),
        }
    };
    assert!(
        (!(*(((&raw const (*(&mut tried as *const (BidirectionalIterator<(i32, i32)>, bool))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)))
    );
    assert!(
        ((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut tried
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (2))
    );
    let mut key8: i32 = 8;
    let mut tried_new: (BidirectionalIterator<(i32, i32)>, bool) = {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_26 = 9) as *mut i32),) {
            (__tmp_25,) => (m3).try_emplace((key8), || (*__tmp_25)),
        }
    };
    assert!(
        ((*(((&raw const (*(&mut tried_new as *const (BidirectionalIterator<(i32, i32)>, bool))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)) as bool)
    );
    assert!(
        ((*(((m3).subscript_move((&mut (8)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            == (9))
    );
    assert!((((m3).len()) == (4_usize)));
    let mut points: Map<i32, (i32, Point)> = Map::new();
    let _dtor_points = std::mem::DropGuard::new(&raw mut points, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut point_new: (BidirectionalIterator<(i32, Point)>, bool) = {
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        match (
            (temporary!(__tmp_28 = 3) as *mut i32),
            (temporary!(__tmp_30 = 4) as *mut i32),
        ) {
            (__tmp_27, __tmp_29) => (points).try_emplace((key1), || {
                let mut __v: Point = ZeroInitialization::zero_init();
                Point::constructor_2(&raw mut __v, (*__tmp_27), (*__tmp_29));
                __v
            }),
        }
    };
    assert!(
        ((*(((&raw const (*(&mut point_new as *const (BidirectionalIterator<(i32, Point)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)) as bool)
    );
    assert!(
        (((*(((points)
            .subscript_move((&mut (1)), || <Point>::default_constructed())
            .bind_lvalue())
        .as_ptr() as *mut Point))
            .x)
            == (3))
    );
    assert!(
        (((*(((points)
            .subscript_move((&mut (1)), || <Point>::default_constructed())
            .bind_lvalue())
        .as_ptr() as *mut Point))
            .y)
            == (4))
    );
    (points).emplace((
        (key8),
        ({
            let mut __v: Point = ZeroInitialization::zero_init();
            Point::constructor_2(&raw mut __v, 5, 6);
            __v
        }),
    ));
    assert!(
        (((*(((points)
            .subscript_move((&mut (8)), || <Point>::default_constructed())
            .bind_lvalue())
        .as_ptr() as *mut Point))
            .x)
            == (5))
    );
    assert!(
        (((*(((points)
            .subscript_move((&mut (8)), || <Point>::default_constructed())
            .bind_lvalue())
        .as_ptr() as *mut Point))
            .y)
            == (6))
    );
    assert!((((points).len()) == (2_usize)));
    object!(mi, (BidirectionalIterator<(i32, i32)>), |mi| (mi)
        .write((m3).begin()));
    let mr: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*((PrefixIncrement::prefix_increment((&mut mi).bind_lvalue())).as_ptr()
            as *mut BidirectionalIterator<(i32, i32)>));
    assert!((( ( ( ( mr ) ) == ( ( & mut mi as *mut BidirectionalIterator<(i32, i32)> ) ) ) ) && ( ( ( ( * (((&raw const (*((Indirection::indirection((& mut mi ).bind_lvalue_const()).as_ptr()  as *const (i32, i32)))).0).bind_lvalue_const()).as_ptr() as *const i32 ) ) ) == ( 4 ) ) ) ));
    let md: *mut BidirectionalIterator<(i32, i32)> =
        &mut (*((PrefixDecrement::prefix_decrement((&mut mi).bind_lvalue())).as_ptr()
            as *mut BidirectionalIterator<(i32, i32)>));
    assert!((( ( ( ( md ) ) == ( ( & mut mi as *mut BidirectionalIterator<(i32, i32)> ) ) ) ) && ( ( ( ( * (((&raw const (*((Indirection::indirection((& mut mi ).bind_lvalue_const()).as_ptr()  as *const (i32, i32)))).0).bind_lvalue_const()).as_ptr() as *const i32 ) ) ) == ( 1 ) ) ) ));
    k = 0;
    let value_0: *const u32 = (((&raw mut (*(m).get(&(k as i16)).expect("out of range!")).1)
        .bind_lvalue())
    .as_ptr() as *mut u32);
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
    let mut ptr_counts: Map<*mut i32, (*mut i32, i32)> = Map::new();
    let _dtor_ptr_counts = std::mem::DropGuard::new(&raw mut ptr_counts, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    (*(((ptr_counts).subscript(&(ptr_key), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 1;
    ptr_key = (&mut pk2 as *mut i32);
    (*(((ptr_counts).subscript(&(ptr_key), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 2;
    (*(((ptr_counts).subscript(&(ptr_key), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) += 3;
    assert!((((ptr_counts).len()) == (2_usize)));
    assert!(
        ((*(((ptr_counts).subscript(&(ptr_key), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            == (5))
    );
    ptr_key = (&mut pk1 as *mut i32);
    assert!(
        ((*(((ptr_counts).subscript(&(ptr_key), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            == (1))
    );
    (*(((ptr_counts)
        .subscript_move((&mut (&mut pk2 as *mut i32)), || 0_i32)
        .bind_lvalue())
    .as_ptr() as *mut i32)) += 1;
    assert!(
        ((*(((ptr_counts)
            .subscript_move((&mut (&mut pk2 as *mut i32)), || 0_i32)
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (6))
    );
    assert!((((pk1) == (0)) && ((pk2) == (0))));
    {
        let mut t: Map<i64, (i64, i32)> = Map::new();
        let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
        (*(((t).subscript_move((&mut (1_i64)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 5;
        (*(((t).subscript_move((&mut (2_i64)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) += 3;
        (*(((t).subscript_move((&mut (3_i64)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            .postfix_inc();
        let r: *mut i32 = &mut (*(((t).subscript_move((&mut (1_i64)), || 0_i32).bind_lvalue())
            .as_ptr() as *mut i32));
        (*r) = 6;
        let mut p: *mut i32 = (&mut (*(((t).subscript_move((&mut (2_i64)), || 0_i32).bind_lvalue())
            .as_ptr() as *mut i32)) as *mut i32);
        (*p) = 4;
        inc_2(LvalueRef::bind(
            &mut (*(((t).subscript_move((&mut (3_i64)), || 0_i32).bind_lvalue()).as_ptr()
                as *mut i32)),
        ));
        Swappable::swap(
            (((t).subscript_move((&mut (1_i64)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)
                .bind_lvalue(),
            (((t).subscript_move((&mut (2_i64)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)
                .bind_lvalue(),
        );
        let mut x: i32 = ((*(((t).subscript_move((&mut (1_i64)), || 0_i32).bind_lvalue()).as_ptr()
            as *mut i32))
            + (*(((t).subscript_move((&mut (2_i64)), || 0_i32).bind_lvalue()).as_ptr()
                as *mut i32)));
        assert!(
            (((((x) == (10))
                && ((*(((t).subscript_move((&mut (1_i64)), || 0_i32).bind_lvalue()).as_ptr()
                    as *mut i32))
                    == (4)))
                && ((*(((t).subscript_move((&mut (2_i64)), || 0_i32).bind_lvalue()).as_ptr()
                    as *mut i32))
                    == (6)))
                && ((*(((t).subscript_move((&mut (3_i64)), || 0_i32).bind_lvalue()).as_ptr()
                    as *mut i32))
                    == (2)))
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
