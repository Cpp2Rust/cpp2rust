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
    {
        let mut __tmp_1: Value<i16>;
        match ({
            __tmp_1 = Rc::new(RefCell::new(0_i16));
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => ({ (*m.borrow_mut()).subscript_move(__tmp_0, || 0_u32) }),
        }
        .write(1_u32)
    };
    {
        let mut __tmp_3: Value<i16>;
        match ({
            __tmp_3 = Rc::new(RefCell::new(1_i16));
            __tmp_3.as_pointer()
        },)
        {
            (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move(__tmp_2, || 0_u32) }),
        }
        .write(2_u32)
    };
    {
        let mut __tmp_5: Value<i16>;
        match ({
            __tmp_5 = Rc::new(RefCell::new(2_i16));
            __tmp_5.as_pointer()
        },)
        {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move(__tmp_4, || 0_u32) }),
        }
        .write(3_u32)
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    {
        let mut __tmp_7: Value<i16>;
        assert!(
            ((match ({
                __tmp_7 = Rc::new(RefCell::new(0_i16));
                __tmp_7.as_pointer()
            },)
            {
                (__tmp_6,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_6, || 0_u32) })
                }
            }
            .read())
                == 1_u32)
        )
    };
    {
        let mut __tmp_9: Value<i16>;
        assert!(
            ((match ({
                __tmp_9 = Rc::new(RefCell::new(1_i16));
                __tmp_9.as_pointer()
            },)
            {
                (__tmp_8,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_8, || 0_u32) })
                }
            }
            .read())
                == 2_u32)
        )
    };
    {
        let mut __tmp_11: Value<i16>;
        assert!(
            ((match ({
                __tmp_11 = Rc::new(RefCell::new(2_i16));
                __tmp_11.as_pointer()
            },)
            {
                (__tmp_10,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_10, || 0_u32) })
                }
            }
            .read())
                == 3_u32)
        )
    };
    let mut x: i32 = 4;
    {
        let mut __tmp_13: Value<i16>;
        match ({
            __tmp_13 = Rc::new(RefCell::new(1_i16));
            __tmp_13.as_pointer()
        },)
        {
            (__tmp_12,) => ({ (*m.borrow_mut()).subscript_move(__tmp_12, || 0_u32) }),
        }
        .write((x as u32))
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    {
        let mut __tmp_15: Value<i16>;
        assert!(
            ((match ({
                __tmp_15 = Rc::new(RefCell::new(0_i16));
                __tmp_15.as_pointer()
            },)
            {
                (__tmp_14,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_14, || 0_u32) })
                }
            }
            .read())
                == 1_u32)
        )
    };
    {
        let mut __tmp_17: Value<i16>;
        assert!(
            ((match ({
                __tmp_17 = Rc::new(RefCell::new(1_i16));
                __tmp_17.as_pointer()
            },)
            {
                (__tmp_16,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_16, || 0_u32) })
                }
            }
            .read())
                == 4_u32)
        )
    };
    {
        let mut __tmp_19: Value<i16>;
        assert!(
            ((match ({
                __tmp_19 = Rc::new(RefCell::new(2_i16));
                __tmp_19.as_pointer()
            },)
            {
                (__tmp_18,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_18, || 0_u32) })
                }
            }
            .read())
                == 3_u32)
        )
    };
    {
        let mut __tmp_21: Value<i16>;
        ({
            foo_0(
                (match ({
                    __tmp_21 = Rc::new(RefCell::new(0_i16));
                    __tmp_21.as_pointer()
                },)
                {
                    (__tmp_20,) => ({ (*m.borrow_mut()).subscript_move(__tmp_20, || 0_u32) }),
                }
                .read()),
            )
        })
    };
    {
        let mut __tmp_23: Value<i16>;
        assert!(
            ((match ({
                __tmp_23 = Rc::new(RefCell::new(0_i16));
                __tmp_23.as_pointer()
            },)
            {
                (__tmp_22,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_22, || 0_u32) })
                }
            }
            .read())
                == 1_u32)
        )
    };
    {
        let mut __tmp_25: Value<i16>;
        ({
            bar_1(
                match ({
                    __tmp_25 = Rc::new(RefCell::new(2_i16));
                    __tmp_25.as_pointer()
                },)
                {
                    (__tmp_24,) => ({ (*m.borrow_mut()).subscript_move(__tmp_24, || 0_u32) }),
                },
            )
        })
    };
    {
        let mut __tmp_27: Value<i16>;
        assert!(
            ((match ({
                __tmp_27 = Rc::new(RefCell::new(2_i16));
                __tmp_27.as_pointer()
            },)
            {
                (__tmp_26,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_26, || 0_u32) })
                }
            }
            .read())
                == 4_u32)
        )
    };
    {
        let mut __tmp_29: Value<i16>;
        let mut __tmp_31: Value<i16>;
        let mut __tmp_33: Value<i16>;
        let __rhs = (match ({
            __tmp_29 = Rc::new(RefCell::new(0_i16));
            __tmp_29.as_pointer()
        },)
        {
            (__tmp_28,) => ({ (*m.borrow_mut()).subscript_move(__tmp_28, || 0_u32) }),
        }
        .read())
        .wrapping_add(
            (match ({
                __tmp_31 = Rc::new(RefCell::new(2_i16));
                __tmp_31.as_pointer()
            },)
            {
                (__tmp_30,) => ({ (*m.borrow_mut()).subscript_move(__tmp_30, || 0_u32) }),
            }
            .read()),
        );
        match ({
            __tmp_33 = Rc::new(RefCell::new(0_i16));
            __tmp_33.as_pointer()
        },)
        {
            (__tmp_32,) => ({ (*m.borrow_mut()).subscript_move(__tmp_32, || 0_u32) }),
        }
        .write(__rhs)
    };
    {
        let mut __tmp_35: Value<i16>;
        assert!(
            ((match ({
                __tmp_35 = Rc::new(RefCell::new(0_i16));
                __tmp_35.as_pointer()
            },)
            {
                (__tmp_34,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_34, || 0_u32) })
                }
            }
            .read())
                == 5_u32)
        )
    };
    let end: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
    ));
    let it: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new({
        let mut __tmp_36: Value<i16>;
        ({
            __tmp_36 = Rc::new(RefCell::new(1_i16));
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&__tmp_36.as_pointer()))
        })
    }));
    object!(
        const_it,
        BidirectionalIterator<(Value<i16>, Value<u32>)>,
        |const_it| {
            let mut __tmp_38: Value<i16>;
            let mut __tmp_37: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
            CopyConstructible::copy_constructor(
                (const_it.clone()),
                ({
                    __tmp_37 = Rc::new(RefCell::new(
                        ({
                            __tmp_38 = Rc::new(RefCell::new(10_i16));
                            m.as_pointer()
                                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&__tmp_38.as_pointer())
                                })
                        }),
                    ));
                    __tmp_37.as_pointer()
                })
                .bind_lvalue_const(),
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
        let __tmp_39: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            ({
                CopyConstructible::copy_constructor(
                    (__tmp_39.as_pointer()),
                    (end.as_pointer()).bind_lvalue_const(),
                );
                __tmp_39.as_pointer()
            })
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
        let mut __tmp_40: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ({
                __tmp_40 = Rc::new(RefCell::new(
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
                ));
                __tmp_40.as_pointer()
            })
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
        let __tmp_41: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_42: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            ({
                CopyConstructible::copy_constructor(
                    (__tmp_41.as_pointer()),
                    ({
                        __tmp_42 = Rc::new(RefCell::new(
                            m.as_pointer()
                                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
                        ));
                        __tmp_42.as_pointer()
                    })
                    .bind_lvalue_const(),
                );
                __tmp_41.as_pointer()
            })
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
        let mut __tmp_44: Value<i16>;
        match ({
            __tmp_44 = Rc::new(RefCell::new(4_i16));
            __tmp_44.as_pointer()
        },)
        {
            (__tmp_43,) => ({ (*m.borrow_mut()).subscript_move(__tmp_43, || 0_u32) }),
        }
        .write(5_u32)
    };
    let it4: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new({
        let mut __tmp_45: Value<i16>;
        ({
            __tmp_45 = Rc::new(RefCell::new(4_i16));
            m.as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&__tmp_45.as_pointer()))
        })
    }));
    let mut p: Ptr<u32> = ((*Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .as_pointer());
    let mut x5: u32 = (p.read());
    {
        let mut __tmp_47: Value<i16>;
        assert!(
            ((match ({
                __tmp_47 = Rc::new(RefCell::new(4_i16));
                __tmp_47.as_pointer()
            },)
            {
                (__tmp_46,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_46, || 0_u32) })
                }
            }
            .read())
                == 5_u32)
        )
    };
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
    {
        let mut __tmp_49: Value<i16>;
        assert!(
            ((match ({
                __tmp_49 = Rc::new(RefCell::new(4_i16));
                __tmp_49.as_pointer()
            },)
            {
                (__tmp_48,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_48, || 0_u32) })
                }
            }
            .read())
                == 6_u32)
        )
    };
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
        |const_it4| {
            let mut __tmp_51: Value<i16>;
            let mut __tmp_50: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
            CopyConstructible::copy_constructor(
                (const_it4.clone()),
                ({
                    __tmp_50 = Rc::new(RefCell::new(
                        ({
                            __tmp_51 = Rc::new(RefCell::new(4_i16));
                            m.as_pointer()
                                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&__tmp_51.as_pointer())
                                })
                        }),
                    ));
                    __tmp_50.as_pointer()
                })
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
    assert!(({ ((*r.upgrade().deref()).len() == 4_usize) }));
    {
        let mut __tmp_53: Value<i16>;
        let mut __tmp_52: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        let mut __tmp_54: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        assert!(NotEqualComparable::is_not_equal(
            ({
                __tmp_52 = Rc::new(RefCell::new(
                    ({
                        __tmp_53 = Rc::new(RefCell::new(4_i16));
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                __m.find(&__tmp_53.as_pointer())
                            })
                    }),
                ));
                __tmp_52.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                __tmp_54 = Rc::new(RefCell::new(
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
                ));
                __tmp_54.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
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
    {
        let mut __tmp_56: Value<i16>;
        let mut __tmp_55: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        let mut __tmp_57: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_55 = Rc::new(RefCell::new(
                    ({
                        __tmp_56 = Rc::new(RefCell::new(4_i16));
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                __m.find(&__tmp_56.as_pointer())
                            })
                    }),
                ));
                __tmp_55.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                __tmp_57 = Rc::new(RefCell::new(
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
                ));
                __tmp_57.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_59: Value<i16>;
        match ({
            __tmp_59 = Rc::new(RefCell::new(7_i16));
            __tmp_59.as_pointer()
        },)
        {
            (__tmp_58,) => ({ (*m.borrow_mut()).subscript_move(__tmp_58, || 0_u32) }),
        }
        .write(7_u32)
    };
    {
        let mut __tmp_61: Value<i16>;
        match ({
            __tmp_61 = Rc::new(RefCell::new(8_i16));
            __tmp_61.as_pointer()
        },)
        {
            (__tmp_60,) => ({ (*m.borrow_mut()).subscript_move(__tmp_60, || 0_u32) }),
        }
        .write(8_u32)
    };
    {
        let mut __tmp_63: Value<i16>;
        match ({
            __tmp_63 = Rc::new(RefCell::new(9_i16));
            __tmp_63.as_pointer()
        },)
        {
            (__tmp_62,) => ({ (*m.borrow_mut()).subscript_move(__tmp_62, || 0_u32) }),
        }
        .write(9_u32)
    };
    assert!(({ ((*r.upgrade().deref()).len() == 6_usize) }));
    {
        let mut __tmp_64: Value<i16>;
        assert!(
            (Map::erase_key(m.as_pointer(), &{
                __tmp_64 = Rc::new(RefCell::new(10_i16));
                __tmp_64.as_pointer()
            }) == 0_usize)
        )
    };
    let mut key9: i32 = 9;
    {
        let mut __tmp_65: Value<i16>;
        assert!(
            (Map::erase_key(m.as_pointer(), &{
                __tmp_65 = Rc::new(RefCell::new((key9 as i16)));
                __tmp_65.as_pointer()
            }) == 1_usize)
        )
    };
    assert!(({ ((*r.upgrade().deref()).len() == 5_usize) }));
    object!(
        cit,
        BidirectionalIterator<(Value<i16>, Value<u32>)>,
        |cit| {
            let mut __tmp_67: Value<i16>;
            let mut __tmp_66: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
            CopyConstructible::copy_constructor(
                (cit.clone()),
                ({
                    __tmp_66 = Rc::new(RefCell::new(
                        ({
                            __tmp_67 = Rc::new(RefCell::new(7_i16));
                            m.as_pointer()
                                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                    __m.find(&__tmp_67.as_pointer())
                                })
                        }),
                    ));
                    __tmp_66.as_pointer()
                })
                .bind_lvalue_const(),
            )
        }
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
    {
        let mut __tmp_69: Value<i16>;
        let mut __tmp_68: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        assert!(Cpp17EqualityComparable::is_equal(
            (next.as_pointer()).bind_lvalue_const(),
            ({
                __tmp_68 = Rc::new(RefCell::new(
                    ({
                        __tmp_69 = Rc::new(RefCell::new(8_i16));
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                __m.find(&__tmp_69.as_pointer())
                            })
                    }),
                ));
                __tmp_68.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_70: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue().as_pointer(),
            ({
                __tmp_70 = Rc::new(RefCell::new(Map::erase(m.as_pointer(), &{
                    let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    CopyConstructible::copy_constructor(
                        (__v.as_pointer()),
                        (next.as_pointer()).bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })));
                __tmp_70.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        let mut __tmp_71: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        assert!(Cpp17EqualityComparable::is_equal(
            (next.as_pointer()).bind_lvalue_const(),
            ({
                __tmp_71 = Rc::new(RefCell::new(
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
                ));
                __tmp_71.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    {
        let mut __tmp_73: Value<i16>;
        let mut __tmp_72: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        let mut __tmp_74: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_72 = Rc::new(RefCell::new(
                    ({
                        __tmp_73 = Rc::new(RefCell::new(8_i16));
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                __m.find(&__tmp_73.as_pointer())
                            })
                    }),
                ));
                __tmp_72.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                __tmp_74 = Rc::new(RefCell::new(
                    m.as_pointer()
                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end()),
                ));
                __tmp_74.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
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
        (__tmp_75,) => ({ (*other_map.borrow_mut()).subscript(__tmp_75, || 0_f64) }),
    }
    .write(value);
    value = (match (key0.as_pointer(),) {
        (__tmp_76,) => ({ (*other_map.borrow_mut()).subscript(__tmp_76, || 0_f64) }),
    }
    .read());
    assert!(({ ((*other_map.borrow()).len() == 1_usize) }));
    assert!(
        ((match (key0.as_pointer(),) {
            (__tmp_77,) => {
                ({ (*other_map.borrow_mut()).subscript(__tmp_77, || 0_f64) })
            }
        }
        .read())
            == value)
    );
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    let mut k: i32 = 0;
    {
        let mut __tmp_78: Value<i16>;
        assert!(
            (((*m.borrow())
                .get(&{
                    __tmp_78 = Rc::new(RefCell::new((k as i16)));
                    __tmp_78.as_pointer()
                })
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
                .read())
                == 5_u32)
        )
    };
    k.prefix_inc();
    {
        let mut __tmp_79: Value<i16>;
        assert!(
            (((*m.borrow())
                .get(&{
                    __tmp_79 = Rc::new(RefCell::new((k as i16)));
                    __tmp_79.as_pointer()
                })
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
                .read())
                == 4_u32)
        )
    };
    k.prefix_inc();
    {
        let mut __tmp_80: Value<i16>;
        assert!(
            (((*m.borrow())
                .get(&{
                    __tmp_80 = Rc::new(RefCell::new((k as i16)));
                    __tmp_80.as_pointer()
                })
                .expect("out of range!")
                .borrow()
                .1
                .as_pointer()
                .read())
                == 4_u32)
        )
    };
    let m2: Value<Map<i32, (Value<i32>, Value<bool>)>> = Rc::new(RefCell::new(Map::new()));
    assert!(({ ((*m2.borrow()).len() == 0_usize) }));
    object!(indexes, CxxVector<i32>, |indexes| {
        DefaultConstructible::default_constructor((indexes.clone()))
    });
    {
        let mut i: u32 = 60_u32;
        'loop_: while (i > 30_u32) {
            'for_body: {
                {
                    let mut __tmp_81: Value<i32>;
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        ({
                            __tmp_81 = Rc::new(RefCell::new((i as i32)));
                            __tmp_81.as_pointer()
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
        'loop_: while (i > 60_u32) {
            'for_body: {
                {
                    let mut __tmp_82: Value<i32>;
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        ({
                            __tmp_82 = Rc::new(RefCell::new((i as i32)));
                            __tmp_82.as_pointer()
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
        'loop_: while (i > 0_u32) {
            'for_body: {
                {
                    let mut __tmp_83: Value<i32>;
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        ({
                            __tmp_83 = Rc::new(RefCell::new((i as i32)));
                            __tmp_83.as_pointer()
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
        'loop_: while ((i as usize) < CxxVector::size((indexes.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                match (CxxVector::element(
                    (indexes.as_pointer()).bind_lvalue(),
                    (i as usize),
                ),)
                {
                    (__tmp_84,) => ({ (*m2.borrow_mut()).subscript(__tmp_84, || false) }),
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
        let mut __tmp_85 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(2))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_85.0.as_pointer(), || __tmp_85);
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
        let mut __tmp_86 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(3))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_86.0.as_pointer(), || __tmp_86);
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
        let mut __tmp_88: Value<(Value<i32>, Value<i32>)>;
        {
            let mut __tmp_89 = {
                {
                    let __v: Value<(Value<i32>, Value<i32>)> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    match ({
                        __tmp_88 = Rc::new(RefCell::new((
                            Rc::new(RefCell::new(4)),
                            Rc::new(RefCell::new(5)),
                        )));
                        __tmp_88.as_pointer()
                    },)
                    {
                        (__tmp_87,) => {
                            {
                                let (__return, (__arg0,)) = (
                                    (__v.as_pointer()).with(|__p| __p.0.as_pointer()),
                                    ((*__tmp_87.upgrade().deref()).0.as_pointer(),),
                                );
                                __return.write((__arg0.read()));
                            };
                            {
                                let (__return, (__arg0,)) = (
                                    (__v.as_pointer()).with(|__p| __p.1.as_pointer()),
                                    ((*__tmp_87.upgrade().deref()).1.as_pointer(),),
                                );
                                __return.write((__arg0.read()));
                            };
                        }
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let (__it, __inserted) =
                Map::emplace(m3.as_pointer(), &__tmp_89.0.as_pointer(), || __tmp_89);
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*m3.borrow()).len() == 2_usize) }));
    {
        let mut __tmp_91: Value<i32>;
        assert!(
            ((match ({
                __tmp_91 = Rc::new(RefCell::new(1));
                __tmp_91.as_pointer()
            },)
            {
                (__tmp_90,) => {
                    ({ (*m3.borrow_mut()).subscript_move(__tmp_90, || 0_i32) })
                }
            }
            .read())
                == 2)
        )
    };
    {
        let mut __tmp_93: Value<i32>;
        assert!(
            ((match ({
                __tmp_93 = Rc::new(RefCell::new(4));
                __tmp_93.as_pointer()
            },)
            {
                (__tmp_92,) => {
                    ({ (*m3.borrow_mut()).subscript_move(__tmp_92, || 0_i32) })
                }
            }
            .read())
                == 5)
        )
    };
    let hinted: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new({
        let mut __tmp_95: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>;
        {
            let mut __tmp_94 = {
                {
                    let __v: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    CopyConstructible::copy_constructor(
                        (__v.as_pointer()),
                        ({
                            __tmp_95 = Rc::new(RefCell::new(
                                m3.as_pointer()
                                    .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
                            ));
                            __tmp_95.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let mut __tmp_96 = { (Rc::new(RefCell::new(6)), Rc::new(RefCell::new(7))) };
            let _ = (__tmp_94).clone();
            Map::emplace(m3.as_pointer(), &__tmp_96.0.as_pointer(), || __tmp_96).0
        }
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
    {
        let mut __tmp_98: Value<i32>;
        assert!(
            ((match ({
                __tmp_98 = Rc::new(RefCell::new(8));
                __tmp_98.as_pointer()
            },)
            {
                (__tmp_97,) => {
                    ({ (*m3.borrow_mut()).subscript_move(__tmp_97, || 0_i32) })
                }
            }
            .read())
                == 9)
        )
    };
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
    {
        let mut __tmp_100: Value<i32>;
        assert!(
            (match ({
                __tmp_100 = Rc::new(RefCell::new(1));
                __tmp_100.as_pointer()
            },)
            {
                (__tmp_99,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_99, || <Point>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.x)
                == 3)
        )
    };
    {
        let mut __tmp_102: Value<i32>;
        assert!(
            (match ({
                __tmp_102 = Rc::new(RefCell::new(1));
                __tmp_102.as_pointer()
            },)
            {
                (__tmp_101,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_101, || <Point>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.y)
                == 4)
        )
    };
    {
        let mut __tmp_103 = {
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
            Map::emplace(points.as_pointer(), &__tmp_103.0.as_pointer(), || __tmp_103);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    {
        let mut __tmp_105: Value<i32>;
        assert!(
            (match ({
                __tmp_105 = Rc::new(RefCell::new(8));
                __tmp_105.as_pointer()
            },)
            {
                (__tmp_104,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_104, || <Point>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.x)
                == 5)
        )
    };
    {
        let mut __tmp_107: Value<i32>;
        assert!(
            (match ({
                __tmp_107 = Rc::new(RefCell::new(8));
                __tmp_107.as_pointer()
            },)
            {
                (__tmp_106,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_106, || <Point>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.y)
                == 6)
        )
    };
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
    let value_0: Ptr<u32> = {
        let mut __tmp_108: Value<i16>;
        (*m.borrow())
            .get(&{
                __tmp_108 = Rc::new(RefCell::new((k as i16)));
                __tmp_108.as_pointer()
            })
            .expect("out of range!")
            .borrow()
            .1
            .as_pointer()
    };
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
        let mut __tmp_110: Value<Ptr<i32>>;
        {
            match ({
                __tmp_110 = Rc::new(RefCell::new((pk2.as_pointer())));
                __tmp_110.as_pointer()
            },)
            {
                (__tmp_109,) => {
                    ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_109, || 0_i32) })
                }
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    {
        let mut __tmp_112: Value<Ptr<i32>>;
        assert!(
            ((match ({
                __tmp_112 = Rc::new(RefCell::new((pk2.as_pointer())));
                __tmp_112.as_pointer()
            },)
            {
                (__tmp_111,) => {
                    ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_111, || 0_i32) })
                }
            }
            .read())
                == 6)
        )
    };
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        let t: Value<Map<i64, (Value<i64>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
        {
            let mut __tmp_114: Value<i64>;
            match ({
                __tmp_114 = Rc::new(RefCell::new(1_i64));
                __tmp_114.as_pointer()
            },)
            {
                (__tmp_113,) => ({ (*t.borrow_mut()).subscript_move(__tmp_113, || 0_i32) }),
            }
            .write(5)
        };
        {
            let mut __tmp_116: Value<i64>;
            {
                match ({
                    __tmp_116 = Rc::new(RefCell::new(2_i64));
                    __tmp_116.as_pointer()
                },)
                {
                    (__tmp_115,) => ({ (*t.borrow_mut()).subscript_move(__tmp_115, || 0_i32) }),
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            let mut __tmp_118: Value<i64>;
            match ({
                __tmp_118 = Rc::new(RefCell::new(3_i64));
                __tmp_118.as_pointer()
            },)
            {
                (__tmp_117,) => ({ (*t.borrow_mut()).subscript_move(__tmp_117, || 0_i32) }),
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r: Ptr<i32> = {
            let mut __tmp_120: Value<i64>;
            match ({
                __tmp_120 = Rc::new(RefCell::new(1_i64));
                __tmp_120.as_pointer()
            },)
            {
                (__tmp_119,) => ({ (*t.borrow_mut()).subscript_move(__tmp_119, || 0_i32) }),
            }
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            let mut __tmp_122: Value<i64>;
            (match ({
                __tmp_122 = Rc::new(RefCell::new(2_i64));
                __tmp_122.as_pointer()
            },)
            {
                (__tmp_121,) => ({ (*t.borrow_mut()).subscript_move(__tmp_121, || 0_i32) }),
            })
        };
        p.write(4);
        {
            let mut __tmp_124: Value<i64>;
            ({
                inc_2(
                    match ({
                        __tmp_124 = Rc::new(RefCell::new(3_i64));
                        __tmp_124.as_pointer()
                    },)
                    {
                        (__tmp_123,) => ({ (*t.borrow_mut()).subscript_move(__tmp_123, || 0_i32) }),
                    },
                )
            })
        };
        {
            let mut __tmp_126: Value<i64>;
            let mut __tmp_128: Value<i64>;
            Swappable::swap(
                (match ({
                    __tmp_126 = Rc::new(RefCell::new(1_i64));
                    __tmp_126.as_pointer()
                },)
                {
                    (__tmp_125,) => ({ (*t.borrow_mut()).subscript_move(__tmp_125, || 0_i32) }),
                })
                .bind_lvalue(),
                (match ({
                    __tmp_128 = Rc::new(RefCell::new(2_i64));
                    __tmp_128.as_pointer()
                },)
                {
                    (__tmp_127,) => ({ (*t.borrow_mut()).subscript_move(__tmp_127, || 0_i32) }),
                })
                .bind_lvalue(),
            )
        };
        let mut x: i32 = {
            let mut __tmp_130: Value<i64>;
            let mut __tmp_132: Value<i64>;
            ((match ({
                __tmp_130 = Rc::new(RefCell::new(1_i64));
                __tmp_130.as_pointer()
            },)
            {
                (__tmp_129,) => ({ (*t.borrow_mut()).subscript_move(__tmp_129, || 0_i32) }),
            }
            .read())
                + (match ({
                    __tmp_132 = Rc::new(RefCell::new(2_i64));
                    __tmp_132.as_pointer()
                },)
                {
                    (__tmp_131,) => ({ (*t.borrow_mut()).subscript_move(__tmp_131, || 0_i32) }),
                }
                .read()))
        };
        assert!(
            (((x == 10)
                && ({
                    let mut __tmp_134: Value<i64>;
                    ((match ({
                        __tmp_134 = Rc::new(RefCell::new(1_i64));
                        __tmp_134.as_pointer()
                    },)
                    {
                        (__tmp_133,) => ({ (*t.borrow_mut()).subscript_move(__tmp_133, || 0_i32) }),
                    }
                    .read())
                        == 4)
                }))
                && ({
                    let mut __tmp_136: Value<i64>;
                    ((match ({
                        __tmp_136 = Rc::new(RefCell::new(2_i64));
                        __tmp_136.as_pointer()
                    },)
                    {
                        (__tmp_135,) => ({ (*t.borrow_mut()).subscript_move(__tmp_135, || 0_i32) }),
                    }
                    .read())
                        == 6)
                }))
                && ({
                    let mut __tmp_138: Value<i64>;
                    ((match ({
                        __tmp_138 = Rc::new(RefCell::new(3_i64));
                        __tmp_138.as_pointer()
                    },)
                    {
                        (__tmp_137,) => ({ (*t.borrow_mut()).subscript_move(__tmp_137, || 0_i32) }),
                    }
                    .read())
                        == 2)
                })
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
