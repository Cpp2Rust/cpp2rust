extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub fn bar_1(x: LvalueRef<u32>) {
    let x = x.as_pointer();
    x.write((x.read()).wrapping_add(1_u32));
}
pub fn inc_2(x: LvalueRef<i32>) {
    let x = x.as_pointer();
    x.with_mut(|__v| __v.postfix_inc());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        { Point { x: 0, y: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let m: Value<Map<i16, (Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_1: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_1 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_0,) => ({ (*m.borrow_mut()).subscript_move((__tmp_0), || 0_u32) }),
        }
        .write(1_u32)
    };
    {
        temporary!(__tmp_3: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_3 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move((__tmp_2), || 0_u32) }),
        }
        .write(2_u32)
    };
    {
        temporary!(__tmp_5: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_5 = Rc::new(RefCell::new(2_i16))),) {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move((__tmp_4), || 0_u32) }),
        }
        .write(3_u32)
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_6,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_6), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_7,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_7), || 0_u32) })
            }
        }
        .read())
            == 2_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_8,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_8), || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    let mut x: i32 = 4;
    {
        temporary!(__tmp_10: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_10 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_9,) => ({ (*m.borrow_mut()).subscript_move((__tmp_9), || 0_u32) }),
        }
        .write((x as u32))
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_11,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_11), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_12,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_12), || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_13,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_13), || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    {
        temporary!(__tmp_15: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_0(
                (match (temporary!(__tmp_15 = Rc::new(RefCell::new(0_i16))),) {
                    (__tmp_14,) => ({ (*m.borrow_mut()).subscript_move((__tmp_14), || 0_u32) }),
                }
                .read()),
            )
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_16,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_16), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    {
        temporary!(__tmp_18: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            bar_1(LvalueRef::bind(
                match (temporary!(__tmp_18 = Rc::new(RefCell::new(2_i16))),) {
                    (__tmp_17,) => ({ (*m.borrow_mut()).subscript_move((__tmp_17), || 0_u32) }),
                },
            ))
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_19,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_19), || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    {
        temporary!(__tmp_21: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = (match (temporary!(__tmp_21 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_20,) => ({ (*m.borrow_mut()).subscript_move((__tmp_20), || 0_u32) }),
        }
        .read())
        .wrapping_add(
            (match (temporary!(__tmp_23 = Rc::new(RefCell::new(2_i16))),) {
                (__tmp_22,) => ({ (*m.borrow_mut()).subscript_move((__tmp_22), || 0_u32) }),
            }
            .read()),
        );
        match (temporary!(__tmp_25 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_24,) => ({ (*m.borrow_mut()).subscript_move((__tmp_24), || 0_u32) }),
        }
        .write(__rhs)
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_26,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_26), || 0_u32) })
            }
        }
        .read())
            == 5_u32)
    );
    object!(
        end,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |end| (end.clone())
            .write((m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()))
    );
    object!(
        it,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |it| {
            temporary!(__tmp_28: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_28 = Rc::new(RefCell::new(1_i16))),) {
                (__tmp_27,) => (it.clone()).write((m.as_pointer()).with(
                    |__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&((__tmp_27).clone())),
                )),
            }
        }
    );
    object!(
        const_it,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it| {
            temporary!(__tmp_29: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (const_it.clone()),
                ((temporary!(
                    __tmp_29,
                    match ((Rc::new(RefCell::new(10_i16))).as_pointer(),) {
                        (__tmp_30,) => {
                            (__tmp_29.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_30).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    let mut x1: u32 = if Cpp17EqualityComparable::is_equal(
        (it.as_pointer()).bind_lvalue_const(),
        (end.as_pointer()).bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*(*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .borrow())
    };
    assert!((x1 == 4_u32));
    let mut x2: u32 = if {
        temporary!(__tmp_31: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_31,
                Constructor::construct(
                    (__tmp_31.as_pointer()),
                    ((end.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(*Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .borrow())
    };
    assert!((x2 == 0_u32));
    let mut x3: u32 = if {
        temporary!(__tmp_32: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_32,
                (__tmp_32.as_pointer()).write(
                    (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .borrow())
    };
    assert!((x3 == 4_u32));
    let mut x4: u32 = if {
        temporary!(__tmp_34: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_33,
                Constructor::construct(
                    (__tmp_33.as_pointer()),
                    ((temporary!(
                        __tmp_34,
                        (__tmp_34.as_pointer()).write(
                            (m.as_pointer())
                                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(*Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .borrow())
    };
    assert!((x4 == 0_u32));
    {
        temporary!(__tmp_36: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_36 = Rc::new(RefCell::new(4_i16))),) {
            (__tmp_35,) => ({ (*m.borrow_mut()).subscript_move((__tmp_35), || 0_u32) }),
        }
        .write(5_u32)
    };
    object!(
        it4,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |it4| {
            temporary!(__tmp_38: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_38 = Rc::new(RefCell::new(4_i16))),) {
                (__tmp_37,) => (it4.clone()).write((m.as_pointer()).with(
                    |__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&((__tmp_37).clone())),
                )),
            }
        }
    );
    let mut p: Ptr<u32> = ((*Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .as_pointer());
    let mut x5: u32 = (p.read());
    assert!(
        ((match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
            (__tmp_39,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_39), || 0_u32) })
            }
        }
        .read())
            == 5_u32)
    );
    assert!(
        ({
            ((*(*Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .borrow())
                == 5_u32)
        })
    );
    assert!(((p.read()) == 5_u32));
    assert!((x5 == 5_u32));
    p.with_mut(|__v| {
        __v.prefix_inc();
    });
    assert!(
        ((match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
            (__tmp_40,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_40), || 0_u32) })
            }
        }
        .read())
            == 6_u32)
    );
    assert!(
        ({
            ((*(*Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .borrow())
                == 6_u32)
        })
    );
    assert!(((p.read()) == 6_u32));
    assert!((x5 == 5_u32));
    object!(
        const_it4,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it4| {
            temporary!(__tmp_41: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (const_it4.clone()),
                ((temporary!(
                    __tmp_41,
                    match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                        (__tmp_42,) => {
                            (__tmp_41.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_42).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    assert!(
        ({
            ((*(*(Indirection::indirection((const_it4.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .borrow())
                == 6_u32)
        })
    );
    let r: Ptr<Map<i16, (Value<i16>, Value<u32>)>> = m.as_pointer();
    assert!(({ ((*r.upgrade().deref()).len() == 4_usize) }));
    {
        temporary!(__tmp_43: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(
                    __tmp_43,
                    match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                        (__tmp_44,) => {
                            (__tmp_43.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_44).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_45,
                    (__tmp_45.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_46: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(
                (temporary!(
                    __tmp_46,
                    Constructor::construct(
                        (__tmp_46.as_pointer()),
                        ((it4.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_pointer()
                .with(|__it| Map::erase(((r).clone()), __it)),
            );
        }
    };
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    {
        temporary!(__tmp_47: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_47,
                    match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                        (__tmp_48,) => {
                            (__tmp_47.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_48).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_49,
                    (__tmp_49.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_51: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_51 = Rc::new(RefCell::new(7_i16))),) {
            (__tmp_50,) => ({ (*m.borrow_mut()).subscript_move((__tmp_50), || 0_u32) }),
        }
        .write(7_u32)
    };
    {
        temporary!(__tmp_53: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_53 = Rc::new(RefCell::new(8_i16))),) {
            (__tmp_52,) => ({ (*m.borrow_mut()).subscript_move((__tmp_52), || 0_u32) }),
        }
        .write(8_u32)
    };
    {
        temporary!(__tmp_55: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_55 = Rc::new(RefCell::new(9_i16))),) {
            (__tmp_54,) => ({ (*m.borrow_mut()).subscript_move((__tmp_54), || 0_u32) }),
        }
        .write(9_u32)
    };
    assert!(({ ((*r.upgrade().deref()).len() == 6_usize) }));
    assert!(
        (Map::erase_key(
            (m.as_pointer()),
            &((Rc::new(RefCell::new(10_i16))).as_pointer())
        ) == 0_usize)
    );
    let mut key9: i32 = 9;
    assert!(
        (Map::erase_key(
            (m.as_pointer()),
            &((Rc::new(RefCell::new((key9 as i16)))).as_pointer())
        ) == 1_usize)
    );
    assert!(({ ((*r.upgrade().deref()).len() == 5_usize) }));
    object!(
        cit,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |cit| {
            temporary!(__tmp_56: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (cit.clone()),
                ((temporary!(
                    __tmp_56,
                    match ((Rc::new(RefCell::new(7_i16))).as_pointer(),) {
                        (__tmp_57,) => {
                            (__tmp_56.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_57).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    object!(
        next,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |next| {
            temporary!(__tmp_58: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (next.clone()).write(
                (temporary!(
                    __tmp_58,
                    Constructor::construct(
                        (__tmp_58.as_pointer()),
                        ((cit.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_pointer()
                .with(|__it| Map::erase((m.as_pointer()), __it)),
            )
        }
    );
    {
        temporary!(__tmp_59: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_59,
                    match ((Rc::new(RefCell::new(8_i16))).as_pointer(),) {
                        (__tmp_60,) => {
                            (__tmp_59.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_60).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_62: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_61,
                (__tmp_61.as_pointer()).write(
                    (temporary!(
                        __tmp_62,
                        Constructor::construct(
                            (__tmp_62.as_pointer()),
                            ((next.as_pointer()).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object()
                    .as_pointer()
                    .with(|__it| Map::erase((m.as_pointer()), __it))
                )
            ))
            .bind_rvalue(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_63: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_63,
                    (__tmp_63.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    {
        temporary!(__tmp_64: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_64,
                    match ((Rc::new(RefCell::new(8_i16))).as_pointer(),) {
                        (__tmp_65,) => {
                            (__tmp_64.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_65).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_66,
                    (__tmp_66.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    let other_map: Value<
        Map<(Value<i32>, Value<i64>), (Value<(Value<i32>, Value<i64>)>, Value<f64>)>,
    > = Rc::new(RefCell::new(Map::new()));
    let _dtor_other_map = std::mem::DropGuard::new(other_map.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    assert!(({ ((*other_map.borrow()).len() == 0_usize) }));
    let key0: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((1 as i64))),
    )));
    let mut value: f64 = 2_f64;
    match (key0.as_pointer(),) {
        (__tmp_67,) => ({ (*other_map.borrow_mut()).subscript((__tmp_67), || 0_f64) }),
    }
    .write(value);
    value = (match (key0.as_pointer(),) {
        (__tmp_68,) => ({ (*other_map.borrow_mut()).subscript((__tmp_68), || 0_f64) }),
    }
    .read());
    assert!(({ ((*other_map.borrow()).len() == 1_usize) }));
    assert!(
        ((match (key0.as_pointer(),) {
            (__tmp_69,) => {
                ({ (*other_map.borrow_mut()).subscript((__tmp_69), || 0_f64) })
            }
        }
        .read())
            == value)
    );
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    let mut k: i32 = 0;
    assert!(
        (((*m.borrow())
            .get(&((Rc::new(RefCell::new((k as i16)))).as_pointer()))
            .expect("out of range!")
            .borrow()
            .1
            .as_pointer()
            .read())
            == 5_u32)
    );
    k.prefix_inc();
    assert!(
        (((*m.borrow())
            .get(&((Rc::new(RefCell::new((k as i16)))).as_pointer()))
            .expect("out of range!")
            .borrow()
            .1
            .as_pointer()
            .read())
            == 4_u32)
    );
    k.prefix_inc();
    assert!(
        (((*m.borrow())
            .get(&((Rc::new(RefCell::new((k as i16)))).as_pointer()))
            .expect("out of range!")
            .borrow()
            .1
            .as_pointer()
            .read())
            == 4_u32)
    );
    let m2: Value<Map<i32, (Value<i32>, Value<bool>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m2 = std::mem::DropGuard::new(m2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    assert!(({ ((*m2.borrow()).len() == 0_usize) }));
    object!(indexes, (CxxVector<i32>), |indexes| Constructor::construct(
        (indexes.clone()),
        ()
    ));
    {
        let mut i: u32 = 60_u32;
        'loop_: while (i > 30_u32) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (indexes.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new((i as i32)))).as_pointer()).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while (i > 60_u32) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (indexes.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new((i as i32)))).as_pointer()).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while (i > 0_u32) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (indexes.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new((i as i32)))).as_pointer()).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((indexes.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                match (CxxVector::element(
                    (indexes.as_pointer()).bind_lvalue(),
                    (i as usize),
                ),)
                {
                    (__tmp_70,) => ({ (*m2.borrow_mut()).subscript((__tmp_70), || false) }),
                }
                .write(((i).wrapping_rem(2_u32) != 0));
            }
            i.prefix_inc();
        }
    }
    assert!(
        ({ ((*m2.borrow()).len() == CxxVector::size((indexes.as_pointer()).bind_lvalue_const())) })
    );
    let mut last: i32 = -1_i32;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<bool>)>),
            |__begin1| (__begin1.clone()).write(
                (m2.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<bool>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<bool>)>),
            |__end1| (__end1.clone()).write(
                (m2.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<bool>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let pair: Ptr<(Value<i32>, Value<bool>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!(({ ({ (*(*pair.upgrade().deref()).0.borrow()) } > { last }) }));
            assert!(
                ({
                    ({ ((*(*pair.upgrade().deref()).1.borrow()) as i32) } == {
                        ((*(*pair.upgrade().deref()).0.borrow()) % 2)
                    })
                })
            );
            last = (*(*pair.upgrade().deref()).0.borrow());
        }
    }
    let m3: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m3 = std::mem::DropGuard::new(m3.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_71: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i32>),
                CxxAllocator<(Value<i32>, Value<i32>)>,
                OrphanRuleMarker,
                _,
            >((
                <RvalueRef<i32>>::bind(temporary!(__tmp_71 = Rc::new(RefCell::new(1)))),
                <RvalueRef<i32>>::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(2)))),
            ));
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer(),
                || __entry,
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(({ ((*(*inserted.borrow()).1.borrow()) as bool) }));
    assert!(
        ({
            ((*(*Indirection::indirection(
                ({ (*inserted.borrow()).0.as_pointer() }).bind_lvalue_const(),
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .borrow())
                == 2)
        })
    );
    let not_inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i32>),
                CxxAllocator<(Value<i32>, Value<i32>)>,
                OrphanRuleMarker,
                _,
            >((
                <RvalueRef<i32>>::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(1)))),
                <RvalueRef<i32>>::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(3)))),
            ));
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer(),
                || __entry,
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(({ !(*(*not_inserted.borrow()).1.borrow()) }));
    assert!(
        ({
            ((*(*Indirection::indirection(
                ({ (*not_inserted.borrow()).0.as_pointer() }).bind_lvalue_const(),
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .borrow())
                == 2)
        })
    );
    {
        temporary!(__tmp_75: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i32>),
                CxxAllocator<(Value<i32>, Value<i32>)>,
                OrphanRuleMarker,
                _,
            >((<RvalueRef<(Value<i32>, Value<i32>)>>::bind(temporary!(
                __tmp_75 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((4))),
                    Rc::new(RefCell::new((5)))
                )))
            )),));
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer(),
                || __entry,
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*m3.borrow()).len() == 2_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_76,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_76), || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(4))).as_pointer(),) {
            (__tmp_77,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_77), || 0_i32) })
            }
        }
        .read())
            == 5)
    );
    object!(
        hinted,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |hinted| {
            temporary!(__tmp_79: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_80: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_81: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let _ = (temporary!(
                    __tmp_78,
                    Constructor::construct(
                        (__tmp_78.as_pointer()),
                        ((temporary!(
                            __tmp_79,
                            (__tmp_79.as_pointer()).write(
                                (m3.as_pointer())
                                    .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                let __entry = map_emplace_constructed::<
                    (Value<i32>, Value<i32>),
                    CxxAllocator<(Value<i32>, Value<i32>)>,
                    OrphanRuleMarker,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_80 = Rc::new(RefCell::new(6)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(7)))),
                ));
                (hinted.clone()).write(
                    Map::emplace(
                        (m3.as_pointer()).bind_lvalue().as_pointer(),
                        &__entry.0.as_pointer(),
                        || __entry,
                    )
                    .0,
                )
            }
        }
    );
    assert!(
        ({
            ((*(*Indirection::indirection((hinted.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .borrow())
                == 7)
        })
    );
    let key1: Value<i32> = Rc::new(RefCell::new(1));
    let tried: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_82: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (<RvalueRef<i32>>::bind(temporary!(
                __tmp_82 = Rc::new(RefCell::new(9))
            )),);
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &(key1.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key1.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            i32,
                            CxxAllocator<(Value<i32>, Value<i32>)>,
                            OrphanRuleMarker,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(({ !(*(*tried.borrow()).1.borrow()) }));
    assert!(
        ({
            ((*(*Indirection::indirection(
                ({ (*tried.borrow()).0.as_pointer() }).bind_lvalue_const(),
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .borrow())
                == 2)
        })
    );
    let key8: Value<i32> = Rc::new(RefCell::new(8));
    let tried_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_83: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (<RvalueRef<i32>>::bind(temporary!(
                __tmp_83 = Rc::new(RefCell::new(9))
            )),);
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &(key8.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key8.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            i32,
                            CxxAllocator<(Value<i32>, Value<i32>)>,
                            OrphanRuleMarker,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(({ ((*(*tried_new.borrow()).1.borrow()) as bool) }));
    assert!(
        ((match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_84,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_84), || 0_i32) })
            }
        }
        .read())
            == 9)
    );
    assert!(({ ((*m3.borrow()).len() == 4_usize) }));
    let points: Value<Map<i32, (Value<i32>, Value<Point>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_points = std::mem::DropGuard::new(points.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let point_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_85: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <RvalueRef<i32>>::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(3)))),
                <RvalueRef<i32>>::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(4)))),
            );
            let (__it, __inserted) = Map::emplace(
                (points.as_pointer()).bind_lvalue().as_pointer(),
                &(key1.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key1.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Point,
                            CxxAllocator<(Value<i32>, Value<Point>)>,
                            OrphanRuleMarker,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(({ ((*(*point_new.borrow()).1.borrow()) as bool) }));
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_87,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_87), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 3)
    );
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_88,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_88), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 4)
    );
    {
        temporary!(__tmp_89: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<Point>),
                CxxAllocator<(Value<i32>, Value<Point>)>,
                OrphanRuleMarker,
                _,
            >((
                <LvalueRef<i32>>::bind(key8.as_pointer()),
                <RvalueRef<Point>>::bind(temporary!(
                    __tmp_89,
                    Point::constructor_2(__tmp_89.as_pointer(), 5, 6)
                )),
            ));
            let (__it, __inserted) = Map::emplace(
                (points.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer(),
                || __entry,
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        (match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_90,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_90), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 5)
    );
    assert!(
        (match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_91,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_91), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 6)
    );
    assert!(({ ((*points.borrow()).len() == 2_usize) }));
    object!(
        mi,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |mi| (mi.clone())
            .write((m3.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()))
    );
    let mr: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        PrefixIncrement::prefix_increment((mi.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        ({
            ({ (mr).clone() } == { (mi.as_pointer()) })
                && ((*(*Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .0
                .borrow())
                    == 4)
        })
    );
    let md: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        PrefixDecrement::prefix_decrement((mi.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        ({
            ({ (md).clone() } == { (mi.as_pointer()) })
                && ((*(*Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .0
                .borrow())
                    == 1)
        })
    );
    k = 0;
    let value_0: Ptr<u32> = (*m.borrow())
        .get(&((Rc::new(RefCell::new((k as i16)))).as_pointer()))
        .expect("out of range!")
        .borrow()
        .1
        .as_pointer();
    assert!(
        ({
            ((((((((*m.borrow()).len()).wrapping_add((x1 as usize)))
                .wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
            .wrapping_add((x4 as usize)))
            .wrapping_add((x5 as usize)))
            .wrapping_add(((value_0.read()) as usize))
                == 21_usize)
        })
    );
    let pk1: Value<i32> = Rc::new(RefCell::new(0));
    let pk2: Value<i32> = Rc::new(RefCell::new(0));
    let ptr_counts: Value<Map<Ptr<i32>, (Value<Ptr<i32>>, Value<i32>)>> =
        Rc::new(RefCell::new(Map::new()));
    let _dtor_ptr_counts = std::mem::DropGuard::new(ptr_counts.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let ptr_key: Value<Ptr<i32>> = Rc::new(RefCell::new((pk1.as_pointer())));
    ({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) }).write(1);
    (*ptr_key.borrow_mut()) = (pk2.as_pointer());
    ({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) }).write(2);
    {
        ({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) })
            .with_mut(|__v| *__v = *__v + 3)
    };
    assert!(({ ((*ptr_counts.borrow()).len() == 2_usize) }));
    assert!(
        ((({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) }).read())
            == 5)
    );
    (*ptr_key.borrow_mut()) = (pk1.as_pointer());
    assert!(
        ((({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) }).read())
            == 1)
    );
    {
        temporary!(__tmp_93: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (temporary!(
                __tmp_93 = Rc::new(RefCell::new((pk2.as_pointer())))
            ),)
            {
                (__tmp_92,) => {
                    ({ (*ptr_counts.borrow_mut()).subscript_move((__tmp_92), || 0_i32) })
                }
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    assert!(
        ((match ((Rc::new(RefCell::new((pk2.as_pointer())))).as_pointer(),) {
            (__tmp_94,) => {
                ({ (*ptr_counts.borrow_mut()).subscript_move((__tmp_94), || 0_i32) })
            }
        }
        .read())
            == 6)
    );
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        let t: Value<Map<i64, (Value<i64>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
        let _dtor_t = std::mem::DropGuard::new(t.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        {
            temporary!(__tmp_96: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_96 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_95,) => ({ (*t.borrow_mut()).subscript_move((__tmp_95), || 0_i32) }),
            }
            .write(5)
        };
        {
            temporary!(__tmp_98: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (temporary!(__tmp_98 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_97,) => ({ (*t.borrow_mut()).subscript_move((__tmp_97), || 0_i32) }),
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            temporary!(__tmp_100: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_100 = Rc::new(RefCell::new(3_i64))),) {
                (__tmp_99,) => ({ (*t.borrow_mut()).subscript_move((__tmp_99), || 0_i32) }),
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r: Ptr<i32> = {
            temporary!(__tmp_102: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_102 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_101,) => ({ (*t.borrow_mut()).subscript_move((__tmp_101), || 0_i32) }),
            }
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_104: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (match (temporary!(__tmp_104 = Rc::new(RefCell::new(2_i64))),) {
                (__tmp_103,) => ({ (*t.borrow_mut()).subscript_move((__tmp_103), || 0_i32) }),
            })
        };
        p.write(4);
        {
            temporary!(__tmp_106: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                inc_2(LvalueRef::bind(
                    match (temporary!(__tmp_106 = Rc::new(RefCell::new(3_i64))),) {
                        (__tmp_105,) => {
                            ({ (*t.borrow_mut()).subscript_move((__tmp_105), || 0_i32) })
                        }
                    },
                ))
            })
        };
        swap(
            (match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                (__tmp_107,) => ({ (*t.borrow_mut()).subscript_move((__tmp_107), || 0_i32) }),
            })
            .bind_lvalue(),
            (match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                (__tmp_108,) => ({ (*t.borrow_mut()).subscript_move((__tmp_108), || 0_i32) }),
            })
            .bind_lvalue(),
        );
        let mut x: i32 = {
            temporary!(__tmp_110: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_112: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ((match (temporary!(__tmp_110 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_109,) => ({ (*t.borrow_mut()).subscript_move((__tmp_109), || 0_i32) }),
            }
            .read())
                + (match (temporary!(__tmp_112 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_111,) => ({ (*t.borrow_mut()).subscript_move((__tmp_111), || 0_i32) }),
                }
                .read()))
        };
        assert!(
            ((((x == 10)
                && ((match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                    (__tmp_113,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_113), || 0_i32) })
                    }
                }
                .read())
                    == 4))
                && ((match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                    (__tmp_114,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_114), || 0_i32) })
                    }
                }
                .read())
                    == 6))
                && ((match ((Rc::new(RefCell::new(3_i64))).as_pointer(),) {
                    (__tmp_115,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_115), || 0_i32) })
                    }
                }
                .read())
                    == 2))
        );
    }
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i32>)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
        p: Ptr<(Value<i32>, Value<i32>)>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((cpp_move!(args_2)))),
                Rc::new(RefCell::new((cpp_move!(args_3)))),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i32>)>,
        (RvalueRef<(Value<i32>, Value<i32>)>,),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
        p: Ptr<(Value<i32>, Value<i32>)>,
        __args: (RvalueRef<(Value<i32>, Value<i32>)>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
            {
                <i32 as Constructor<_>>::construct(
                    (__p.clone()).with(|__p| __p.0.as_pointer()),
                    ((*args.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                );
                <i32 as Constructor<_>>::construct(
                    (__p.clone()).with(|__p| __p.1.as_pointer()),
                    ((*args.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                );
            };
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i32>)>,
        (RvalueRef<i32>,),
        OrphanRuleMarker,
    > for i32
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
        p: Ptr<i32>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write((args.read()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Point
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Point::constructor_2(__p.clone(), (args_2.read()), (args_3.read()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Point>)>,
        (LvalueRef<i32>, RvalueRef<Point>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<Point>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Point>)>>,
        p: Ptr<(Value<i32>, Value<Point>)>,
        __args: (LvalueRef<i32>, RvalueRef<Point>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Point>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((args_2.read()))),
                Rc::new(RefCell::new(({ (*args_3.upgrade().deref()) }))),
            ));
            __p
        });
    }
}
impl Constructor<()> for Point {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
