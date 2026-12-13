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
    let m: Value<Map<i16, (Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_1: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_1 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_0,) => ({ (*m.borrow_mut()).subscript_move(__tmp_0, || 0_u32) }),
        }
        .write(1_u32)
    };
    {
        temporary!(__tmp_3: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_3 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move(__tmp_2, || 0_u32) }),
        }
        .write(2_u32)
    };
    {
        temporary!(__tmp_5: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_5 = Rc::new(RefCell::new(2_i16))),) {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move(__tmp_4, || 0_u32) }),
        }
        .write(3_u32)
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_6,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_6, || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_7,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_7, || 0_u32) })
            }
        }
        .read())
            == 2_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_8,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_8, || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    let mut x: i32 = 4;
    {
        temporary!(__tmp_10: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_10 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_9,) => ({ (*m.borrow_mut()).subscript_move(__tmp_9, || 0_u32) }),
        }
        .write((x as u32))
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_11,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_11, || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_12,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_12, || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_13,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_13, || 0_u32) })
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
                    (__tmp_14,) => ({ (*m.borrow_mut()).subscript_move(__tmp_14, || 0_u32) }),
                }
                .read()),
            )
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_16,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_16, || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    {
        temporary!(__tmp_18: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            bar_1(
                match (temporary!(__tmp_18 = Rc::new(RefCell::new(2_i16))),) {
                    (__tmp_17,) => ({ (*m.borrow_mut()).subscript_move(__tmp_17, || 0_u32) }),
                },
            )
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_19,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_19, || 0_u32) })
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
            (__tmp_20,) => ({ (*m.borrow_mut()).subscript_move(__tmp_20, || 0_u32) }),
        }
        .read())
        .wrapping_add(
            (match (temporary!(__tmp_23 = Rc::new(RefCell::new(2_i16))),) {
                (__tmp_22,) => ({ (*m.borrow_mut()).subscript_move(__tmp_22, || 0_u32) }),
            }
            .read()),
        );
        match (temporary!(__tmp_25 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_24,) => ({ (*m.borrow_mut()).subscript_move(__tmp_24, || 0_u32) }),
        }
        .write(__rhs)
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_26,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_26, || 0_u32) })
            }
        }
        .read())
            == 5_u32)
    );
    let end: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
    ));
    let it: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new({
        temporary!(__tmp_28: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_28 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_27,) => m
                .as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&(__tmp_27).clone())),
        }
    }));
    object!(
        const_it,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it| CopyConstructible::copy_constructor(
            (const_it.clone()),
            ((Rc::new(RefCell::new(
                match ((Rc::new(RefCell::new(10_i16))).as_pointer(),) {
                    (__tmp_29,) => {
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                __m.find(&(__tmp_29).clone())
                            })
                    }
                }
            )))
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
        (*(*{
            let __r: Value<
                <BidirectionalIterator<(Value<i16>, Value<u32>)> as Indirection>::IndirectionResult,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
        }
        .upgrade()
        .deref())
        .1
        .borrow())
    };
    assert!((x1 == 4_u32));
    let mut x2: u32 = if {
        temporary!(__tmp_30: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_30,
                CopyConstructible::copy_constructor(
                    (__tmp_30.as_pointer()),
                    (end.as_pointer()).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(*{
            let __r: Value<
                <BidirectionalIterator<(Value<i16>, Value<u32>)> as Indirection>::IndirectionResult,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(
                __r.as_pointer(),
                (const_it.as_pointer()).bind_lvalue_const(),
            );
            RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
        }
        .upgrade()
        .deref())
        .1
        .borrow())
    };
    assert!((x2 == 0_u32));
    let mut x3: u32 = if Cpp17EqualityComparable::is_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
        )))
        .as_pointer())
        .bind_lvalue_const(),
    ) {
        0_u32
    } else {
        (*(*{
            let __r: Value<
                <BidirectionalIterator<(Value<i16>, Value<u32>)> as Indirection>::IndirectionResult,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
        }
        .upgrade()
        .deref())
        .1
        .borrow())
    };
    assert!((x3 == 4_u32));
    let mut x4: u32 = if {
        temporary!(__tmp_31: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_31,
                CopyConstructible::copy_constructor(
                    (__tmp_31.as_pointer()),
                    ((Rc::new(RefCell::new(
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    )))
                    .as_pointer())
                    .bind_lvalue_const()
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        0_u32
    } else {
        (*(*{
            let __r: Value<
                <BidirectionalIterator<(Value<i16>, Value<u32>)> as Indirection>::IndirectionResult,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(
                __r.as_pointer(),
                (const_it.as_pointer()).bind_lvalue_const(),
            );
            RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
        }
        .upgrade()
        .deref())
        .1
        .borrow())
    };
    assert!((x4 == 0_u32));
    {
        temporary!(__tmp_33: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_33 = Rc::new(RefCell::new(4_i16))),) {
            (__tmp_32,) => ({ (*m.borrow_mut()).subscript_move(__tmp_32, || 0_u32) }),
        }
        .write(5_u32)
    };
    let it4: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new({
        temporary!(__tmp_35: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_35 = Rc::new(RefCell::new(4_i16))),) {
            (__tmp_34,) => m
                .as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&(__tmp_34).clone())),
        }
    }));
    let mut p: Ptr<u32> = ((*{
        let __r: Value<
            <BidirectionalIterator<(Value<i16>, Value<u32>)> as Indirection>::IndirectionResult,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Indirection::indirection(__r.as_pointer(), (it4.as_pointer()).bind_lvalue_const());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    }
    .upgrade()
    .deref())
    .1
    .as_pointer());
    let mut x5: u32 = (p.read());
    assert!(
        ((match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
            (__tmp_36,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_36, || 0_u32) })
            }
        }
        .read())
            == 5_u32)
    );
    assert!(
        ({
            ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i16>, Value<u32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (it4 .as_pointer() ).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .1.borrow()) == 5_u32 )
        })
    );
    assert!(((p.read()) == 5_u32));
    assert!((x5 == 5_u32));
    p.with_mut(|__v| {
        __v.prefix_inc();
    });
    assert!(
        ((match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
            (__tmp_37,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_37, || 0_u32) })
            }
        }
        .read())
            == 6_u32)
    );
    assert!(
        ({
            ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i16>, Value<u32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (it4 .as_pointer() ).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .1.borrow()) == 6_u32 )
        })
    );
    assert!(((p.read()) == 6_u32));
    assert!((x5 == 5_u32));
    object!(
        const_it4,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it4| CopyConstructible::copy_constructor(
            (const_it4.clone()),
            ((Rc::new(RefCell::new(
                match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                    (__tmp_38,) => {
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                __m.find(&(__tmp_38).clone())
                            })
                    }
                }
            )))
            .as_pointer())
            .bind_lvalue_const()
        )
    );
    assert!(
        ({
            ( (*( (*({let __r: Value<<BidirectionalIterator<(Value<i16>, Value<u32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (const_it4 .as_pointer() ).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init())}).as_pointer() .upgrade().deref()) ) .1.borrow()) == 6_u32 )
        })
    );
    let r: Ptr<Map<i16, (Value<i16>, Value<u32>)>> = m.as_pointer();
    assert!(({ ((*r.upgrade().deref()).len() == 4_usize) }));
    assert!(NotEqualComparable::is_not_equal(
        ((Rc::new(RefCell::new(
            match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                (__tmp_39,) => {
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                            __m.find(&(__tmp_39).clone())
                        })
                }
            }
        )))
        .as_pointer())
        .bind_lvalue_const(),
        ((Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
        )))
        .as_pointer())
        .bind_lvalue_const()
    ));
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
    assert!(Cpp17EqualityComparable::is_equal(
        ((Rc::new(RefCell::new(
            match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
                (__tmp_40,) => {
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                            __m.find(&(__tmp_40).clone())
                        })
                }
            }
        )))
        .as_pointer())
        .bind_lvalue_const(),
        ((Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
        )))
        .as_pointer())
        .bind_lvalue_const()
    ));
    {
        temporary!(__tmp_42: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_42 = Rc::new(RefCell::new(7_i16))),) {
            (__tmp_41,) => ({ (*m.borrow_mut()).subscript_move(__tmp_41, || 0_u32) }),
        }
        .write(7_u32)
    };
    {
        temporary!(__tmp_44: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_44 = Rc::new(RefCell::new(8_i16))),) {
            (__tmp_43,) => ({ (*m.borrow_mut()).subscript_move(__tmp_43, || 0_u32) }),
        }
        .write(8_u32)
    };
    {
        temporary!(__tmp_46: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_46 = Rc::new(RefCell::new(9_i16))),) {
            (__tmp_45,) => ({ (*m.borrow_mut()).subscript_move(__tmp_45, || 0_u32) }),
        }
        .write(9_u32)
    };
    assert!(({ ((*r.upgrade().deref()).len() == 6_usize) }));
    assert!(
        (Map::erase_key(
            m.as_pointer(),
            &(Rc::new(RefCell::new(10_i16))).as_pointer()
        ) == 0_usize)
    );
    let mut key9: i32 = 9;
    assert!(
        (Map::erase_key(
            m.as_pointer(),
            &(Rc::new(RefCell::new((key9 as i16)))).as_pointer()
        ) == 1_usize)
    );
    assert!(({ ((*r.upgrade().deref()).len() == 5_usize) }));
    object!(
        cit,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |cit| CopyConstructible::copy_constructor(
            (cit.clone()),
            ((Rc::new(RefCell::new(
                match ((Rc::new(RefCell::new(7_i16))).as_pointer(),) {
                    (__tmp_47,) => {
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                __m.find(&(__tmp_47).clone())
                            })
                    }
                }
            )))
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
    assert!(Cpp17EqualityComparable::is_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(
            match ((Rc::new(RefCell::new(8_i16))).as_pointer(),) {
                (__tmp_48,) => {
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                            __m.find(&(__tmp_48).clone())
                        })
                }
            }
        )))
        .as_pointer())
        .bind_lvalue_const()
    ));
    MoveAssignable::move_assign(
        (next.as_pointer()).bind_lvalue().as_pointer(),
        ((Rc::new(RefCell::new(Map::erase(m.as_pointer(), &{
            let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CopyConstructible::copy_constructor(
                (__v.as_pointer()),
                (next.as_pointer()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))))
        .as_pointer())
        .bind_rvalue(),
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
        )))
        .as_pointer())
        .bind_lvalue_const()
    ));
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    assert!(Cpp17EqualityComparable::is_equal(
        ((Rc::new(RefCell::new(
            match ((Rc::new(RefCell::new(8_i16))).as_pointer(),) {
                (__tmp_49,) => {
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                            __m.find(&(__tmp_49).clone())
                        })
                }
            }
        )))
        .as_pointer())
        .bind_lvalue_const(),
        ((Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
        )))
        .as_pointer())
        .bind_lvalue_const()
    ));
    let other_map: Value<
        Map<(Value<i32>, Value<i64>), (Value<(Value<i32>, Value<i64>)>, Value<f64>)>,
    > = Rc::new(RefCell::new(Map::new()));
    let _dtor_other_map = std::mem::DropGuard::new(other_map.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    assert!(({ ((*other_map.borrow()).len() == 0_usize) }));
    let key0: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new((1 as i64))),
    )));
    let mut value: f64 = 2_f64;
    match (key0.as_pointer(),) {
        (__tmp_50,) => ({ (*other_map.borrow_mut()).subscript(__tmp_50, || 0_f64) }),
    }
    .write(value);
    value = (match (key0.as_pointer(),) {
        (__tmp_51,) => ({ (*other_map.borrow_mut()).subscript(__tmp_51, || 0_f64) }),
    }
    .read());
    assert!(({ ((*other_map.borrow()).len() == 1_usize) }));
    assert!(
        ((match (key0.as_pointer(),) {
            (__tmp_52,) => {
                ({ (*other_map.borrow_mut()).subscript(__tmp_52, || 0_f64) })
            }
        }
        .read())
            == value)
    );
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    let mut k: i32 = 0;
    assert!(
        (((*m.borrow())
            .get(&(Rc::new(RefCell::new((k as i16)))).as_pointer())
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
            .get(&(Rc::new(RefCell::new((k as i16)))).as_pointer())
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
            .get(&(Rc::new(RefCell::new((k as i16)))).as_pointer())
            .expect("out of range!")
            .borrow()
            .1
            .as_pointer()
            .read())
            == 4_u32)
    );
    let m2: Value<Map<i32, (Value<i32>, Value<bool>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m2 =
        std::mem::DropGuard::new(m2.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ ((*m2.borrow()).len() == 0_usize) }));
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
                    (__tmp_53,) => ({ (*m2.borrow_mut()).subscript(__tmp_53, || false) }),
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
        'loop_: for __begin1 in Iterator::new(
            m2.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<bool>)>| __m.begin()),
            m2.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<bool>)>| __m.end()),
        ) {
            let pair : Ptr< (Value<i32>, Value<bool>) > = ({let __r: Value<<BidirectionalIterator<(Value<i32>, Value<bool>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), ((__begin1 ).clone()).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init())}).as_pointer() ;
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
    let _dtor_m3 =
        std::mem::DropGuard::new(m3.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_54 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(2))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_54.0.as_pointer(), || __tmp_54);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(({ ((*(*inserted.borrow()).1.borrow()) as bool) }));
    assert!(
        ({
            ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (({ (*inserted.borrow()) .0 .as_pointer()  })).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .1.borrow()) == 2 )
        })
    );
    let not_inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_55 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(3))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_55.0.as_pointer(), || __tmp_55);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(({ !(*(*not_inserted.borrow()).1.borrow()) }));
    assert!(
        ({
            ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (({ (*not_inserted.borrow()) .0 .as_pointer()  })).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .1.borrow()) == 2 )
        })
    );
    {
        temporary!(__tmp_57: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_58 = {
                {
                    let __v: Value<(Value<i32>, Value<i32>)> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    match (temporary!(
                        __tmp_57 = Rc::new(RefCell::new((
                            Rc::new(RefCell::new(4)),
                            Rc::new(RefCell::new(5))
                        )))
                    ),)
                    {
                        (__tmp_56,) => {
                            <i32 as ConstructibleFrom<_>>::construct(
                                (__v.as_pointer()).with(|__p| __p.0.as_pointer()),
                                ((*__tmp_56.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                            );
                            <i32 as ConstructibleFrom<_>>::construct(
                                (__v.as_pointer()).with(|__p| __p.1.as_pointer()),
                                ((*__tmp_56.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                            );
                        }
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let (__it, __inserted) =
                Map::emplace(m3.as_pointer(), &__tmp_58.0.as_pointer(), || __tmp_58);
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*m3.borrow()).len() == 2_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_59,) => {
                ({ (*m3.borrow_mut()).subscript_move(__tmp_59, || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(4))).as_pointer(),) {
            (__tmp_60,) => {
                ({ (*m3.borrow_mut()).subscript_move(__tmp_60, || 0_i32) })
            }
        }
        .read())
            == 5)
    );
    let hinted: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new({
        let mut __tmp_61 = {
            {
                let __v: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    ((Rc::new(RefCell::new(
                        m3.as_pointer()
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
                    )))
                    .as_pointer())
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        let mut __tmp_62 = { (Rc::new(RefCell::new(6)), Rc::new(RefCell::new(7))) };
        let _ = (__tmp_61).clone();
        Map::emplace(m3.as_pointer(), &__tmp_62.0.as_pointer(), || __tmp_62).0
    }));
    assert!(
        ({
            ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (hinted .as_pointer() ).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .1.borrow()) == 7 )
        })
    );
    let key1: Value<i32> = Rc::new(RefCell::new(1));
    let tried: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_64 = Rc::new(RefCell::new(9))),) {
            (__tmp_63,) => {
                let (__it, __inserted) = Map::emplace(m3.as_pointer(), &key1.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key1.as_pointer().clone()))),
                        Rc::new(RefCell::new((__tmp_63.read()))),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(({ !(*(*tried.borrow()).1.borrow()) }));
    assert!(
        ({
            ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (({ (*tried.borrow()) .0 .as_pointer()  })).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .1.borrow()) == 2 )
        })
    );
    let key8: Value<i32> = Rc::new(RefCell::new(8));
    let tried_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_66 = Rc::new(RefCell::new(9))),) {
            (__tmp_65,) => {
                let (__it, __inserted) = Map::emplace(m3.as_pointer(), &key8.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key8.as_pointer().clone()))),
                        Rc::new(RefCell::new((__tmp_65.read()))),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(({ ((*(*tried_new.borrow()).1.borrow()) as bool) }));
    assert!(
        ((match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_67,) => {
                ({ (*m3.borrow_mut()).subscript_move(__tmp_67, || 0_i32) })
            }
        }
        .read())
            == 9)
    );
    assert!(({ ((*m3.borrow()).len() == 4_usize) }));
    let points: Value<Map<i32, (Value<i32>, Value<Point>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_points = std::mem::DropGuard::new(points.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    let point_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_69 = Rc::new(RefCell::new(3))),
            temporary!(__tmp_71 = Rc::new(RefCell::new(4))),
        ) {
            (__tmp_68, __tmp_70) => {
                let (__it, __inserted) =
                    Map::emplace(points.as_pointer(), &key1.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key1.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Point> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Point::constructor_2(
                                    __v.as_pointer(),
                                    (__tmp_68.read()),
                                    (__tmp_70.read()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(({ ((*(*point_new.borrow()).1.borrow()) as bool) }));
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_72,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_72, || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 3)
    );
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_73,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_73, || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 4)
    );
    {
        let mut __tmp_74 = {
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
            Map::emplace(points.as_pointer(), &__tmp_74.0.as_pointer(), || __tmp_74);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    assert!(
        (match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_75,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_75, || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 5)
    );
    assert!(
        (match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_76,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move(__tmp_76, || <Point>::default_constructed())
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
    let mr: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> = {
        let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as PrefixIncrement>::PrefixIncrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), (mi.as_pointer()).bind_lvalue());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    };
    assert!(
        ({
            ( ({ (( mr ) ).clone() } == { ( mi .as_pointer() )  }) ) && ( ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (mi .as_pointer() ).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .0.borrow()) == 4 ) )
        })
    );
    let md: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> = {
        let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as PrefixDecrement>::PrefixDecrementResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixDecrement::prefix_decrement(__r.as_pointer(), (mi.as_pointer()).bind_lvalue());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    };
    assert!(
        ({
            ( ({ (( md ) ).clone() } == { ( mi .as_pointer() )  }) ) && ( ( (*( * {let __r: Value<<BidirectionalIterator<(Value<i32>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (mi .as_pointer() ).bind_lvalue_const()); RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()} .upgrade().deref() ) .0.borrow()) == 1 ) )
        })
    );
    k = 0;
    let value_0: Ptr<u32> = (*m.borrow())
        .get(&(Rc::new(RefCell::new((k as i16)))).as_pointer())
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
        Destructible::destroy(__p.as_pointer())
    });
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
        temporary!(__tmp_78: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (temporary!(
                __tmp_78 = Rc::new(RefCell::new((pk2.as_pointer())))
            ),)
            {
                (__tmp_77,) => ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_77, || 0_i32) }),
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    assert!(
        ((match ((Rc::new(RefCell::new((pk2.as_pointer())))).as_pointer(),) {
            (__tmp_79,) => {
                ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_79, || 0_i32) })
            }
        }
        .read())
            == 6)
    );
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        let t: Value<Map<i64, (Value<i64>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
        let _dtor_t =
            std::mem::DropGuard::new(t.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        {
            temporary!(__tmp_81: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_81 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_80,) => ({ (*t.borrow_mut()).subscript_move(__tmp_80, || 0_i32) }),
            }
            .write(5)
        };
        {
            temporary!(__tmp_83: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (temporary!(__tmp_83 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_82,) => ({ (*t.borrow_mut()).subscript_move(__tmp_82, || 0_i32) }),
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            temporary!(__tmp_85: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_85 = Rc::new(RefCell::new(3_i64))),) {
                (__tmp_84,) => ({ (*t.borrow_mut()).subscript_move(__tmp_84, || 0_i32) }),
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r: Ptr<i32> = {
            temporary!(__tmp_87: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_87 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_86,) => ({ (*t.borrow_mut()).subscript_move(__tmp_86, || 0_i32) }),
            }
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_89: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (match (temporary!(__tmp_89 = Rc::new(RefCell::new(2_i64))),) {
                (__tmp_88,) => ({ (*t.borrow_mut()).subscript_move(__tmp_88, || 0_i32) }),
            })
        };
        p.write(4);
        {
            temporary!(__tmp_91: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                inc_2(
                    match (temporary!(__tmp_91 = Rc::new(RefCell::new(3_i64))),) {
                        (__tmp_90,) => ({ (*t.borrow_mut()).subscript_move(__tmp_90, || 0_i32) }),
                    },
                )
            })
        };
        Swappable::swap(
            (match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                (__tmp_92,) => ({ (*t.borrow_mut()).subscript_move(__tmp_92, || 0_i32) }),
            })
            .bind_lvalue(),
            (match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                (__tmp_93,) => ({ (*t.borrow_mut()).subscript_move(__tmp_93, || 0_i32) }),
            })
            .bind_lvalue(),
        );
        let mut x: i32 = {
            temporary!(__tmp_95: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_97: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ((match (temporary!(__tmp_95 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_94,) => ({ (*t.borrow_mut()).subscript_move(__tmp_94, || 0_i32) }),
            }
            .read())
                + (match (temporary!(__tmp_97 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_96,) => ({ (*t.borrow_mut()).subscript_move(__tmp_96, || 0_i32) }),
                }
                .read()))
        };
        assert!(
            (((x == 10)
                && ((match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                    (__tmp_98,) => {
                        ({ (*t.borrow_mut()).subscript_move(__tmp_98, || 0_i32) })
                    }
                }
                .read())
                    == 4))
                && ((match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                    (__tmp_99,) => {
                        ({ (*t.borrow_mut()).subscript_move(__tmp_99, || 0_i32) })
                    }
                }
                .read())
                    == 6))
                && ((match ((Rc::new(RefCell::new(3_i64))).as_pointer(),) {
                    (__tmp_100,) => {
                        ({ (*t.borrow_mut()).subscript_move(__tmp_100, || 0_i32) })
                    }
                }
                .read())
                    == 2)
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
