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
pub fn map_scalar_keys_3() {
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                ({ (*m.borrow_mut()).subscript((i), || 0_i32) }).write((i * i));
            }
            i.prefix_inc();
        }
    }
    let mut key: i32 = 3;
    {
        temporary!(__tmp_0: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((({ (*m.borrow_mut()).subscript((key), || 0_i32) }).read()) == 9)
                && ((({
                    (*m.borrow())
                        .get((key))
                        .expect("out of range!")
                        .borrow()
                        .1
                        .as_pointer()
                })
                .read())
                    == 9))
                && ((*(*Indirection::indirection(
                    (temporary!(
                        __tmp_0 = Rc::new(RefCell::new(Map::find((m.as_pointer()), (key))))
                    ))
                    .bind_lvalue_const()
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 9))
        )
    };
    assert!(
        ((Map::erase_key((m.as_pointer()), (key)) == 1_usize)
            && (Cpp17EqualityComparable::is_equal(
                ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (key))))).as_pointer())
                    .bind_lvalue_const(),
                ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer())
                    .bind_lvalue_const()
            )))
    );
    {
        let mut __tmp_1 = {
            (match ((Rc::new(RefCell::new(2))).as_pointer(),) {
                (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move((__tmp_2), || 0_i32) }),
            }
            .read())
        };
        ({ (*m.borrow_mut()).subscript((__tmp_1), || 0_i32) })
    }
    .write(77);
    ({ (*m.borrow_mut()).subscript((key), || 0_i32) }).with_mut(|__v| __v.postfix_inc());
    assert!(
        (((match ((Rc::new(RefCell::new(4))).as_pointer(),) {
            (__tmp_3,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_3), || 0_i32) })
            }
        }
        .read())
            == 77)
            && ((({
                (*m.borrow())
                    .get((3))
                    .expect("out of range!")
                    .borrow()
                    .1
                    .as_pointer()
            })
            .read())
                == 1))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let m: Value<Map<i16, (Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_5: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_5 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move((__tmp_4), || 0_u32) }),
        }
        .write(1_u32)
    };
    {
        temporary!(__tmp_7: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_7 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move((__tmp_6), || 0_u32) }),
        }
        .write(2_u32)
    };
    {
        temporary!(__tmp_9: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_9 = Rc::new(RefCell::new(2_i16))),) {
            (__tmp_8,) => ({ (*m.borrow_mut()).subscript_move((__tmp_8), || 0_u32) }),
        }
        .write(3_u32)
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_10,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_10), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_11,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_11), || 0_u32) })
            }
        }
        .read())
            == 2_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_12,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_12), || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    let mut x: i32 = 4;
    {
        temporary!(__tmp_14: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_14 = Rc::new(RefCell::new(1_i16))),) {
            (__tmp_13,) => ({ (*m.borrow_mut()).subscript_move((__tmp_13), || 0_u32) }),
        }
        .write((x as u32))
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_15,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_15), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1_i16))).as_pointer(),) {
            (__tmp_16,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_16), || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_17,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_17), || 0_u32) })
            }
        }
        .read())
            == 3_u32)
    );
    {
        temporary!(__tmp_19: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_0(
                (match (temporary!(__tmp_19 = Rc::new(RefCell::new(0_i16))),) {
                    (__tmp_18,) => ({ (*m.borrow_mut()).subscript_move((__tmp_18), || 0_u32) }),
                }
                .read()),
            )
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_20,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_20), || 0_u32) })
            }
        }
        .read())
            == 1_u32)
    );
    {
        temporary!(__tmp_22: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            bar_1(LvalueRef::bind(
                match (temporary!(__tmp_22 = Rc::new(RefCell::new(2_i16))),) {
                    (__tmp_21,) => ({ (*m.borrow_mut()).subscript_move((__tmp_21), || 0_u32) }),
                },
            ))
        })
    };
    assert!(
        ((match ((Rc::new(RefCell::new(2_i16))).as_pointer(),) {
            (__tmp_23,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_23), || 0_u32) })
            }
        }
        .read())
            == 4_u32)
    );
    {
        temporary!(__tmp_25: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = (match (temporary!(__tmp_25 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_24,) => ({ (*m.borrow_mut()).subscript_move((__tmp_24), || 0_u32) }),
        }
        .read())
        .wrapping_add(
            (match (temporary!(__tmp_27 = Rc::new(RefCell::new(2_i16))),) {
                (__tmp_26,) => ({ (*m.borrow_mut()).subscript_move((__tmp_26), || 0_u32) }),
            }
            .read()),
        );
        match (temporary!(__tmp_29 = Rc::new(RefCell::new(0_i16))),) {
            (__tmp_28,) => ({ (*m.borrow_mut()).subscript_move((__tmp_28), || 0_u32) }),
        }
        .write(__rhs)
    };
    assert!(
        ((match ((Rc::new(RefCell::new(0_i16))).as_pointer(),) {
            (__tmp_30,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_30), || 0_u32) })
            }
        }
        .read())
            == 5_u32)
    );
    let end: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
        Rc::new(RefCell::new(Map::end((m.as_pointer()))));
    let it: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
        Rc::new(RefCell::new(Map::find((m.as_pointer()), (1_i16))));
    object!(
        const_it,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it| Constructor::construct(
            (const_it.clone()),
            (
                ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (10_i16))))).as_pointer())
                    .bind_lvalue_const(),
            )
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
    let mut x3: u32 = if Cpp17EqualityComparable::is_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer()).bind_lvalue_const(),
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
    assert!((x3 == 4_u32));
    let mut x4: u32 = if {
        temporary!(__tmp_32: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_32,
                Constructor::construct(
                    (__tmp_32.as_pointer()),
                    (
                        ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer())
                            .bind_lvalue_const(),
                    )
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
        temporary!(__tmp_34: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_34 = Rc::new(RefCell::new(4_i16))),) {
            (__tmp_33,) => ({ (*m.borrow_mut()).subscript_move((__tmp_33), || 0_u32) }),
        }
        .write(5_u32)
    };
    let it4: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
        Rc::new(RefCell::new(Map::find((m.as_pointer()), (4_i16))));
    let mut p: Ptr<u32> = ((*Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .as_pointer());
    let mut x5: u32 = (p.read());
    assert!(
        ((match ((Rc::new(RefCell::new(4_i16))).as_pointer(),) {
            (__tmp_35,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_35), || 0_u32) })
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
            (__tmp_36,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_36), || 0_u32) })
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
        |const_it4| Constructor::construct(
            (const_it4.clone()),
            (
                ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (4_i16))))).as_pointer())
                    .bind_lvalue_const(),
            )
        )
    );
    assert!(
        ({
            ((*(*(Indirection::indirection((const_it4.as_pointer()).bind_lvalue_const()))
                .const_cast()
                .upgrade()
                .deref())
            .1
            .borrow())
                == 6_u32)
        })
    );
    let r: Ptr<Map<i16, (Value<i16>, Value<u32>)>> = m.as_pointer();
    assert!(({ ((*r.upgrade().deref()).len() == 4_usize) }));
    assert!(
        (NotEqualComparable::is_not_equal(
            ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (4_i16))))).as_pointer())
                .bind_lvalue_const(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer()).bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_37: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Map::erase(
            ((r).clone()),
            (temporary!(
                __tmp_37,
                Constructor::construct(
                    (__tmp_37.as_pointer()),
                    ((it4.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (4_i16))))).as_pointer())
                .bind_lvalue_const(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer()).bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_39: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_39 = Rc::new(RefCell::new(7_i16))),) {
            (__tmp_38,) => ({ (*m.borrow_mut()).subscript_move((__tmp_38), || 0_u32) }),
        }
        .write(7_u32)
    };
    {
        temporary!(__tmp_41: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_41 = Rc::new(RefCell::new(8_i16))),) {
            (__tmp_40,) => ({ (*m.borrow_mut()).subscript_move((__tmp_40), || 0_u32) }),
        }
        .write(8_u32)
    };
    {
        temporary!(__tmp_43: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_43 = Rc::new(RefCell::new(9_i16))),) {
            (__tmp_42,) => ({ (*m.borrow_mut()).subscript_move((__tmp_42), || 0_u32) }),
        }
        .write(9_u32)
    };
    assert!(({ ((*r.upgrade().deref()).len() == 6_usize) }));
    assert!((Map::erase_key((m.as_pointer()), (10_i16)) == 0_usize));
    let mut key9: i32 = 9;
    assert!((Map::erase_key((m.as_pointer()), (key9 as i16)) == 1_usize));
    assert!(({ ((*r.upgrade().deref()).len() == 5_usize) }));
    object!(
        cit,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |cit| Constructor::construct(
            (cit.clone()),
            (
                ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (7_i16))))).as_pointer())
                    .bind_lvalue_const(),
            )
        )
    );
    let next: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = {
        temporary!(__tmp_44: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Rc::new(RefCell::new(Map::erase(
            (m.as_pointer()),
            (temporary!(
                __tmp_44,
                Constructor::construct(
                    (__tmp_44.as_pointer()),
                    ((cit.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )))
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (next.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (8_i16))))).as_pointer())
                .bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_45: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(Map::erase(
                (m.as_pointer()),
                (temporary!(
                    __tmp_45,
                    Constructor::construct(
                        (__tmp_45.as_pointer()),
                        ((next.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ))))
            .as_pointer())
            .bind_rvalue(),
        )
        .as_pointer()
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (next.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (8_i16))))).as_pointer())
                .bind_lvalue_const(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer()).bind_lvalue_const()
        ))
    );
    let other_map: Value<
        Map<(Value<i32>, Value<i64>), (Value<(Value<i32>, Value<i64>)>, Value<f64>)>,
    > = Rc::new(RefCell::new(Map::new()));
    let _dtor_other_map = DestroyGuard::new(&other_map);
    assert!(({ ((*other_map.borrow()).len() == 0_usize) }));
    let key0: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((1 as i64))),
    )));
    let mut value: f64 = 2_f64;
    match (key0.as_pointer(),) {
        (__tmp_46,) => {
            ({ (*other_map.borrow_mut()).subscript((__tmp_46).bind_lvalue_const(), || 0_f64) })
        }
    }
    .write(value);
    value = (match (key0.as_pointer(),) {
        (__tmp_47,) => {
            ({ (*other_map.borrow_mut()).subscript((__tmp_47).bind_lvalue_const(), || 0_f64) })
        }
    }
    .read());
    assert!(({ ((*other_map.borrow()).len() == 1_usize) }));
    assert!(
        ((match (key0.as_pointer(),) {
            (__tmp_48,) => {
                ({ (*other_map.borrow_mut()).subscript((__tmp_48).bind_lvalue_const(), || 0_f64) })
            }
        }
        .read())
            == value)
    );
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    let mut k: i32 = 0;
    assert!(
        ((({
            (*m.borrow())
                .get((k as i16))
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
        })
        .read())
            == 5_u32)
    );
    k.prefix_inc();
    assert!(
        ((({
            (*m.borrow())
                .get((k as i16))
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
        })
        .read())
            == 4_u32)
    );
    k.prefix_inc();
    assert!(
        ((({
            (*m.borrow())
                .get((k as i16))
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
        })
        .read())
            == 4_u32)
    );
    let m2: Value<Map<i32, (Value<i32>, Value<bool>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m2 = DestroyGuard::new(&m2);
    assert!(({ ((*m2.borrow()).len() == 0_usize) }));
    object!(mut indexes, (CxxVector<i32>), |indexes| {
        CxxVector::construct((indexes), ())
    });
    {
        let mut i: u32 = 60_u32;
        'loop_: while (i > 30_u32) {
            'for_body: {
                CxxVector::push_back((&mut indexes), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while (i > 60_u32) {
            'for_body: {
                CxxVector::push_back((&mut indexes), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while (i > 0_u32) {
            'for_body: {
                CxxVector::push_back((&mut indexes), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (indexes).size()) {
            'for_body: {
                {
                    let mut __tmp_49 = { ((indexes).element((i as usize)).read()) };
                    ({ (*m2.borrow_mut()).subscript((__tmp_49), || false) })
                }
                .write(((i).wrapping_rem(2_u32) != 0));
            }
            i.prefix_inc();
        }
    }
    assert!(({ ((*m2.borrow()).len() == (indexes).size()) }));
    let mut last: i32 = -1_i32;
    {
        let __begin1: Value<BidirectionalIterator<(Value<i32>, Value<bool>)>> =
            Rc::new(RefCell::new(Map::begin((m2.as_pointer()))));
        let __end1: Value<BidirectionalIterator<(Value<i32>, Value<bool>)>> =
            Rc::new(RefCell::new(Map::end((m2.as_pointer()))));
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
    let _dtor_m3 = DestroyGuard::new(&m3);
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_50: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i32>),
                CxxAllocator<(Value<i32>, Value<i32>)>,
                _,
                _,
            >((
                <RvalueRef<i32>>::bind(temporary!(__tmp_50 = Rc::new(RefCell::new(1)))),
                <RvalueRef<i32>>::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(2)))),
            ));
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer().into(),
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
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i32>),
                CxxAllocator<(Value<i32>, Value<i32>)>,
                _,
                _,
            >((
                <RvalueRef<i32>>::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(1)))),
                <RvalueRef<i32>>::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(3)))),
            ));
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer().into(),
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
        temporary!(__tmp_54: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i32>),
                CxxAllocator<(Value<i32>, Value<i32>)>,
                _,
                _,
            >((<RvalueRef<(Value<i32>, Value<i32>)>>::bind(temporary!(
                __tmp_54 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((4))),
                    Rc::new(RefCell::new((5)))
                )))
            )),));
            let (__it, __inserted) = Map::emplace(
                (m3.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer().into(),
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
            (__tmp_55,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_55), || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(
        ((match ((Rc::new(RefCell::new(4))).as_pointer(),) {
            (__tmp_56,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_56), || 0_i32) })
            }
        }
        .read())
            == 5)
    );
    object!(
        hinted,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |hinted| {
            temporary!(__tmp_57: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_59: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let _ = (temporary!(
                    __tmp_57,
                    Constructor::construct(
                        (__tmp_57.as_pointer()),
                        (
                            ((Rc::new(RefCell::new(Map::end((m3.as_pointer()))))).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object();
                let __entry = map_emplace_constructed::<
                    (Value<i32>, Value<i32>),
                    CxxAllocator<(Value<i32>, Value<i32>)>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(6)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(7)))),
                ));
                (hinted.clone()).write(
                    Map::emplace(
                        (m3.as_pointer()).bind_lvalue().as_pointer(),
                        &__entry.0.as_pointer().into(),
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
    let mut key1: i32 = 1;
    let tried: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = 9;
        let (__it, __inserted) =
            Map::try_emplace((m3.as_pointer()).bind_lvalue().as_pointer(), (key1), || {
                map_emplace_constructed::<i32, CxxAllocator<(Value<i32>, Value<i32>)>, _, _>(__args)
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
        let __args = 9;
        let (__it, __inserted) = Map::try_emplace(
            (m3.as_pointer()).bind_lvalue().as_pointer(),
            ({ (*key8.borrow()) }),
            || map_emplace_constructed::<i32, CxxAllocator<(Value<i32>, Value<i32>)>, _, _>(__args),
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(({ ((*(*tried_new.borrow()).1.borrow()) as bool) }));
    assert!(
        ((match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_60,) => {
                ({ (*m3.borrow_mut()).subscript_move((__tmp_60), || 0_i32) })
            }
        }
        .read())
            == 9)
    );
    assert!(({ ((*m3.borrow()).len() == 4_usize) }));
    let points: Value<Map<i32, (Value<i32>, Value<Point>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_points = DestroyGuard::new(&points);
    let point_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Point::constructor_2(__v.as_pointer(), 3, 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        let (__it, __inserted) = Map::try_emplace(
            (points.as_pointer()).bind_lvalue().as_pointer(),
            (key1),
            || {
                map_emplace_constructed::<Point, CxxAllocator<(Value<i32>, Value<Point>)>, _, _>(
                    __args,
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(({ ((*(*point_new.borrow()).1.borrow()) as bool) }));
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_61,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_61), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 3)
    );
    assert!(
        (match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_62,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_62), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 4)
    );
    {
        temporary!(__tmp_63: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<Point>),
                CxxAllocator<(Value<i32>, Value<Point>)>,
                _,
                _,
            >((
                <LvalueRef<i32>>::bind(key8.as_pointer()),
                <RvalueRef<Point>>::bind(temporary!(
                    __tmp_63,
                    Point::constructor_2(__tmp_63.as_pointer(), 5, 6)
                )),
            ));
            let (__it, __inserted) = Map::emplace(
                (points.as_pointer()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer().into(),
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
            (__tmp_64,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_64), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.x)
            == 5)
    );
    assert!(
        (match ((Rc::new(RefCell::new(8))).as_pointer(),) {
            (__tmp_65,) => {
                ({
                    (*points.borrow_mut())
                        .subscript_move((__tmp_65), || <Point>::default_constructed())
                })
            }
        }
        .with(|__s| __s.y)
            == 6)
    );
    assert!(({ ((*points.borrow()).len() == 2_usize) }));
    let mi: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        Rc::new(RefCell::new(Map::begin((m3.as_pointer()))));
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
        (*m.borrow())
            .get((k as i16))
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
    let _dtor_ptr_counts = DestroyGuard::new(&ptr_counts);
    let mut ptr_key: Ptr<i32> = (pk1.as_pointer());
    ({ (*ptr_counts.borrow_mut()).subscript(((ptr_key).clone()), || 0_i32) }).write(1);
    ptr_key = (pk2.as_pointer());
    ({ (*ptr_counts.borrow_mut()).subscript(((ptr_key).clone()), || 0_i32) }).write(2);
    {
        ({ (*ptr_counts.borrow_mut()).subscript(((ptr_key).clone()), || 0_i32) })
            .with_mut(|__v| *__v = *__v + 3)
    };
    assert!(({ ((*ptr_counts.borrow()).len() == 2_usize) }));
    assert!(
        ((({ (*ptr_counts.borrow_mut()).subscript(((ptr_key).clone()), || 0_i32) }).read()) == 5)
    );
    ptr_key = (pk1.as_pointer());
    assert!(
        ((({ (*ptr_counts.borrow_mut()).subscript(((ptr_key).clone()), || 0_i32) }).read()) == 1)
    );
    {
        temporary!(__tmp_67: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (temporary!(
                __tmp_67 = Rc::new(RefCell::new((pk2.as_pointer())))
            ),)
            {
                (__tmp_66,) => {
                    ({ (*ptr_counts.borrow_mut()).subscript_move((__tmp_66), || 0_i32) })
                }
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    assert!(
        ((match ((Rc::new(RefCell::new((pk2.as_pointer())))).as_pointer(),) {
            (__tmp_68,) => {
                ({ (*ptr_counts.borrow_mut()).subscript_move((__tmp_68), || 0_i32) })
            }
        }
        .read())
            == 6)
    );
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        let t: Value<Map<i64, (Value<i64>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
        let _dtor_t = DestroyGuard::new(&t);
        {
            temporary!(__tmp_70: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_70 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_69,) => ({ (*t.borrow_mut()).subscript_move((__tmp_69), || 0_i32) }),
            }
            .write(5)
        };
        {
            temporary!(__tmp_72: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (temporary!(__tmp_72 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_71,) => ({ (*t.borrow_mut()).subscript_move((__tmp_71), || 0_i32) }),
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            temporary!(__tmp_74: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_74 = Rc::new(RefCell::new(3_i64))),) {
                (__tmp_73,) => ({ (*t.borrow_mut()).subscript_move((__tmp_73), || 0_i32) }),
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r: Ptr<i32> = {
            temporary!(__tmp_76: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_76 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_75,) => ({ (*t.borrow_mut()).subscript_move((__tmp_75), || 0_i32) }),
            }
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_78: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (match (temporary!(__tmp_78 = Rc::new(RefCell::new(2_i64))),) {
                (__tmp_77,) => ({ (*t.borrow_mut()).subscript_move((__tmp_77), || 0_i32) }),
            })
        };
        p.write(4);
        {
            temporary!(__tmp_80: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                inc_2(LvalueRef::bind(
                    match (temporary!(__tmp_80 = Rc::new(RefCell::new(3_i64))),) {
                        (__tmp_79,) => ({ (*t.borrow_mut()).subscript_move((__tmp_79), || 0_i32) }),
                    },
                ))
            })
        };
        swap(
            (match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                (__tmp_81,) => ({ (*t.borrow_mut()).subscript_move((__tmp_81), || 0_i32) }),
            })
            .bind_lvalue(),
            (match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                (__tmp_82,) => ({ (*t.borrow_mut()).subscript_move((__tmp_82), || 0_i32) }),
            })
            .bind_lvalue(),
        );
        let mut x: i32 = {
            temporary!(__tmp_84: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ((match (temporary!(__tmp_84 = Rc::new(RefCell::new(1_i64))),) {
                (__tmp_83,) => ({ (*t.borrow_mut()).subscript_move((__tmp_83), || 0_i32) }),
            }
            .read())
                + (match (temporary!(__tmp_86 = Rc::new(RefCell::new(2_i64))),) {
                    (__tmp_85,) => ({ (*t.borrow_mut()).subscript_move((__tmp_85), || 0_i32) }),
                }
                .read()))
        };
        assert!(
            ((((x == 10)
                && ((match ((Rc::new(RefCell::new(1_i64))).as_pointer(),) {
                    (__tmp_87,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_87), || 0_i32) })
                    }
                }
                .read())
                    == 4))
                && ((match ((Rc::new(RefCell::new(2_i64))).as_pointer(),) {
                    (__tmp_88,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_88), || 0_i32) })
                    }
                }
                .read())
                    == 6))
                && ((match ((Rc::new(RefCell::new(3_i64))).as_pointer(),) {
                    (__tmp_89,) => {
                        ({ (*t.borrow_mut()).subscript_move((__tmp_89), || 0_i32) })
                    }
                }
                .read())
                    == 2))
        );
    }
    ({ map_scalar_keys_3() });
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
                Rc::new(RefCell::new((args_2.read()))),
                Rc::new(RefCell::new((args_3.read()))),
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
            Constructor::construct((__p.clone()), (((args).clone()).bind_rvalue(),));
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
