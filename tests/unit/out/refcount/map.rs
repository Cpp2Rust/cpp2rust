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
pub fn bar_1(x: Ptr<u32>) {
    x.write((x.read()).wrapping_add(1_u32));
}
pub fn inc_2(x: Ptr<i32>) {
    {
        x.with_mut(|__v| TrivialPostfixIncrement::postfix_increment(__v))
    };
}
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
    let m: Value<Map<i16, (Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
        (__tmp_0,) => ({ (*m.borrow_mut()).subscript_move(__tmp_0, || 0_u32) }),
    }
    .write(1_u32);
    match (Rc::new(RefCell::new(1_i16)).as_pointer(),) {
        (__tmp_1,) => ({ (*m.borrow_mut()).subscript_move(__tmp_1, || 0_u32) }),
    }
    .write(2_u32);
    match (Rc::new(RefCell::new(2_i16)).as_pointer(),) {
        (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move(__tmp_2, || 0_u32) }),
    }
    .write(3_u32);
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
            (__tmp_3,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_3, || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match (Rc::new(RefCell::new(1_i16)).as_pointer(),) {
            (__tmp_4,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_4, || 0_u32) })
            }
        }
        .read())
            == 2_u32)
    );
    assert!(
        ((match (Rc::new(RefCell::new(2_i16)).as_pointer(),) {
            (__tmp_5,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_5, || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    let mut x: i32 = 4;
    match (Rc::new(RefCell::new(1_i16)).as_pointer(),) {
        (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move(__tmp_6, || 0_u32) }),
    }
    .write((x as u32));
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
            (__tmp_7,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_7, || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match (Rc::new(RefCell::new(1_i16)).as_pointer(),) {
            (__tmp_8,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_8, || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    assert!(
        ((match (Rc::new(RefCell::new(2_i16)).as_pointer(),) {
            (__tmp_9,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_9, || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    ({
        foo_0(
            (match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
                (__tmp_10,) => ({ (*m.borrow_mut()).subscript_move(__tmp_10, || 0_u32) }),
            }
            .read()),
        )
    });
    assert!(
        ((match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
            (__tmp_11,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_11, || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    ({
        bar_1(match (Rc::new(RefCell::new(2_i16)).as_pointer(),) {
            (__tmp_12,) => ({ (*m.borrow_mut()).subscript_move(__tmp_12, || 0_u32) }),
        })
    });
    assert!(
        ((match (Rc::new(RefCell::new(2_i16)).as_pointer(),) {
            (__tmp_13,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_13, || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    let __rhs = (match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
        (__tmp_14,) => ({ (*m.borrow_mut()).subscript_move(__tmp_14, || 0_u32) }),
    }
    .read())
    .wrapping_add(
        (match (Rc::new(RefCell::new(2_i16)).as_pointer(),) {
            (__tmp_15,) => ({ (*m.borrow_mut()).subscript_move(__tmp_15, || 0_u32) }),
        }
        .read()),
    );
    match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
        (__tmp_16,) => ({ (*m.borrow_mut()).subscript_move(__tmp_16, || 0_u32) }),
    }
    .write(__rhs);
    assert!(
        ((match (Rc::new(RefCell::new(0_i16)).as_pointer(),) {
            (__tmp_17,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_17, || 0_u32) })
            }
        }
        .read())
            == 5_u32)
    );
    let end: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
    ));
    let it: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(
        ({
            let __tmp_18: Value<i16> = Rc::new(RefCell::new(1_i16));
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&__tmp_18.as_pointer()))
        }),
    ));
    object!(
        const_it,
        BidirectionalIterator<(Value<i16>, Value<u32>)>,
        |const_it| CopyConstructible::copy_constructor(
            (const_it.clone()),
            (Rc::new(RefCell::new(
                ({
                    let __tmp_19: Value<i16> = Rc::new(RefCell::new(10_i16));
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                            __m.find(&__tmp_19.as_pointer())
                        })
                })
            ))
            .as_pointer())
            .bind_lvalue_const()
        )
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
        let __tmp_21: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            CopyConstructible::copy_constructor(
                (__tmp_21.as_pointer()),
                (end.as_pointer()).bind_lvalue_const(),
            );
            __tmp_21.as_pointer()
        },)
        {
            (__tmp_20,) => Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                ((__tmp_20).clone()).bind_lvalue_const(),
            ),
        }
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
    let mut x3: u32 = if match (Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
    ))
    .as_pointer(),)
    {
        (__tmp_22,) => Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((__tmp_22).clone()).bind_lvalue_const(),
        ),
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
        let __tmp_24: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            CopyConstructible::copy_constructor(
                (__tmp_24.as_pointer()),
                (Rc::new(RefCell::new(
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
                ))
                .as_pointer())
                .bind_lvalue_const(),
            );
            __tmp_24.as_pointer()
        },)
        {
            (__tmp_23,) => Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                ((__tmp_23).clone()).bind_lvalue_const(),
            ),
        }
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
    match (Rc::new(RefCell::new(4_i16)).as_pointer(),) {
        (__tmp_25,) => ({ (*m.borrow_mut()).subscript_move(__tmp_25, || 0_u32) }),
    }
    .write(5_u32);
    let it4: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(
        ({
            let __tmp_26: Value<i16> = Rc::new(RefCell::new(4_i16));
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&__tmp_26.as_pointer()))
        }),
    ));
    let mut p: Ptr<u32> = ((*Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .as_pointer());
    let mut x5: u32 = (p.read());
    assert!(
        ((match (Rc::new(RefCell::new(4_i16)).as_pointer(),) {
            (__tmp_27,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_27, || 0_u32) })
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
    {
        p.with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
    };
    assert!(
        ((match (Rc::new(RefCell::new(4_i16)).as_pointer(),) {
            (__tmp_28,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_28, || 0_u32) })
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
        BidirectionalIterator<(Value<i16>, Value<u32>)>,
        |const_it4| CopyConstructible::copy_constructor(
            (const_it4.clone()),
            (Rc::new(RefCell::new(
                ({
                    let __tmp_29: Value<i16> = Rc::new(RefCell::new(4_i16));
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                            __m.find(&__tmp_29.as_pointer())
                        })
                })
            ))
            .as_pointer())
            .bind_lvalue_const()
        )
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
    assert!(({ ((*r.upgrade().deref()).len() == 4_usize) }));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_31: Value<i16> = Rc::new(RefCell::new(4_i16));
                m.as_pointer()
                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                        __m.find(&__tmp_31.as_pointer())
                    })
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
        ))
        .as_pointer(),
    ) {
        (__tmp_30, __tmp_32) => {
            NotEqualComparable::is_not_equal(
                ((__tmp_30).clone()).bind_lvalue_const(),
                ((__tmp_32).clone()).bind_lvalue_const(),
            )
        }
    });
    Map::erase((r).clone(), &{
        let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        CopyConstructible::copy_constructor(
            (__v.as_pointer()),
            (it4.as_pointer()).bind_lvalue_const(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_34: Value<i16> = Rc::new(RefCell::new(4_i16));
                m.as_pointer()
                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                        __m.find(&__tmp_34.as_pointer())
                    })
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
        ))
        .as_pointer(),
    ) {
        (__tmp_33, __tmp_35) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_33).clone()).bind_lvalue_const(),
                ((__tmp_35).clone()).bind_lvalue_const(),
            )
        }
    });
    match (Rc::new(RefCell::new(7_i16)).as_pointer(),) {
        (__tmp_36,) => ({ (*m.borrow_mut()).subscript_move(__tmp_36, || 0_u32) }),
    }
    .write(7_u32);
    match (Rc::new(RefCell::new(8_i16)).as_pointer(),) {
        (__tmp_37,) => ({ (*m.borrow_mut()).subscript_move(__tmp_37, || 0_u32) }),
    }
    .write(8_u32);
    match (Rc::new(RefCell::new(9_i16)).as_pointer(),) {
        (__tmp_38,) => ({ (*m.borrow_mut()).subscript_move(__tmp_38, || 0_u32) }),
    }
    .write(9_u32);
    assert!(({ ((*r.upgrade().deref()).len() == 6_usize) }));
    assert!(
        (({
            let __tmp_39: Value<i16> = Rc::new(RefCell::new(10_i16));
            Map::erase_key(m.as_pointer(), &__tmp_39.as_pointer())
        }) == 0_usize)
    );
    let mut key9: i32 = 9;
    assert!(
        (({
            let __tmp_40: Value<i16> = Rc::new(RefCell::new((key9 as i16)));
            Map::erase_key(m.as_pointer(), &__tmp_40.as_pointer())
        }) == 1_usize)
    );
    assert!(({ ((*r.upgrade().deref()).len() == 5_usize) }));
    object!(
        cit,
        BidirectionalIterator<(Value<i16>, Value<u32>)>,
        |cit| CopyConstructible::copy_constructor(
            (cit.clone()),
            (Rc::new(RefCell::new(
                ({
                    let __tmp_41: Value<i16> = Rc::new(RefCell::new(7_i16));
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                            __m.find(&__tmp_41.as_pointer())
                        })
                })
            ))
            .as_pointer())
            .bind_lvalue_const()
        )
    );
    let next: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
        Rc::new(RefCell::new(Map::erase(m.as_pointer(), &{
            let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CopyConstructible::copy_constructor(
                (__v.as_pointer()),
                (cit.as_pointer()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })));
    assert!(match (Rc::new(RefCell::new(
        ({
            let __tmp_43: Value<i16> = Rc::new(RefCell::new(8_i16));
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&__tmp_43.as_pointer()))
        })
    ))
    .as_pointer(),)
    {
        (__tmp_42,) => {
            Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                ((__tmp_42).clone()).bind_lvalue_const(),
            )
        }
    });
    match (Rc::new(RefCell::new(Map::erase(m.as_pointer(), &{
        let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        CopyConstructible::copy_constructor(
            (__v.as_pointer()),
            (next.as_pointer()).bind_lvalue_const(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    })))
    .as_pointer(),)
    {
        (__tmp_44,) => MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue().as_pointer(),
            ((__tmp_44).clone()).bind_rvalue(),
        ),
    };
    assert!(match (Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
    ))
    .as_pointer(),)
    {
        (__tmp_45,) => {
            Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                ((__tmp_45).clone()).bind_lvalue_const(),
            )
        }
    });
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_47: Value<i16> = Rc::new(RefCell::new(8_i16));
                m.as_pointer()
                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                        __m.find(&__tmp_47.as_pointer())
                    })
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
        ))
        .as_pointer(),
    ) {
        (__tmp_46, __tmp_48) => {
            Cpp17EqualityComparable::is_equal(
                ((__tmp_46).clone()).bind_lvalue_const(),
                ((__tmp_48).clone()).bind_lvalue_const(),
            )
        }
    });
    let other_map: Value<
        Map<(Value<i32>, Value<i64>), (Value<(Value<i32>, Value<i64>)>, Value<f64>)>,
    > = Rc::new(RefCell::new(Map::new()));
    assert!(({ ((*other_map.borrow()).len() == 0_usize) }));
    let key0: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new((1 as i64))),
    )));
    let mut value: f64 = 2_f64;
    match (key0.as_pointer(),) {
        (__tmp_49,) => ({ (*other_map.borrow_mut()).subscript(__tmp_49, || 0_f64) }),
    }
    .write(value);
    value = (match (key0.as_pointer(),) {
        (__tmp_50,) => ({ (*other_map.borrow_mut()).subscript(__tmp_50, || 0_f64) }),
    }
    .read());
    assert!(({ ((*other_map.borrow()).len() == 1_usize) }));
    assert!(
        ((match (key0.as_pointer(),) {
            (__tmp_51,) => {
                ({ (*other_map.borrow_mut()).subscript(__tmp_51, || 0_f64) })
            }
        }
        .read())
            == value)
    );
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    let mut k: i32 = 0;
    assert!(
        ({
            let __tmp_52: Value<i16> = Rc::new(RefCell::new((k as i16)));
            ((*m.borrow())
                .get(&__tmp_52.as_pointer())
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
                .read())
        } == 5_u32)
    );
    TrivialPrefixIncrement::prefix_increment(&mut k);
    assert!(
        ({
            let __tmp_53: Value<i16> = Rc::new(RefCell::new((k as i16)));
            ((*m.borrow())
                .get(&__tmp_53.as_pointer())
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
                .read())
        } == 4_u32)
    );
    TrivialPrefixIncrement::prefix_increment(&mut k);
    assert!(
        ({
            let __tmp_54: Value<i16> = Rc::new(RefCell::new((k as i16)));
            ((*m.borrow())
                .get(&__tmp_54.as_pointer())
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
                .read())
        } == 4_u32)
    );
    let m2: Value<Map<i32, (Value<i32>, Value<bool>)>> = Rc::new(RefCell::new(Map::new()));
    assert!(({ ((*m2.borrow()).len() == 0_usize) }));
    object!(indexes, CxxVector<i32>, |indexes| {
        DefaultConstructible::default_constructor((indexes.clone()))
    });
    {
        let mut i: u32 = 60_u32;
        'loop_: while (i > 30_u32) {
            'for_body: {
                ({
                    let __tmp_55: Value<i32> = Rc::new(RefCell::new((i as i32)));
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        (__tmp_55.as_pointer()).bind_rvalue(),
                    )
                });
            }
            TrivialPrefixDecrement::prefix_decrement(&mut i);
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while (i > 60_u32) {
            'for_body: {
                ({
                    let __tmp_56: Value<i32> = Rc::new(RefCell::new((i as i32)));
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        (__tmp_56.as_pointer()).bind_rvalue(),
                    )
                });
            }
            TrivialPrefixDecrement::prefix_decrement(&mut i);
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while (i > 0_u32) {
            'for_body: {
                ({
                    let __tmp_57: Value<i32> = Rc::new(RefCell::new((i as i32)));
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        (__tmp_57.as_pointer()).bind_rvalue(),
                    )
                });
            }
            TrivialPrefixDecrement::prefix_decrement(&mut i);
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
                    (__tmp_58,) => ({ (*m2.borrow_mut()).subscript(__tmp_58, || false) }),
                }
                .write(((i).wrapping_rem(2_u32) != 0));
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    assert!(
        ({ ((*m2.borrow()).len() == CxxVector::size((indexes.as_pointer()).bind_lvalue_const())) })
    );
    let mut last: i32 = -1_i32;
    'loop_: for __begin1 in Iterator::new(
        m2.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<bool>)>| __m.begin()),
        m2.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<bool>)>| __m.end()),
    ) {
        let pair: Ptr<(Value<i32>, Value<bool>)> =
            Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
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
    let m3: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_59 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(2))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_59.0.as_pointer(), || __tmp_59);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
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
        let mut __tmp_60 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(3))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_60.0.as_pointer(), || __tmp_60);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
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
        let mut __tmp_62 = {
            {
                let __v: Value<(Value<i32>, Value<i32>)> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                match (Rc::new(RefCell::new((
                    Rc::new(RefCell::new(4)),
                    Rc::new(RefCell::new(5)),
                )))
                .as_pointer(),)
                {
                    (__tmp_61,) => {
                        {
                            let (__return, (__arg0,)) = (
                                (__v.as_pointer()).with(|__p| __p.0.as_pointer()),
                                ((*__tmp_61.upgrade().deref()).0.as_pointer(),),
                            );
                            __return.write((__arg0.read()));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                (__v.as_pointer()).with(|__p| __p.1.as_pointer()),
                                ((*__tmp_61.upgrade().deref()).1.as_pointer(),),
                            );
                            __return.write((__arg0.read()));
                        };
                    }
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_62.0.as_pointer(), || __tmp_62);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    assert!(({ ((*m3.borrow()).len() == 2_usize) }));
    assert!(
        ((match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_63,) => {
                ({ (*m3.borrow_mut()).subscript_move(__tmp_63, || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(
        ((match (Rc::new(RefCell::new(4)).as_pointer(),) {
            (__tmp_64,) => {
                ({ (*m3.borrow_mut()).subscript_move(__tmp_64, || 0_i32) })
            }
        }
        .read())
            == 5)
    );
    let hinted: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new({
        let mut __tmp_65 = {
            {
                let __v: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    (Rc::new(RefCell::new(
                        m3.as_pointer()
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
                    ))
                    .as_pointer())
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        let mut __tmp_66 = { (Rc::new(RefCell::new(6)), Rc::new(RefCell::new(7))) };
        let _ = (__tmp_65).clone();
        Map::emplace(m3.as_pointer(), &__tmp_66.0.as_pointer(), || __tmp_66).0
    }));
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
        let (__it, __inserted) = Map::emplace(m3.as_pointer(), &key1.as_pointer(), || {
            (
                Rc::new(RefCell::new(copy_constructed(key1.as_pointer().clone()))),
                Rc::new(RefCell::new(9)),
            )
        });
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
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
        let (__it, __inserted) = Map::emplace(m3.as_pointer(), &key8.as_pointer(), || {
            (
                Rc::new(RefCell::new(copy_constructed(key8.as_pointer().clone()))),
                Rc::new(RefCell::new(9)),
            )
        });
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(({ ((*(*tried_new.borrow()).1.borrow()) as bool) }));
    assert!(
        ((match (Rc::new(RefCell::new(8)).as_pointer(),) {
            (__tmp_67,) => {
                ({ (*m3.borrow_mut()).subscript_move(__tmp_67, || 0_i32) })
            }
        }
        .read())
            == 9)
    );
    assert!(({ ((*m3.borrow()).len() == 4_usize) }));
    let points: Value<Map<i32, (Value<i32>, Value<Point>)>> = Rc::new(RefCell::new(Map::new()));
    let point_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let (__it, __inserted) = Map::emplace(points.as_pointer(), &key1.as_pointer(), || {
            (
                Rc::new(RefCell::new(copy_constructed(key1.as_pointer().clone()))),
                Rc::new(RefCell::new({
                    let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Point::constructor_2(__v.as_pointer(), 3, 4);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })),
            )
        });
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(({ ((*(*point_new.borrow()).1.borrow()) as bool) }));
    assert!(
        (match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_68,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_68, || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 3)
    );
    assert!(
        (match (Rc::new(RefCell::new(1)).as_pointer(),) {
            (__tmp_69,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_69, || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 4)
    );
    {
        let mut __tmp_70 = {
            (
                Rc::new(RefCell::new(({ (*key8.borrow()) }))),
                Rc::new(RefCell::new({
                    let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Point::constructor_2(__v.as_pointer(), 5, 6);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })),
            )
        };
        let (__it, __inserted) =
            Map::emplace(points.as_pointer(), &__tmp_70.0.as_pointer(), || __tmp_70);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    assert!(
        (match (Rc::new(RefCell::new(8)).as_pointer(),) {
            (__tmp_71,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_71, || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 5)
    );
    assert!(
        (match (Rc::new(RefCell::new(8)).as_pointer(),) {
            (__tmp_72,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_72, || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 6)
    );
    assert!(({ ((*points.borrow()).len() == 2_usize) }));
    let mi: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
        m3.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
    ));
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
    let value_0: Ptr<u32> = ({
        let __tmp_73: Value<i16> = Rc::new(RefCell::new((k as i16)));
        (*m.borrow())
            .get(&__tmp_73.as_pointer())
            .expect("out of range!")
            .borrow()
            .1
            .as_pointer()
    });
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
    let ptr_key: Value<Ptr<i32>> = Rc::new(RefCell::new((pk1.as_pointer())));
    ({ (*ptr_counts.borrow_mut()).subscript(ptr_key.as_pointer(), || 0_i32) }).write(1);
    (*ptr_key.borrow_mut()) = (pk2.as_pointer());
    ({ (*ptr_counts.borrow_mut()).subscript(ptr_key.as_pointer(), || 0_i32) }).write(2);
    {
        ({ (*ptr_counts.borrow_mut()).subscript(ptr_key.as_pointer(), || 0_i32) })
            .with_mut(|__v| *__v = *__v + 3)
    };
    assert!(({ ((*ptr_counts.borrow()).len() == 2_usize) }));
    assert!(
        ((({ (*ptr_counts.borrow_mut()).subscript(ptr_key.as_pointer(), || 0_i32) }).read()) == 5)
    );
    (*ptr_key.borrow_mut()) = (pk1.as_pointer());
    assert!(
        ((({ (*ptr_counts.borrow_mut()).subscript(ptr_key.as_pointer(), || 0_i32) }).read()) == 1)
    );
    {
        match (Rc::new(RefCell::new((pk2.as_pointer()))).as_pointer(),) {
            (__tmp_74,) => ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_74, || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((match (Rc::new(RefCell::new((pk2.as_pointer()))).as_pointer(),) {
            (__tmp_75,) => {
                ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_75, || 0_i32) })
            }
        }
        .read())
            == 6)
    );
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        let t: Value<Map<i64, (Value<i64>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
        match (Rc::new(RefCell::new(1_i64)).as_pointer(),) {
            (__tmp_76,) => ({ (*t.borrow_mut()).subscript_move(__tmp_76, || 0_i32) }),
        }
        .write(5);
        {
            match (Rc::new(RefCell::new(2_i64)).as_pointer(),) {
                (__tmp_77,) => ({ (*t.borrow_mut()).subscript_move(__tmp_77, || 0_i32) }),
            }
            .with_mut(|__v| *__v = *__v + 3)
        };
        {
            match (Rc::new(RefCell::new(3_i64)).as_pointer(),) {
                (__tmp_78,) => ({ (*t.borrow_mut()).subscript_move(__tmp_78, || 0_i32) }),
            }
            .with_mut(|__v| TrivialPostfixIncrement::postfix_increment(__v))
        };
        let r: Ptr<i32> = match (Rc::new(RefCell::new(1_i64)).as_pointer(),) {
            (__tmp_79,) => ({ (*t.borrow_mut()).subscript_move(__tmp_79, || 0_i32) }),
        };
        r.write(6);
        let mut p: Ptr<i32> = (match (Rc::new(RefCell::new(2_i64)).as_pointer(),) {
            (__tmp_80,) => ({ (*t.borrow_mut()).subscript_move(__tmp_80, || 0_i32) }),
        });
        p.write(4);
        ({
            inc_2(match (Rc::new(RefCell::new(3_i64)).as_pointer(),) {
                (__tmp_81,) => ({ (*t.borrow_mut()).subscript_move(__tmp_81, || 0_i32) }),
            })
        });
        Swappable::swap(
            (match (Rc::new(RefCell::new(1_i64)).as_pointer(),) {
                (__tmp_82,) => ({ (*t.borrow_mut()).subscript_move(__tmp_82, || 0_i32) }),
            })
            .bind_lvalue(),
            (match (Rc::new(RefCell::new(2_i64)).as_pointer(),) {
                (__tmp_83,) => ({ (*t.borrow_mut()).subscript_move(__tmp_83, || 0_i32) }),
            })
            .bind_lvalue(),
        );
        let mut x: i32 = ((match (Rc::new(RefCell::new(1_i64)).as_pointer(),) {
            (__tmp_84,) => ({ (*t.borrow_mut()).subscript_move(__tmp_84, || 0_i32) }),
        }
        .read())
            + (match (Rc::new(RefCell::new(2_i64)).as_pointer(),) {
                (__tmp_85,) => ({ (*t.borrow_mut()).subscript_move(__tmp_85, || 0_i32) }),
            }
            .read()));
        assert!(
            (((x == 10)
                && ((match (Rc::new(RefCell::new(1_i64)).as_pointer(),) {
                    (__tmp_86,) => {
                        ({ (*t.borrow_mut()).subscript_move(__tmp_86, || 0_i32) })
                    }
                }
                .read())
                    == 4))
                && ((match (Rc::new(RefCell::new(2_i64)).as_pointer(),) {
                    (__tmp_87,) => {
                        ({ (*t.borrow_mut()).subscript_move(__tmp_87, || 0_i32) })
                    }
                }
                .read())
                    == 6))
                && ((match (Rc::new(RefCell::new(3_i64)).as_pointer(),) {
                    (__tmp_88,) => {
                        ({ (*t.borrow_mut()).subscript_move(__tmp_88, || 0_i32) })
                    }
                }
                .read())
                    == 2)
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
