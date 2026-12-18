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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32, i32)]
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
    object!(m, (Map<i16, (Value<i16>, Value<u32>)>), |m| (m.clone())
        .write(Map::new()));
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
    {
        temporary!(__tmp_6: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(__tmp_6, (__tmp_6.as_pointer()).write((*m.borrow()).len())).read())
                == 3_usize)
        )
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_7,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_7), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_8,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_8), || 0_u32) })
            }
        }
        .read())
            == 2_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_9,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_9), || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    let mut x: i32 = 4;
    {
        temporary!(__tmp_11: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_11 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_10,) => ({ (*m.borrow_mut()).subscript_move((__tmp_10), || 0_u32) }),
        }
        .write((x as u32))
    };
    {
        temporary!(__tmp_12: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(__tmp_12, (__tmp_12.as_pointer()).write((*m.borrow()).len())).read())
                == 3_usize)
        )
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_13,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_13), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_14,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_14), || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_15,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_15), || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    {
        temporary!(__tmp_17: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_0(
                (match (temporary!(__tmp_17 = Rc::new(RefCell::new(0_i16))),) {
                    (__tmp_16,) => ({ (*m.borrow_mut()).subscript_move((__tmp_16), || 0_u32) }),
                }
                .read()),
            )
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_18,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_18), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    {
        temporary!(__tmp_20: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            bar_1(LvalueRef::bind(
                match (temporary!(__tmp_20 = Rc::new(RefCell::new(2_i16))),) {
                    (__tmp_19,) => ({ (*m.borrow_mut()).subscript_move((__tmp_19), || 0_u32) }),
                },
            ))
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_21,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_21), || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    {
        temporary!(__tmp_23: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = (match (temporary!(__tmp_23 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_22,) => ({ (*m.borrow_mut()).subscript_move((__tmp_22), || 0_u32) }),
        }
        .read())
        .wrapping_add(
            (match (temporary!(__tmp_25 = Rc::new(RefCell::new(2_i16))),) {
                (__tmp_24,) => ({ (*m.borrow_mut()).subscript_move((__tmp_24), || 0_u32) }),
            }
            .read()),
        );
        match (temporary!(__tmp_27 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_26,) => ({ (*m.borrow_mut()).subscript_move((__tmp_26), || 0_u32) }),
        }
        .write(__rhs)
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_28,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_28), || 0_u32) })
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
            temporary!(__tmp_30: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_30 = Rc::new(RefCell::new(1_i16))),) {
                (__tmp_29,) => (it.clone()).write((m.as_pointer()).with(
                    |__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&((__tmp_29).clone())),
                )),
            }
        }
    );
    object!(
        const_it,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it| {
            temporary!(__tmp_31: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CopyConstructible::copy_constructor(
                (const_it.clone()),
                (temporary!(
                    __tmp_31,
                    match ((Rc::new(RefCell::new(10_i16))).as_pointer(),) {
                        (__tmp_32,) => {
                            (__tmp_31.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_32).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
            )
        }
    );
    let mut x1: u32 = {
        temporary!(__tmp_33: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (end.as_pointer()).bind_lvalue_const(),
        ) {
            0_u32
        } else {
            (*(*(temporary!(
                __tmp_33,
                (__tmp_33.as_pointer()).write(
                    Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .upgrade()
            .deref())
            .1
            .borrow())
        }
    };
    assert!((x1 == 4_u32));
    let mut x2: u32 = {
        temporary!(__tmp_35: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_34: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_34,
                    CopyConstructible::copy_constructor(
                        (__tmp_34.as_pointer()),
                        (end.as_pointer()).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*(temporary!(
                __tmp_35,
                (__tmp_35.as_pointer()).write(
                    Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                )
            )
            .read())
            .upgrade()
            .deref())
            .1
            .borrow())
        }
    };
    assert!((x2 == 0_u32));
    let mut x3: u32 = {
        temporary!(__tmp_37: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_36: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_36,
                    (__tmp_36.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*(temporary!(
                __tmp_37,
                (__tmp_37.as_pointer()).write(
                    Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .upgrade()
            .deref())
            .1
            .borrow())
        }
    };
    assert!((x3 == 4_u32));
    let mut x4: u32 = {
        temporary!(__tmp_40: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_39: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_38,
                    CopyConstructible::copy_constructor(
                        (__tmp_38.as_pointer()),
                        (temporary!(
                            __tmp_39,
                            (__tmp_39.as_pointer()).write(
                                (m.as_pointer())
                                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                            )
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*(temporary!(
                __tmp_40,
                (__tmp_40.as_pointer()).write(
                    Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                )
            )
            .read())
            .upgrade()
            .deref())
            .1
            .borrow())
        }
    };
    assert!((x4 == 0_u32));
    {
        temporary!(__tmp_42: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_42 = Rc::new(RefCell::new(4_i16))),) {
            (__tmp_41,) => ({ (*m.borrow_mut()).subscript_move((__tmp_41), || 0_u32) }),
        }
        .write(5_u32)
    };
    object!(
        it4,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |it4| {
            temporary!(__tmp_44: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_44 = Rc::new(RefCell::new(4_i16))),) {
                (__tmp_43,) => (it4.clone()).write((m.as_pointer()).with(
                    |__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&((__tmp_43).clone())),
                )),
            }
        }
    );
    let mut p: Ptr<u32> = {
        temporary!(__tmp_45: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((*(temporary!(
            __tmp_45,
            (__tmp_45.as_pointer()).write(
                Indirection::indirection((it4.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .upgrade()
        .deref())
        .1
        .as_pointer())
    };
    let mut x5: u32 = (p.read());
    assert!(
        ((match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
            (__tmp_46,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_46), || 0_u32) })
            }
        }
        .read())
            == 5_u32)
    );
    {
        temporary!(__tmp_47: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_47,
                    (__tmp_47.as_pointer()).write(
                        Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 5_u32)
            })
        )
    };
    assert!(((p.read()) == 5_u32));
    assert!((x5 == 5_u32));
    p.with_mut(|__v| {
        __v.prefix_inc();
    });
    assert!(
        ((match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
            (__tmp_48,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_48), || 0_u32) })
            }
        }
        .read())
            == 6_u32)
    );
    {
        temporary!(__tmp_49: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_49,
                    (__tmp_49.as_pointer()).write(
                        Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 6_u32)
            })
        )
    };
    assert!(((p.read()) == 6_u32));
    assert!((x5 == 5_u32));
    object!(
        const_it4,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it4| {
            temporary!(__tmp_50: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CopyConstructible::copy_constructor(
                (const_it4.clone()),
                (temporary!(
                    __tmp_50,
                    match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                        (__tmp_51,) => {
                            (__tmp_50.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_51).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
            )
        }
    );
    assert!(
        ({
            ((*(*Indirection::indirection((const_it4.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .borrow())
                == 6_u32)
        })
    );
    let r: Ptr<Map<i16, (Value<i16>, Value<u32>)>> = m.as_pointer();
    {
        temporary!(__tmp_52: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_52,
                (__tmp_52.as_pointer()).write((*r.upgrade().deref()).len())
            )
            .read())
                == 4_usize)
        )
    };
    {
        temporary!(__tmp_53: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(
                    __tmp_53,
                    match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                        (__tmp_54,) => {
                            (__tmp_53.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_54).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_55,
                    (__tmp_55.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_56: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(
                (temporary!(
                    __tmp_56,
                    CopyConstructible::copy_constructor(
                        (__tmp_56.as_pointer()),
                        (it4.as_pointer()).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object()
                .as_pointer()
                .with(|__it| Map::erase(((r).clone()), __it)),
            );
        }
    };
    {
        temporary!(__tmp_57: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_57,
                (__tmp_57.as_pointer()).write((*r.upgrade().deref()).len())
            )
            .read())
                == 3_usize)
        )
    };
    {
        temporary!(__tmp_58: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_58,
                    match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                        (__tmp_59,) => {
                            (__tmp_58.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_59).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_60,
                    (__tmp_60.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_62: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_62 = Rc::new(RefCell::new(7_i16))),) {
            (__tmp_61,) => ({ (*m.borrow_mut()).subscript_move((__tmp_61), || 0_u32) }),
        }
        .write(7_u32)
    };
    {
        temporary!(__tmp_64: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_64 = Rc::new(RefCell::new(8_i16))),) {
            (__tmp_63,) => ({ (*m.borrow_mut()).subscript_move((__tmp_63), || 0_u32) }),
        }
        .write(8_u32)
    };
    {
        temporary!(__tmp_66: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_66 = Rc::new(RefCell::new(9_i16))),) {
            (__tmp_65,) => ({ (*m.borrow_mut()).subscript_move((__tmp_65), || 0_u32) }),
        }
        .write(9_u32)
    };
    {
        temporary!(__tmp_67: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_67,
                (__tmp_67.as_pointer()).write((*r.upgrade().deref()).len())
            )
            .read())
                == 6_usize)
        )
    };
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
    {
        temporary!(__tmp_68: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_68,
                (__tmp_68.as_pointer()).write((*r.upgrade().deref()).len())
            )
            .read())
                == 5_usize)
        )
    };
    object!(
        cit,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |cit| {
            temporary!(__tmp_69: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CopyConstructible::copy_constructor(
                (cit.clone()),
                (temporary!(
                    __tmp_69,
                    match ((Rc::new(RefCell::new(7_i16))).as_pointer(),) {
                        (__tmp_70,) => {
                            (__tmp_69.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_70).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
            )
        }
    );
    object!(
        next,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |next| {
            temporary!(__tmp_71: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (next.clone()).write(
                (temporary!(
                    __tmp_71,
                    CopyConstructible::copy_constructor(
                        (__tmp_71.as_pointer()),
                        (cit.as_pointer()).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object()
                .as_pointer()
                .with(|__it| Map::erase((m.as_pointer()), __it)),
            )
        }
    );
    {
        temporary!(__tmp_72: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_72,
                    match ((Rc::new(RefCell::new(8_i16))).as_pointer(),) {
                        (__tmp_73,) => {
                            (__tmp_72.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_73).clone()))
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
        temporary!(__tmp_75: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_74,
                (__tmp_74.as_pointer()).write(
                    (temporary!(
                        __tmp_75,
                        CopyConstructible::copy_constructor(
                            (__tmp_75.as_pointer()),
                            (next.as_pointer()).bind_lvalue_const()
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
        temporary!(__tmp_76: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_76,
                    (__tmp_76.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_77: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_77,
                (__tmp_77.as_pointer()).write((*r.upgrade().deref()).len())
            )
            .read())
                == 3_usize)
        )
    };
    {
        temporary!(__tmp_78: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_78,
                    match ((Rc::new(RefCell::new(8_i16))).as_pointer(),) {
                        (__tmp_79,) => {
                            (__tmp_78.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&((__tmp_79).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_80,
                    (__tmp_80.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        other_map,
        (Map<(Value<i32>, Value<i64>), (Value<(Value<i32>, Value<i64>)>, Value<f64>)>),
        |other_map| (other_map.clone()).write(Map::new())
    );
    {
        temporary!(__tmp_81: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_81,
                (__tmp_81.as_pointer()).write((*other_map.borrow()).len())
            )
            .read())
                == 0_usize)
        )
    };
    object!(key0, ((Value<i32>, Value<i64>)), |key0| (key0.clone())
        .write((
            Rc::new(RefCell::new((1))),
            Rc::new(RefCell::new((1 as i64)))
        )));
    let mut value: f64 = 2_f64;
    match (key0.as_pointer(),) {
        (__tmp_82,) => ({ (*other_map.borrow_mut()).subscript((__tmp_82), || 0_f64) }),
    }
    .write(value);
    value = (match (key0.as_pointer(),) {
        (__tmp_83,) => ({ (*other_map.borrow_mut()).subscript((__tmp_83), || 0_f64) }),
    }
    .read());
    {
        temporary!(__tmp_84: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_84,
                (__tmp_84.as_pointer()).write((*other_map.borrow()).len())
            )
            .read())
                == 1_usize)
        )
    };
    assert!(
        ((match (key0.as_pointer(),) {
            (__tmp_85,) => {
                ({ (*other_map.borrow_mut()).subscript((__tmp_85), || 0_f64) })
            }
        }
        .read())
            == value)
    );
    {
        temporary!(__tmp_86: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(__tmp_86, (__tmp_86.as_pointer()).write((*m.borrow()).len())).read())
                == 3_usize)
        )
    };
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
    object!(m2, (Map<i32, (Value<i32>, Value<bool>)>), |m2| (m2.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_87: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_87,
                (__tmp_87.as_pointer()).write((*m2.borrow()).len())
            )
            .read())
                == 0_usize)
        )
    };
    object!(indexes, (CxxVector<i32>), |indexes| {
        DefaultConstructible::default_constructor((indexes.clone()))
    });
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
                    (__tmp_88,) => ({ (*m2.borrow_mut()).subscript((__tmp_88), || false) }),
                }
                .write(((i).wrapping_rem(2_u32) != 0));
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_89: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_89,
                (__tmp_89.as_pointer()).write((*m2.borrow()).len())
            )
            .read())
                == CxxVector::size((indexes.as_pointer()).bind_lvalue_const()))
        )
    };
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
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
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
    object!(m3, (Map<i32, (Value<i32>, Value<i32>)>), |m3| (m3.clone())
        .write(Map::new()));
    object!(
        inserted,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |inserted| {
            let mut __tmp_90 = {
                {
                    let __v: Value<(Value<i32>, Value<i32>)> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer())
                        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((2)))));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__tmp_90.0.as_pointer(),
                || __tmp_90,
            );
            (inserted.clone()).write((
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            ))
        }
    );
    assert!(({ ((*(*inserted.borrow()).1.borrow()) as bool) }));
    {
        temporary!(__tmp_91: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_91,
                    (__tmp_91.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*inserted.borrow()).0.as_pointer() }).bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2)
            })
        )
    };
    object!(
        not_inserted,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |not_inserted| {
            let mut __tmp_92 = {
                {
                    let __v: Value<(Value<i32>, Value<i32>)> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer())
                        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((3)))));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__tmp_92.0.as_pointer(),
                || __tmp_92,
            );
            (not_inserted.clone()).write((
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            ))
        }
    );
    assert!(({ !(*(*not_inserted.borrow()).1.borrow()) }));
    {
        temporary!(__tmp_93: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_93,
                    (__tmp_93.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*not_inserted.borrow()).0.as_pointer() }).bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2)
            })
        )
    };
    {
        temporary!(__tmp_95: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let mut __tmp_96 = {
                    {
                        let __v: Value<(Value<i32>, Value<i32>)> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        match (temporary!(
                            __tmp_95,
                            (__tmp_95.as_pointer())
                                .write((Rc::new(RefCell::new((4))), Rc::new(RefCell::new((5)))))
                        ),)
                        {
                            (__tmp_94,) => {
                                {
                                    let (__return, (__arg0,)) = (
                                        (__v.as_pointer()).with(|__p| __p.0.as_pointer()),
                                        ((*__tmp_94.upgrade().deref())
                                            .0
                                            .as_pointer()
                                            .bind_rvalue(),),
                                    );
                                    let __arg0 = __arg0.as_pointer();
                                    __return.write((__arg0.read()));
                                };
                                {
                                    let (__return, (__arg0,)) = (
                                        (__v.as_pointer()).with(|__p| __p.1.as_pointer()),
                                        ((*__tmp_94.upgrade().deref())
                                            .1
                                            .as_pointer()
                                            .bind_rvalue(),),
                                    );
                                    let __arg0 = __arg0.as_pointer();
                                    __return.write((__arg0.read()));
                                };
                            }
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                let (__it, __inserted) = Map::emplace(
                    (m3.as_pointer()).bind_lvalue().as_pointer(),
                    &__tmp_96.0.as_pointer(),
                    || __tmp_96,
                );
                (__v.as_pointer()).write((
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                ))
            };
        }
    };
    {
        temporary!(__tmp_97: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_97,
                (__tmp_97.as_pointer()).write((*m3.borrow()).len())
            )
            .read())
                == 2_usize)
        )
    };
    assert!(
        ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_98,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_98), || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(4))).as_pointer(),) {
            (__tmp_99,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_99), || 0_i32) })
            }
        }
        .read())
            == 5)
    );
    object!(
        hinted,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |hinted| {
            temporary!(__tmp_102: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_101: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_101,
                    CopyConstructible::copy_constructor(
                        (__tmp_101.as_pointer()),
                        (temporary!(
                            __tmp_102,
                            (__tmp_102.as_pointer()).write(
                                (m3.as_pointer())
                                    .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
                            )
                        ))
                        .bind_lvalue_const()
                    )
                ),
                {
                    {
                        let __v: Value<(Value<i32>, Value<i32>)> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer())
                            .write((Rc::new(RefCell::new((6))), Rc::new(RefCell::new((7)))));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_100, mut __tmp_103) => {
                    let _ = ((__tmp_100).clone()).bind_parameter_object();
                    (hinted.clone()).write(
                        Map::emplace(
                            (m3.as_pointer()).bind_lvalue().as_pointer(),
                            &__tmp_103.0.as_pointer(),
                            || __tmp_103,
                        )
                        .0,
                    )
                }
            }
        }
    );
    {
        temporary!(__tmp_104: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_104,
                    (__tmp_104.as_pointer()).write(
                        Indirection::indirection((hinted.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 7)
            })
        )
    };
    let key1: Value<i32> = Rc::new(RefCell::new(1));
    object!(
        tried,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |tried| {
            temporary!(__tmp_106: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_106 = Rc::new(RefCell::new(9))),) {
                (__tmp_105,) => {
                    let (__it, __inserted) = Map::emplace(
                        (m3.as_pointer()).bind_lvalue().as_pointer(),
                        &(key1.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (key1.as_pointer()).clone(),
                                ))),
                                Rc::new(RefCell::new((__tmp_105.read()))),
                            )
                        },
                    );
                    (tried.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(({ !(*(*tried.borrow()).1.borrow()) }));
    {
        temporary!(__tmp_107: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*(*(temporary!(
                    __tmp_107,
                    (__tmp_107.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*tried.borrow()).0.as_pointer() }).bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2)
            })
        )
    };
    let key8: Value<i32> = Rc::new(RefCell::new(8));
    object!(
        tried_new,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |tried_new| {
            temporary!(__tmp_109: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_109 = Rc::new(RefCell::new(9))),) {
                (__tmp_108,) => {
                    let (__it, __inserted) = Map::emplace(
                        (m3.as_pointer()).bind_lvalue().as_pointer(),
                        &(key8.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (key8.as_pointer()).clone(),
                                ))),
                                Rc::new(RefCell::new((__tmp_108.read()))),
                            )
                        },
                    );
                    (tried_new.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(({ ((*(*tried_new.borrow()).1.borrow()) as bool) }));
    assert!(
        ((match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_110,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_110), || 0_i32) })
            }
        }
        .read())
            == 9)
    );
    {
        temporary!(__tmp_111: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_111,
                (__tmp_111.as_pointer()).write((*m3.borrow()).len())
            )
            .read())
                == 4_usize)
        )
    };
    object!(points, (Map<i32, (Value<i32>, Value<Point>)>), |points| {
        (points.clone()).write(Map::new())
    });
    object!(
        point_new,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
                Value<bool>
            )
        ),
        |point_new| {
            temporary!(__tmp_113: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_115: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(__tmp_113 = Rc::new(RefCell::new(3))),
                temporary!(__tmp_115 = Rc::new(RefCell::new(4))),
            ) {
                (__tmp_112, __tmp_114) => {
                    let (__it, __inserted) = Map::emplace(
                        (points.as_pointer()).bind_lvalue().as_pointer(),
                        &(key1.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (key1.as_pointer()).clone(),
                                ))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Point> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Point::constructor_2(
                                        __v.as_pointer(),
                                        (__tmp_112.read()),
                                        (__tmp_114.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (point_new.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(({ ((*(*point_new.borrow()).1.borrow()) as bool) }));
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_116,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_116), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 3)
    );
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_117,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_117), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 4)
    );
    {
        let __v: Value<(
            Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let mut __tmp_118 = {
                {
                    let __v: Value<(Value<i32>, Value<Point>)> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(({ (*key8.borrow()) }))),
                        Rc::new(RefCell::new(
                            ({
                                let __v: Value<Point> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Point::constructor_2(__v.as_pointer(), 5, 6);
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }),
                        )),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let (__it, __inserted) = Map::emplace(
                (points.as_pointer()).bind_lvalue().as_pointer(),
                &__tmp_118.0.as_pointer(),
                || __tmp_118,
            );
            (__v.as_pointer()).write((
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            ))
        };
    };
    assert!(
        (match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_119,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_119), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 5)
    );
    assert!(
        (match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_120,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_120), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 6)
    );
    {
        temporary!(__tmp_121: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_121,
                (__tmp_121.as_pointer()).write((*points.borrow()).len())
            )
            .read())
                == 2_usize)
        )
    };
    object!(
        mi,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |mi| (mi.clone())
            .write((m3.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()))
    );
    let mr: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        PrefixIncrement::prefix_increment((mi.as_pointer()).bind_lvalue()).as_pointer();
    {
        temporary!(__tmp_122: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ({ (mr).clone() } == { (mi.as_pointer()) })
                    && ((*(*(temporary!(
                        __tmp_122,
                        (__tmp_122.as_pointer()).write(
                            Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                                .as_pointer()
                        )
                    )
                    .read())
                    .upgrade()
                    .deref())
                    .0
                    .borrow())
                        == 4)
            })
        )
    };
    let md: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        PrefixDecrement::prefix_decrement((mi.as_pointer()).bind_lvalue()).as_pointer();
    {
        temporary!(__tmp_123: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ({ (md).clone() } == { (mi.as_pointer()) })
                    && ((*(*(temporary!(
                        __tmp_123,
                        (__tmp_123.as_pointer()).write(
                            Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                                .as_pointer()
                        )
                    )
                    .read())
                    .upgrade()
                    .deref())
                    .0
                    .borrow())
                        == 1)
            })
        )
    };
    k = 0;
    let value_0: Ptr<u32> = (*m.borrow())
        .get(&((Rc::new(RefCell::new((k as i16)))).as_pointer()))
        .expect("out of range!")
        .borrow()
        .1
        .as_pointer();
    {
        temporary!(__tmp_124: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((((((temporary!(
                __tmp_124,
                (__tmp_124.as_pointer()).write((*m.borrow()).len())
            )
            .read())
            .wrapping_add((x1 as usize)))
            .wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
            .wrapping_add((x4 as usize)))
            .wrapping_add((x5 as usize)))
            .wrapping_add(((value_0.read()) as usize))
                == 21_usize)
        )
    };
    let pk1: Value<i32> = Rc::new(RefCell::new(0));
    let pk2: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        ptr_counts,
        (Map<Ptr<i32>, (Value<Ptr<i32>>, Value<i32>)>),
        |ptr_counts| (ptr_counts.clone()).write(Map::new())
    );
    let ptr_key: Value<Ptr<i32>> = Rc::new(RefCell::new((pk1.as_pointer())));
    ({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) }).write(1);
    (*ptr_key.borrow_mut()) = (pk2.as_pointer());
    ({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) }).write(2);
    {
        ({ (*ptr_counts.borrow_mut()).subscript((ptr_key.as_pointer()), || 0_i32) })
            .with_mut(|__v| *__v = *__v + 3)
    };
    {
        temporary!(__tmp_125: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_125,
                (__tmp_125.as_pointer()).write((*ptr_counts.borrow()).len())
            )
            .read())
                == 2_usize)
        )
    };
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
        temporary!(__tmp_127: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (temporary!(
                __tmp_127 = Rc::new(RefCell::new((pk2.as_pointer())))
            ),)
            {
                (__tmp_126,) => {
                    ({ (*ptr_counts.borrow_mut()).subscript_move((__tmp_126), || 0_i32) })
                }
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    assert!(
        ((match ((Rc::new(RefCell::new((pk2.as_pointer())))).as_pointer(),) {
            (__tmp_128,) => {
                ({ (*ptr_counts.borrow_mut()).subscript_move((__tmp_128), || 0_i32) })
            }
        }
        .read())
            == 6)
    );
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        object!(t, (Map<i64, (Value<i64>, Value<i32>)>), |t| (t.clone())
            .write(Map::new()));
        {
            temporary!(__tmp_130: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_130 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_129,) => ({ (*t.borrow_mut()).subscript_move((__tmp_129), || 0_i32) }),
            }
            .write(5)
        };
        {
            temporary!(__tmp_132: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (temporary!(__tmp_132 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_131,) => ({ (*t.borrow_mut()).subscript_move((__tmp_131), || 0_i32) }),
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            temporary!(__tmp_134: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_134 = Rc::new(RefCell::new(3_i64))),) {
                (__tmp_133,) => ({ (*t.borrow_mut()).subscript_move((__tmp_133), || 0_i32) }),
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r: Ptr<i32> = {
            temporary!(__tmp_136: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_136 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_135,) => ({ (*t.borrow_mut()).subscript_move((__tmp_135), || 0_i32) }),
            }
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_138: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (match (temporary!(__tmp_138 = Rc::new(RefCell::new(2_i64))),) {
                (__tmp_137,) => ({ (*t.borrow_mut()).subscript_move((__tmp_137), || 0_i32) }),
            })
        };
        p.write(4);
        {
            temporary!(__tmp_140: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                inc_2(LvalueRef::bind(
                    match (temporary!(__tmp_140 = Rc::new(RefCell::new(3_i64))),) {
                        (__tmp_139,) => {
                            ({ (*t.borrow_mut()).subscript_move((__tmp_139), || 0_i32) })
                        }
                    },
                ))
            })
        };
        Swappable::swap(
            (match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                (__tmp_141,) => ({ (*t.borrow_mut()).subscript_move((__tmp_141), || 0_i32) }),
            })
            .bind_lvalue(),
            (match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                (__tmp_142,) => ({ (*t.borrow_mut()).subscript_move((__tmp_142), || 0_i32) }),
            })
            .bind_lvalue(),
        );
        let mut x: i32 = {
            temporary!(__tmp_144: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_146: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ((match (temporary!(__tmp_144 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_143,) => ({ (*t.borrow_mut()).subscript_move((__tmp_143), || 0_i32) }),
            }
            .read())
                + (match (temporary!(__tmp_146 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_145,) => ({ (*t.borrow_mut()).subscript_move((__tmp_145), || 0_i32) }),
                }
                .read()))
        };
        assert!(
            ((((x == 10)
                && ((match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                    (__tmp_147,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_147), || 0_i32) })
                    }
                }
                .read())
                    == 4))
                && ((match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                    (__tmp_148,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_148), || 0_i32) })
                    }
                }
                .read())
                    == 6))
                && ((match ((Rc::new(RefCell::new(3_i64))).as_pointer(),) {
                    (__tmp_149,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_149), || 0_i32) })
                    }
                }
                .read())
                    == 2))
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
