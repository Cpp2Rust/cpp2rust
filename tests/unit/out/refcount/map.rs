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
        temporary!(__tmp_1: Value<i16 >);
        match ({
            temporary!(__tmp_1 = Rc::new(RefCell::new(0_i16)));
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => ({ (*m.borrow_mut()).subscript_move(__tmp_0, || 0_u32) }),
        }
        .write(1_u32)
    };
    {
        temporary!(__tmp_3: Value<i16 >);
        match ({
            temporary!(__tmp_3 = Rc::new(RefCell::new(1_i16)));
            __tmp_3.as_pointer()
        },)
        {
            (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move(__tmp_2, || 0_u32) }),
        }
        .write(2_u32)
    };
    {
        temporary!(__tmp_5: Value<i16 >);
        match ({
            temporary!(__tmp_5 = Rc::new(RefCell::new(2_i16)));
            __tmp_5.as_pointer()
        },)
        {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move(__tmp_4, || 0_u32) }),
        }
        .write(3_u32)
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    {
        temporary!(__tmp_7: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_7 = Rc::new(RefCell::new(0_i16)));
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
        temporary!(__tmp_9: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_9 = Rc::new(RefCell::new(1_i16)));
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
        temporary!(__tmp_11: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_11 = Rc::new(RefCell::new(2_i16)));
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
        temporary!(__tmp_13: Value<i16 >);
        match ({
            temporary!(__tmp_13 = Rc::new(RefCell::new(1_i16)));
            __tmp_13.as_pointer()
        },)
        {
            (__tmp_12,) => ({ (*m.borrow_mut()).subscript_move(__tmp_12, || 0_u32) }),
        }
        .write((x as u32))
    };
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    {
        temporary!(__tmp_15: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_15 = Rc::new(RefCell::new(0_i16)));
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
        temporary!(__tmp_17: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_17 = Rc::new(RefCell::new(1_i16)));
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
        temporary!(__tmp_19: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_19 = Rc::new(RefCell::new(2_i16)));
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
        temporary!(__tmp_21: Value<i16 >);
        ({
            foo_0(
                (match ({
                    temporary!(__tmp_21 = Rc::new(RefCell::new(0_i16)));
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
        temporary!(__tmp_23: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_23 = Rc::new(RefCell::new(0_i16)));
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
        temporary!(__tmp_25: Value<i16 >);
        ({
            bar_1(
                match ({
                    temporary!(__tmp_25 = Rc::new(RefCell::new(2_i16)));
                    __tmp_25.as_pointer()
                },)
                {
                    (__tmp_24,) => ({ (*m.borrow_mut()).subscript_move(__tmp_24, || 0_u32) }),
                },
            )
        })
    };
    {
        temporary!(__tmp_27: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_27 = Rc::new(RefCell::new(2_i16)));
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
        temporary!(__tmp_29: Value<i16 >);
        temporary!(__tmp_31: Value<i16 >);
        temporary!(__tmp_33: Value<i16 >);
        let __rhs = (match ({
            temporary!(__tmp_29 = Rc::new(RefCell::new(0_i16)));
            __tmp_29.as_pointer()
        },)
        {
            (__tmp_28,) => ({ (*m.borrow_mut()).subscript_move(__tmp_28, || 0_u32) }),
        }
        .read())
        .wrapping_add(
            (match ({
                temporary!(__tmp_31 = Rc::new(RefCell::new(2_i16)));
                __tmp_31.as_pointer()
            },)
            {
                (__tmp_30,) => ({ (*m.borrow_mut()).subscript_move(__tmp_30, || 0_u32) }),
            }
            .read()),
        );
        match ({
            temporary!(__tmp_33 = Rc::new(RefCell::new(0_i16)));
            __tmp_33.as_pointer()
        },)
        {
            (__tmp_32,) => ({ (*m.borrow_mut()).subscript_move(__tmp_32, || 0_u32) }),
        }
        .write(__rhs)
    };
    {
        temporary!(__tmp_35: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_35 = Rc::new(RefCell::new(0_i16)));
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
        temporary!(__tmp_37: Value<i16 >);
        match ({
            temporary!(__tmp_37 = Rc::new(RefCell::new(1_i16)));
            __tmp_37.as_pointer()
        },)
        {
            (__tmp_36,) => m
                .as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&(__tmp_36).clone())),
        }
    }));
    object!(
        const_it,
        BidirectionalIterator<(Value<i16>, Value<u32>)>,
        |const_it| {
            temporary!(__tmp_40: Value<i16 >);
            temporary!(__tmp_38: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
            CopyConstructible::copy_constructor(
                (const_it.clone()),
                ({
                    temporary!(
                        __tmp_38 = Rc::new(RefCell::new(
                            match ({
                                temporary!(__tmp_40 = Rc::new(RefCell::new(10_i16)));
                                __tmp_40.as_pointer()
                            },)
                            {
                                (__tmp_39,) => {
                                    m.as_pointer().with(
                                        |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                            __m.find(&(__tmp_39).clone())
                                        },
                                    )
                                }
                            }
                        ))
                    );
                    __tmp_38.as_pointer()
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
        temporary!(__tmp_41: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_41,
                    CopyConstructible::copy_constructor(
                        (__tmp_41.as_pointer()),
                        (end.as_pointer()).bind_lvalue_const()
                    )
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
    assert!((x2 == 0_u32));
    let mut x3: u32 = if {
        temporary!(__tmp_42: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_42 = Rc::new(RefCell::new(
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    ))
                );
                __tmp_42.as_pointer()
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
        temporary!(__tmp_44: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        temporary!(__tmp_43: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (const_it.as_pointer()).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_43,
                    CopyConstructible::copy_constructor(
                        (__tmp_43.as_pointer()),
                        ({
                            temporary!(
                                __tmp_44 = Rc::new(RefCell::new(
                                    m.as_pointer()
                                        .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                                ))
                            );
                            __tmp_44.as_pointer()
                        })
                        .bind_lvalue_const()
                    )
                );
                __tmp_43.as_pointer()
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
        temporary!(__tmp_46: Value<i16 >);
        match ({
            temporary!(__tmp_46 = Rc::new(RefCell::new(4_i16)));
            __tmp_46.as_pointer()
        },)
        {
            (__tmp_45,) => ({ (*m.borrow_mut()).subscript_move(__tmp_45, || 0_u32) }),
        }
        .write(5_u32)
    };
    let it4: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> = Rc::new(RefCell::new({
        temporary!(__tmp_48: Value<i16 >);
        match ({
            temporary!(__tmp_48 = Rc::new(RefCell::new(4_i16)));
            __tmp_48.as_pointer()
        },)
        {
            (__tmp_47,) => m
                .as_pointer()
                .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.find(&(__tmp_47).clone())),
        }
    }));
    let mut p: Ptr<u32> = ((*Indirection::indirection((it4.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .as_pointer());
    let mut x5: u32 = (p.read());
    {
        temporary!(__tmp_50: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_50 = Rc::new(RefCell::new(4_i16)));
                __tmp_50.as_pointer()
            },)
            {
                (__tmp_49,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_49, || 0_u32) })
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
        temporary!(__tmp_52: Value<i16 >);
        assert!(
            ((match ({
                temporary!(__tmp_52 = Rc::new(RefCell::new(4_i16)));
                __tmp_52.as_pointer()
            },)
            {
                (__tmp_51,) => {
                    ({ (*m.borrow_mut()).subscript_move(__tmp_51, || 0_u32) })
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
            temporary!(__tmp_55: Value<i16 >);
            temporary!(__tmp_53: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
            CopyConstructible::copy_constructor(
                (const_it4.clone()),
                ({
                    temporary!(
                        __tmp_53 = Rc::new(RefCell::new(
                            match ({
                                temporary!(__tmp_55 = Rc::new(RefCell::new(4_i16)));
                                __tmp_55.as_pointer()
                            },)
                            {
                                (__tmp_54,) => {
                                    m.as_pointer().with(
                                        |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                            __m.find(&(__tmp_54).clone())
                                        },
                                    )
                                }
                            }
                        ))
                    );
                    __tmp_53.as_pointer()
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
        temporary!(__tmp_58: Value<i16 >);
        temporary!(__tmp_56: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        temporary!(__tmp_59: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        assert!(NotEqualComparable::is_not_equal(
            ({
                temporary!(
                    __tmp_56 = Rc::new(RefCell::new(
                        match ({
                            temporary!(__tmp_58 = Rc::new(RefCell::new(4_i16)));
                            __tmp_58.as_pointer()
                        },)
                        {
                            (__tmp_57,) => {
                                m.as_pointer()
                                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                        __m.find(&(__tmp_57).clone())
                                    })
                            }
                        }
                    ))
                );
                __tmp_56.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_59 = Rc::new(RefCell::new(
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    ))
                );
                __tmp_59.as_pointer()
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
        temporary!(__tmp_62: Value<i16 >);
        temporary!(__tmp_60: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        temporary!(__tmp_63: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_60 = Rc::new(RefCell::new(
                        match ({
                            temporary!(__tmp_62 = Rc::new(RefCell::new(4_i16)));
                            __tmp_62.as_pointer()
                        },)
                        {
                            (__tmp_61,) => {
                                m.as_pointer()
                                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                        __m.find(&(__tmp_61).clone())
                                    })
                            }
                        }
                    ))
                );
                __tmp_60.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_63 = Rc::new(RefCell::new(
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    ))
                );
                __tmp_63.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_65: Value<i16 >);
        match ({
            temporary!(__tmp_65 = Rc::new(RefCell::new(7_i16)));
            __tmp_65.as_pointer()
        },)
        {
            (__tmp_64,) => ({ (*m.borrow_mut()).subscript_move(__tmp_64, || 0_u32) }),
        }
        .write(7_u32)
    };
    {
        temporary!(__tmp_67: Value<i16 >);
        match ({
            temporary!(__tmp_67 = Rc::new(RefCell::new(8_i16)));
            __tmp_67.as_pointer()
        },)
        {
            (__tmp_66,) => ({ (*m.borrow_mut()).subscript_move(__tmp_66, || 0_u32) }),
        }
        .write(8_u32)
    };
    {
        temporary!(__tmp_69: Value<i16 >);
        match ({
            temporary!(__tmp_69 = Rc::new(RefCell::new(9_i16)));
            __tmp_69.as_pointer()
        },)
        {
            (__tmp_68,) => ({ (*m.borrow_mut()).subscript_move(__tmp_68, || 0_u32) }),
        }
        .write(9_u32)
    };
    assert!(({ ((*r.upgrade().deref()).len() == 6_usize) }));
    {
        temporary!(__tmp_70: Value<i16 >);
        assert!(
            (Map::erase_key(m.as_pointer(), &{
                temporary!(__tmp_70 = Rc::new(RefCell::new(10_i16)));
                __tmp_70.as_pointer()
            }) == 0_usize)
        )
    };
    let mut key9: i32 = 9;
    {
        temporary!(__tmp_71: Value<i16 >);
        assert!(
            (Map::erase_key(m.as_pointer(), &{
                temporary!(__tmp_71 = Rc::new(RefCell::new((key9 as i16))));
                __tmp_71.as_pointer()
            }) == 1_usize)
        )
    };
    assert!(({ ((*r.upgrade().deref()).len() == 5_usize) }));
    object!(
        cit,
        BidirectionalIterator<(Value<i16>, Value<u32>)>,
        |cit| {
            temporary!(__tmp_74: Value<i16 >);
            temporary!(__tmp_72: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
            CopyConstructible::copy_constructor(
                (cit.clone()),
                ({
                    temporary!(
                        __tmp_72 = Rc::new(RefCell::new(
                            match ({
                                temporary!(__tmp_74 = Rc::new(RefCell::new(7_i16)));
                                __tmp_74.as_pointer()
                            },)
                            {
                                (__tmp_73,) => {
                                    m.as_pointer().with(
                                        |__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                            __m.find(&(__tmp_73).clone())
                                        },
                                    )
                                }
                            }
                        ))
                    );
                    __tmp_72.as_pointer()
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
        temporary!(__tmp_77: Value<i16 >);
        temporary!(__tmp_75: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        assert!(Cpp17EqualityComparable::is_equal(
            (next.as_pointer()).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_75 = Rc::new(RefCell::new(
                        match ({
                            temporary!(__tmp_77 = Rc::new(RefCell::new(8_i16)));
                            __tmp_77.as_pointer()
                        },)
                        {
                            (__tmp_76,) => {
                                m.as_pointer()
                                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                        __m.find(&(__tmp_76).clone())
                                    })
                            }
                        }
                    ))
                );
                __tmp_75.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_78: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue().as_pointer(),
            ({
                temporary!(
                    __tmp_78 = Rc::new(RefCell::new(Map::erase(m.as_pointer(), &{
                        let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        CopyConstructible::copy_constructor(
                            (__v.as_pointer()),
                            (next.as_pointer()).bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    })))
                );
                __tmp_78.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_79: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        assert!(Cpp17EqualityComparable::is_equal(
            (next.as_pointer()).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_79 = Rc::new(RefCell::new(
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    ))
                );
                __tmp_79.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    assert!(({ ((*r.upgrade().deref()).len() == 3_usize) }));
    {
        temporary!(__tmp_82: Value<i16 >);
        temporary!(__tmp_80: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        temporary!(__tmp_83: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> >);
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_80 = Rc::new(RefCell::new(
                        match ({
                            temporary!(__tmp_82 = Rc::new(RefCell::new(8_i16)));
                            __tmp_82.as_pointer()
                        },)
                        {
                            (__tmp_81,) => {
                                m.as_pointer()
                                    .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| {
                                        __m.find(&(__tmp_81).clone())
                                    })
                            }
                        }
                    ))
                );
                __tmp_80.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_83 = Rc::new(RefCell::new(
                        m.as_pointer()
                            .with(|__m: &Map<i16, (Value<i16>, Value<u32>)>| __m.end())
                    ))
                );
                __tmp_83.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    let other_map: Value<
        Map<(Value<i32>, Value<i64>), (Value<(Value<i32>, Value<i64>)>, Value<f64>)>,
    > = Rc::new(RefCell::new(Map::new()));
    assert!(({ ((*other_map.borrow()).len() == 0_usize) }));
    let key0: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new({
        temporary!(__tmp_84: i32 );
        (
            Rc::new(RefCell::new(1)),
            Rc::new(RefCell::new(
                ((*{
                    temporary!(__tmp_84 = 1);
                    &mut __tmp_84
                }) as i64),
            )),
        )
    }));
    let mut value: f64 = 2_f64;
    match (key0.as_pointer(),) {
        (__tmp_85,) => ({ (*other_map.borrow_mut()).subscript(__tmp_85, || 0_f64) }),
    }
    .write(value);
    value = (match (key0.as_pointer(),) {
        (__tmp_86,) => ({ (*other_map.borrow_mut()).subscript(__tmp_86, || 0_f64) }),
    }
    .read());
    assert!(({ ((*other_map.borrow()).len() == 1_usize) }));
    assert!(
        ((match (key0.as_pointer(),) {
            (__tmp_87,) => {
                ({ (*other_map.borrow_mut()).subscript(__tmp_87, || 0_f64) })
            }
        }
        .read())
            == value)
    );
    assert!(({ ((*m.borrow()).len() == 3_usize) }));
    let mut k: i32 = 0;
    {
        temporary!(__tmp_88: Value<i16 >);
        assert!(
            (((*m.borrow())
                .get(&{
                    temporary!(__tmp_88 = Rc::new(RefCell::new((k as i16))));
                    __tmp_88.as_pointer()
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
        temporary!(__tmp_89: Value<i16 >);
        assert!(
            (((*m.borrow())
                .get(&{
                    temporary!(__tmp_89 = Rc::new(RefCell::new((k as i16))));
                    __tmp_89.as_pointer()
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
        temporary!(__tmp_90: Value<i16 >);
        assert!(
            (((*m.borrow())
                .get(&{
                    temporary!(__tmp_90 = Rc::new(RefCell::new((k as i16))));
                    __tmp_90.as_pointer()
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
                    temporary!(__tmp_91: Value<i32 >);
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        ({
                            temporary!(__tmp_91 = Rc::new(RefCell::new((i as i32))));
                            __tmp_91.as_pointer()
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
                    temporary!(__tmp_92: Value<i32 >);
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        ({
                            temporary!(__tmp_92 = Rc::new(RefCell::new((i as i32))));
                            __tmp_92.as_pointer()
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
                    temporary!(__tmp_93: Value<i32 >);
                    CxxVector::push_back_rvalue(
                        (indexes.as_pointer()).bind_lvalue(),
                        ({
                            temporary!(__tmp_93 = Rc::new(RefCell::new((i as i32))));
                            __tmp_93.as_pointer()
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
                    (__tmp_94,) => ({ (*m2.borrow_mut()).subscript(__tmp_94, || false) }),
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
    }
    let m3: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_95 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(2))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_95.0.as_pointer(), || __tmp_95);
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
        let mut __tmp_96 = { (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(3))) };
        let (__it, __inserted) =
            Map::emplace(m3.as_pointer(), &__tmp_96.0.as_pointer(), || __tmp_96);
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
        temporary!(__tmp_98: Value<(Value<i32>, Value<i32>) >);
        {
            let mut __tmp_99 = {
                {
                    let __v: Value<(Value<i32>, Value<i32>)> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    match ({
                        temporary!(
                            __tmp_98 = Rc::new(RefCell::new((
                                Rc::new(RefCell::new(4)),
                                Rc::new(RefCell::new(5))
                            )))
                        );
                        __tmp_98.as_pointer()
                    },)
                    {
                        (__tmp_97,) => {
                            {
                                let (__return, (__arg0,)) = (
                                    (__v.as_pointer()).with(|__p| __p.0.as_pointer()),
                                    ((*__tmp_97.upgrade().deref()).0.as_pointer(),),
                                );
                                __return.write((__arg0.read()));
                            };
                            {
                                let (__return, (__arg0,)) = (
                                    (__v.as_pointer()).with(|__p| __p.1.as_pointer()),
                                    ((*__tmp_97.upgrade().deref()).1.as_pointer(),),
                                );
                                __return.write((__arg0.read()));
                            };
                        }
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let (__it, __inserted) =
                Map::emplace(m3.as_pointer(), &__tmp_99.0.as_pointer(), || __tmp_99);
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*m3.borrow()).len() == 2_usize) }));
    {
        temporary!(__tmp_101: Value<i32 >);
        assert!(
            ((match ({
                temporary!(__tmp_101 = Rc::new(RefCell::new(1)));
                __tmp_101.as_pointer()
            },)
            {
                (__tmp_100,) => {
                    ({ (*m3.borrow_mut()).subscript_move(__tmp_100, || 0_i32) })
                }
            }
            .read())
                == 2)
        )
    };
    {
        temporary!(__tmp_103: Value<i32 >);
        assert!(
            ((match ({
                temporary!(__tmp_103 = Rc::new(RefCell::new(4)));
                __tmp_103.as_pointer()
            },)
            {
                (__tmp_102,) => {
                    ({ (*m3.borrow_mut()).subscript_move(__tmp_102, || 0_i32) })
                }
            }
            .read())
                == 5)
        )
    };
    let hinted: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new({
        temporary!(__tmp_105: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> >);
        {
            let mut __tmp_104 = {
                {
                    let __v: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    CopyConstructible::copy_constructor(
                        (__v.as_pointer()),
                        ({
                            temporary!(
                                __tmp_105 = Rc::new(RefCell::new(
                                    m3.as_pointer()
                                        .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
                                ))
                            );
                            __tmp_105.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let mut __tmp_106 = { (Rc::new(RefCell::new(6)), Rc::new(RefCell::new(7))) };
            let _ = (__tmp_104).clone();
            Map::emplace(m3.as_pointer(), &__tmp_106.0.as_pointer(), || __tmp_106).0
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
        temporary!(__tmp_108: Value<i32 >);
        match ({
            temporary!(__tmp_108 = Rc::new(RefCell::new(9)));
            __tmp_108.as_pointer()
        },)
        {
            (__tmp_107,) => {
                let (__it, __inserted) = Map::emplace(m3.as_pointer(), &key1.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key1.as_pointer().clone()))),
                        Rc::new(RefCell::new((__tmp_107.read()))),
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
        temporary!(__tmp_110: Value<i32 >);
        match ({
            temporary!(__tmp_110 = Rc::new(RefCell::new(9)));
            __tmp_110.as_pointer()
        },)
        {
            (__tmp_109,) => {
                let (__it, __inserted) = Map::emplace(m3.as_pointer(), &key8.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key8.as_pointer().clone()))),
                        Rc::new(RefCell::new((__tmp_109.read()))),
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
    {
        temporary!(__tmp_112: Value<i32 >);
        assert!(
            ((match ({
                temporary!(__tmp_112 = Rc::new(RefCell::new(8)));
                __tmp_112.as_pointer()
            },)
            {
                (__tmp_111,) => {
                    ({ (*m3.borrow_mut()).subscript_move(__tmp_111, || 0_i32) })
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
        temporary!(__tmp_114: Value<i32 >);
        temporary!(__tmp_116: Value<i32 >);
        match (
            {
                temporary!(__tmp_114 = Rc::new(RefCell::new(3)));
                __tmp_114.as_pointer()
            },
            {
                temporary!(__tmp_116 = Rc::new(RefCell::new(4)));
                __tmp_116.as_pointer()
            },
        ) {
            (__tmp_113, __tmp_115) => {
                let (__it, __inserted) =
                    Map::emplace(points.as_pointer(), &key1.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key1.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Point> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Point::constructor_2(
                                    __v.as_pointer(),
                                    (__tmp_113.read()),
                                    (__tmp_115.read()),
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
    {
        temporary!(__tmp_118: Value<i32 >);
        assert!(
            (match ({
                temporary!(__tmp_118 = Rc::new(RefCell::new(1)));
                __tmp_118.as_pointer()
            },)
            {
                (__tmp_117,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_117, || <Point>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.x)
                == 3)
        )
    };
    {
        temporary!(__tmp_120: Value<i32 >);
        assert!(
            (match ({
                temporary!(__tmp_120 = Rc::new(RefCell::new(1)));
                __tmp_120.as_pointer()
            },)
            {
                (__tmp_119,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_119, || <Point>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.y)
                == 4)
        )
    };
    {
        let mut __tmp_121 = {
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
            Map::emplace(points.as_pointer(), &__tmp_121.0.as_pointer(), || __tmp_121);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    {
        temporary!(__tmp_123: Value<i32 >);
        assert!(
            (match ({
                temporary!(__tmp_123 = Rc::new(RefCell::new(8)));
                __tmp_123.as_pointer()
            },)
            {
                (__tmp_122,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_122, || <Point>::default_constructed())
                    })
                }
            }
            .with(|__s| __s.x)
                == 5)
        )
    };
    {
        temporary!(__tmp_125: Value<i32 >);
        assert!(
            (match ({
                temporary!(__tmp_125 = Rc::new(RefCell::new(8)));
                __tmp_125.as_pointer()
            },)
            {
                (__tmp_124,) => {
                    ({
                        (*points.borrow_mut())
                            .subscript_move(__tmp_124, || <Point>::default_constructed())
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
        temporary!(__tmp_126: Value<i16 >);
        (*m.borrow())
            .get(&{
                temporary!(__tmp_126 = Rc::new(RefCell::new((k as i16))));
                __tmp_126.as_pointer()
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
        temporary!(__tmp_128: Value<Ptr< i32 > >);
        {
            match ({
                temporary!(__tmp_128 = Rc::new(RefCell::new((pk2.as_pointer()))));
                __tmp_128.as_pointer()
            },)
            {
                (__tmp_127,) => {
                    ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_127, || 0_i32) })
                }
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    {
        temporary!(__tmp_130: Value<Ptr< i32 > >);
        assert!(
            ((match ({
                temporary!(__tmp_130 = Rc::new(RefCell::new((pk2.as_pointer()))));
                __tmp_130.as_pointer()
            },)
            {
                (__tmp_129,) => {
                    ({ (*ptr_counts.borrow_mut()).subscript_move(__tmp_129, || 0_i32) })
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
            temporary!(__tmp_132: Value<i64 >);
            match ({
                temporary!(__tmp_132 = Rc::new(RefCell::new(1_i64)));
                __tmp_132.as_pointer()
            },)
            {
                (__tmp_131,) => ({ (*t.borrow_mut()).subscript_move(__tmp_131, || 0_i32) }),
            }
            .write(5)
        };
        {
            temporary!(__tmp_134: Value<i64 >);
            {
                match ({
                    temporary!(__tmp_134 = Rc::new(RefCell::new(2_i64)));
                    __tmp_134.as_pointer()
                },)
                {
                    (__tmp_133,) => ({ (*t.borrow_mut()).subscript_move(__tmp_133, || 0_i32) }),
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            temporary!(__tmp_136: Value<i64 >);
            match ({
                temporary!(__tmp_136 = Rc::new(RefCell::new(3_i64)));
                __tmp_136.as_pointer()
            },)
            {
                (__tmp_135,) => ({ (*t.borrow_mut()).subscript_move(__tmp_135, || 0_i32) }),
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r: Ptr<i32> = {
            temporary!(__tmp_138: Value<i64 >);
            match ({
                temporary!(__tmp_138 = Rc::new(RefCell::new(1_i64)));
                __tmp_138.as_pointer()
            },)
            {
                (__tmp_137,) => ({ (*t.borrow_mut()).subscript_move(__tmp_137, || 0_i32) }),
            }
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_140: Value<i64 >);
            (match ({
                temporary!(__tmp_140 = Rc::new(RefCell::new(2_i64)));
                __tmp_140.as_pointer()
            },)
            {
                (__tmp_139,) => ({ (*t.borrow_mut()).subscript_move(__tmp_139, || 0_i32) }),
            })
        };
        p.write(4);
        {
            temporary!(__tmp_142: Value<i64 >);
            ({
                inc_2(
                    match ({
                        temporary!(__tmp_142 = Rc::new(RefCell::new(3_i64)));
                        __tmp_142.as_pointer()
                    },)
                    {
                        (__tmp_141,) => ({ (*t.borrow_mut()).subscript_move(__tmp_141, || 0_i32) }),
                    },
                )
            })
        };
        {
            temporary!(__tmp_144: Value<i64 >);
            temporary!(__tmp_146: Value<i64 >);
            Swappable::swap(
                (match ({
                    temporary!(__tmp_144 = Rc::new(RefCell::new(1_i64)));
                    __tmp_144.as_pointer()
                },)
                {
                    (__tmp_143,) => ({ (*t.borrow_mut()).subscript_move(__tmp_143, || 0_i32) }),
                })
                .bind_lvalue(),
                (match ({
                    temporary!(__tmp_146 = Rc::new(RefCell::new(2_i64)));
                    __tmp_146.as_pointer()
                },)
                {
                    (__tmp_145,) => ({ (*t.borrow_mut()).subscript_move(__tmp_145, || 0_i32) }),
                })
                .bind_lvalue(),
            )
        };
        let mut x: i32 = {
            temporary!(__tmp_148: Value<i64 >);
            temporary!(__tmp_150: Value<i64 >);
            ((match ({
                temporary!(__tmp_148 = Rc::new(RefCell::new(1_i64)));
                __tmp_148.as_pointer()
            },)
            {
                (__tmp_147,) => ({ (*t.borrow_mut()).subscript_move(__tmp_147, || 0_i32) }),
            }
            .read())
                + (match ({
                    temporary!(__tmp_150 = Rc::new(RefCell::new(2_i64)));
                    __tmp_150.as_pointer()
                },)
                {
                    (__tmp_149,) => ({ (*t.borrow_mut()).subscript_move(__tmp_149, || 0_i32) }),
                }
                .read()))
        };
        {
            temporary!(__tmp_152: Value<i64 >);
            temporary!(__tmp_154: Value<i64 >);
            temporary!(__tmp_156: Value<i64 >);
            assert!(
                (((x == 10)
                    && ((match ({
                        temporary!(__tmp_152 = Rc::new(RefCell::new(1_i64)));
                        __tmp_152.as_pointer()
                    },)
                    {
                        (__tmp_151,) => {
                            ({ (*t.borrow_mut()).subscript_move(__tmp_151, || 0_i32) })
                        }
                    }
                    .read())
                        == 4))
                    && ((match ({
                        temporary!(__tmp_154 = Rc::new(RefCell::new(2_i64)));
                        __tmp_154.as_pointer()
                    },)
                    {
                        (__tmp_153,) => {
                            ({ (*t.borrow_mut()).subscript_move(__tmp_153, || 0_i32) })
                        }
                    }
                    .read())
                        == 6))
                    && ((match ({
                        temporary!(__tmp_156 = Rc::new(RefCell::new(3_i64)));
                        __tmp_156.as_pointer()
                    },)
                    {
                        (__tmp_155,) => {
                            ({ (*t.borrow_mut()).subscript_move(__tmp_155, || 0_i32) })
                        }
                    }
                    .read())
                        == 2)
            )
        };
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
