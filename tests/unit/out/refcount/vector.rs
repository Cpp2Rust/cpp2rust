extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub x: i32,
}
pub fn copy_0(copy_vector: ParameterObject<CxxVector<i32>>) {
    let copy_vector = copy_vector.as_pointer();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Foo {
    #[offset(0)]
    #[byte_size(24)]
    pub a: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub b: CxxVector<i32>,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, a)));
        DefaultConstructible::default_constructor((field_ptr!(this, b)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Wrapped {
    #[offset(0)]
    pub v: i32,
}
impl Wrapped {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
pub fn exchange_1(x: Ptr<CxxVector<i32>>, y: Ptr<CxxVector<i32>>) {
    Swappable::swap(((x).clone()).bind_lvalue(), ((y).clone()).bind_lvalue());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v1, CxxVector<i32>, |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 0_usize));
    assert!(CxxVector::empty((v1.as_pointer()).bind_lvalue_const()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    assert!(!(CxxVector::empty((v1.as_pointer()).bind_lvalue_const())));
    CxxVector::pop_back((v1.as_pointer()).bind_lvalue());
    assert!(CxxVector::empty((v1.as_pointer()).bind_lvalue_const()));
    let mut s1: usize = CxxVector::size((v1.as_pointer()).bind_lvalue_const());
    CxxVector::resize((v1.as_pointer()).bind_lvalue(), 100_usize);
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!(((CxxVector::element((v1.as_pointer()).bind_lvalue(), 99_usize).read()) == 0));
    CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).write(40);
    CxxVector::element((v1.as_pointer()).bind_lvalue(), 99_usize).write(50);
    assert!(((CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()) == 40));
    assert!(((CxxVector::element((v1.as_pointer()).bind_lvalue(), 99_usize).read()) == 50));
    object!(v2, CxxVector<i32>, |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 0_usize));
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_2.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind_lvalue(),
            (__tmp_3.as_pointer()).bind_rvalue(),
        )
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    {
        let __tmp_5: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_4: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v2.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_4.as_pointer()),
                        ({
                            (__tmp_5.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()));
                            __tmp_5.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_4.as_pointer()
                })
                .bind_parameter_object(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).read()) == 2));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 3));
    {
        let __tmp_7: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_6: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                let __tmp_8: Value<i32> = Rc::new(RefCell::new(100));
                (__v.as_pointer()).write(CxxVector::insert_rvalue(
                    (v2.as_pointer()).bind_lvalue(),
                    ({
                        CopyConstructible::copy_constructor(
                            (__tmp_6.as_pointer()),
                            ({
                                (__tmp_7.as_pointer())
                                    .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()));
                                __tmp_7.as_pointer()
                            })
                            .bind_lvalue_const(),
                        );
                        __tmp_6.as_pointer()
                    })
                    .bind_parameter_object(),
                    (__tmp_8.as_pointer()).bind_rvalue(),
                ))
            });
        }
    };
    ({
        let _copy_vector: Value<CxxVector<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        CopyConstructible::copy_constructor(
            (_copy_vector.as_pointer()),
            (v2.as_pointer()).bind_lvalue_const(),
        );
        copy_0(ParameterObject::bind(_copy_vector.as_pointer()))
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).read()) == 100));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 2));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 2_usize).read()) == 3));
    let x: Value<i32> = Rc::new(RefCell::new(7));
    {
        let __tmp_11: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_10: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_9: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert(
                (v2.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_9.as_pointer()),
                        ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                                Addition::addition(
                                    (__tmp_10.as_pointer()),
                                    ({
                                        (__tmp_11.as_pointer()).write(CxxVector::begin(
                                            (v2.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_11.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_10.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_9.as_pointer()
                })
                .bind_parameter_object(),
                (x.as_pointer()).bind_lvalue_const(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 4_usize));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).read()) == 100));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 7));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 2_usize).read()) == 2));
    {
        let __tmp_13: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_12: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                let __tmp_14: Value<i32> = Rc::new(RefCell::new(9));
                (__v.as_pointer()).write(CxxVector::insert_fill(
                    (v2.as_pointer()).bind_lvalue(),
                    ({
                        CopyConstructible::copy_constructor(
                            (__tmp_12.as_pointer()),
                            ({
                                (__tmp_13.as_pointer())
                                    .write(CxxVector::end((v2.as_pointer()).bind_lvalue()));
                                __tmp_13.as_pointer()
                            })
                            .bind_lvalue_const(),
                        );
                        __tmp_12.as_pointer()
                    })
                    .bind_parameter_object(),
                    2_usize,
                    (__tmp_14.as_pointer()).bind_lvalue_const(),
                ))
            });
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 6_usize));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 4_usize).read()) == 9));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 5_usize).read()) == 9));
    {
        let __tmp_17: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_16: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_15: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_18: Value<CxxInitializerList<i32>>;
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_list(
                (v2.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_15.as_pointer()),
                        ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                Addition::addition(
                                    (__tmp_16.as_pointer()),
                                    ({
                                        (__tmp_17.as_pointer()).write(CxxVector::begin(
                                            (v2.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_17.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_16.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_15.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_18 = Rc::new(RefCell::new(CxxInitializerList::new([11, 12, 13])));
                    __tmp_18.as_pointer()
                })
                .bind_parameter_object(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 9_usize));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 7));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 2_usize).read()) == 11));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 3_usize).read()) == 12));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 4_usize).read()) == 13));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 5_usize).read()) == 2));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 8_usize).read()) == 9));
    object!(src, CxxVector<i32>, |src| {
        let __tmp_19: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (src.clone()),
            (({
                __tmp_19 = Rc::new(RefCell::new(CxxInitializerList::new([21, 22])));
                __tmp_19.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        let __tmp_21: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_20: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_22: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_23: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (v2.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_20.as_pointer()),
                        ({
                            (__tmp_21.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()));
                            __tmp_21.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_20.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    (__tmp_22.as_pointer())
                        .write(CxxVector::begin((src.as_pointer()).bind_lvalue()));
                    __tmp_22.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    (__tmp_23.as_pointer()).write(CxxVector::end((src.as_pointer()).bind_lvalue()));
                    __tmp_23.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write((__arg0.read()));
                },
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 11_usize));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).read()) == 21));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 22));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 2_usize).read()) == 100));
    {
        let __tmp_25: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_24: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v2.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_24.as_pointer()),
                        ({
                            (__tmp_25.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()));
                            __tmp_25.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_24.as_pointer()
                })
                .bind_parameter_object(),
            ));
        }
    };
    {
        let __tmp_27: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_26: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v2.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_26.as_pointer()),
                        ({
                            (__tmp_27.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()));
                            __tmp_27.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_26.as_pointer()
                })
                .bind_parameter_object(),
            ));
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    let __tmp_30: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let __tmp_29: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let __tmp_28: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::erase(
                            (v2.as_pointer()).bind_lvalue(),
                            ({
                                CopyConstructible::copy_constructor(
                                    (__tmp_28.as_pointer()),
                                    ({
                                        {
                                            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                                            Addition::addition(
                                                (__tmp_29.as_pointer()),
                                                ({
                                                    (__tmp_30.as_pointer()).write(
                                                        CxxVector::begin(
                                                            (v2.as_pointer()).bind_lvalue(),
                                                        ),
                                                    );
                                                    __tmp_30.as_pointer()
                                                })
                                                .bind_lvalue_const(),
                                                __n.as_pointer().bind_lvalue_const(),
                                            )
                                        };
                                        __tmp_29.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                );
                                __tmp_28.as_pointer()
                            })
                            .bind_parameter_object(),
                        ));
                    }
                };
            }
            i.prefix_inc();
        }
    }
    CxxVector::pop_back((v2.as_pointer()).bind_lvalue());
    CxxVector::pop_back((v2.as_pointer()).bind_lvalue());
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).read()) == 100));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 2));
    assert!(((CxxVector::element((v2.as_pointer()).bind_lvalue(), 2_usize).read()) == 3));
    let mut s2: usize = CxxVector::size((v2.as_pointer()).bind_lvalue_const());
    object!(v3, CxxVector<i32>, |v3| Constructor::constructor(
        (v3.clone()),
        (
            100_usize,
            (Rc::new(RefCell::new(1)).as_pointer()).bind_lvalue_const()
        )
    ));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!(
                    ((CxxVector::element((v3.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == 1)
                );
            }
            i.prefix_inc();
        }
    }
    object!(v4, CxxVector<Ptr<i32>>, |v4| Constructor::constructor(
        (v4.clone()),
        (100_usize,)
    ));
    assert!((CxxVector::size((v4.as_pointer()).bind_lvalue_const()) == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((v4.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                assert!(
                    (CxxVector::element((v4.as_pointer()).bind_lvalue(), (i as usize)).read())
                        .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    object!(v5, CxxVector<Ptr<i32>>, |v5| Constructor::constructor(
        (v5.clone()),
        (100_usize,)
    ));
    assert!((CxxVector::size((v5.as_pointer()).bind_lvalue_const()) == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((v5.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                assert!(
                    (CxxVector::element((v5.as_pointer()).bind_lvalue(), (i as usize)).read())
                        .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, CxxVector<f64>, |v6| Constructor::constructor(
        (v6.clone()),
        (
            s2,
            (Rc::new(RefCell::new(2_f64)).as_pointer()).bind_lvalue_const()
        )
    ));
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == s2));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!(
                    ((CxxVector::element((v6.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == 2_f64)
                );
            }
            i.prefix_inc();
        }
    }
    object!(v7, CxxVector<(Value<Ptr<i32>>, Value<i32>)>, |v7| {
        Constructor::constructor((v7.clone()), (200_usize,))
    });
    assert!((CxxVector::size((v7.as_pointer()).bind_lvalue_const()) == 200_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < 200_u32) {
            'for_body: {
                assert!(
                    ({
                        ((*(*CxxVector::element((v7.as_pointer()).bind_lvalue(), (i as usize))
                            .upgrade()
                            .deref())
                        .0
                        .borrow())
                        .is_null())
                            && ((*(*CxxVector::element(
                                (v7.as_pointer()).bind_lvalue(),
                                (i as usize),
                            )
                            .upgrade()
                            .deref())
                            .1
                            .borrow())
                                == 0)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = CxxVector::data((v6.as_pointer()).bind_lvalue());
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> = CxxVector::data((v3.as_pointer()).bind_lvalue());
    assert!(((p2.read()) == 1));
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 0_usize).read()) == 1));
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 1_usize).read()) == 1));
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 0_usize).read()) == 99));
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 1_usize).read()) == 1));
    p2.prefix_inc();
    p2.write(98);
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 0_usize).read()) == 99));
    assert!(((CxxVector::element((v3.as_pointer()).bind_lvalue(), 1_usize).read()) == 98));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), 200_usize);
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), 50_usize);
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), 200_usize);
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), 201_usize);
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 201_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!(((CxxVector::back((v2.as_pointer()).bind_lvalue()).read()) == 3));
    assert!(((CxxVector::back((v3.as_pointer()).bind_lvalue()).read()) == 1));
    assert!((CxxVector::back((v4.as_pointer()).bind_lvalue()).read()).is_null());
    assert!((CxxVector::back((v5.as_pointer()).bind_lvalue()).read()).is_null());
    assert!(((CxxVector::back((v6.as_pointer()).bind_lvalue()).read()) == 2_f64));
    let ref0: Ptr<f64> = CxxVector::back((v6.as_pointer()).bind_lvalue());
    ref0.write(5_f64);
    assert!(((CxxVector::back((v6.as_pointer()).bind_lvalue()).read()) == 5_f64));
    let mut x0: f64 = (CxxVector::back((v6.as_pointer()).bind_lvalue()).read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!(((CxxVector::back((v6.as_pointer()).bind_lvalue()).read()) == 5_f64));
    let mut idx: i32 = 0;
    assert!(((CxxVector::at((v6.as_pointer()).bind_lvalue(), (idx as usize)).read()) == 2_f64));
    assert!(
        ((CxxVector::at((v6.as_pointer()).bind_lvalue(), (s2).wrapping_sub(1_usize)).read())
            == 5_f64)
    );
    let ref1: Ptr<f64> = CxxVector::at((v6.as_pointer()).bind_lvalue(), (s2).wrapping_sub(1_usize));
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!(
        ((CxxVector::at((v6.as_pointer()).bind_lvalue(), (s2).wrapping_sub(1_usize)).read())
            == 6.5_f64)
    );
    let mut x1: f64 =
        (CxxVector::at((v6.as_pointer()).bind_lvalue(), (s2).wrapping_sub(1_usize)).read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!(
        ((CxxVector::at((v6.as_pointer()).bind_lvalue(), (s2).wrapping_sub(1_usize)).read())
            == 6.5_f64)
    );
    assert!(
        (((s1).wrapping_add(s2)).wrapping_add(
            ((CxxVector::at((v2.as_pointer()).bind_lvalue(), 0_usize).read()) as usize)
        ) == 103_usize)
    );
    let a: Value<S> = Rc::new(RefCell::new(S { x: 1 }));
    let pa: Value<Ptr<S>> = Rc::new(RefCell::new((a.as_pointer())));
    object!(v8, CxxVector<Ptr<Ptr<S>>>, |v8| {
        DefaultConstructible::default_constructor((v8.clone()))
    });
    ({
        let __tmp_31: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
        CxxVector::push_back_rvalue(
            (v8.as_pointer()).bind_lvalue(),
            (__tmp_31.as_pointer()).bind_rvalue(),
        )
    });
    assert!(
        (((CxxVector::element((v8.as_pointer()).bind_lvalue(), 0_usize).read()).read())
            .with(|__s| __s.x)
            == 1)
    );
    let ppa: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
    object!(v9, CxxVector<Ptr<Ptr<Ptr<S>>>>, |v9| {
        DefaultConstructible::default_constructor((v9.clone()))
    });
    ({
        let __tmp_32: Value<Ptr<Ptr<Ptr<S>>>> = Rc::new(RefCell::new((ppa.as_pointer())));
        CxxVector::push_back_rvalue(
            (v9.as_pointer()).bind_lvalue(),
            (__tmp_32.as_pointer()).bind_rvalue(),
        )
    });
    field!(
        (((CxxVector::element((v9.as_pointer()).bind_lvalue(), 0_usize).read()).read()).read()),
        x
    )
    .write(2);
    assert!(({ (*a.borrow()).x } == 2));
    object!(v10, CxxVector<i32>, |v10| {
        let __tmp_33: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (v10.clone()),
            (({
                __tmp_33 = Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3])));
                __tmp_33.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(v11, CxxVector<i32>, |v11| {
        let __tmp_34: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (v11.clone()),
            (({
                __tmp_34 = Rc::new(RefCell::new(CxxInitializerList::new([4])));
                __tmp_34.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    Swappable::swap(
        (v10.as_pointer()).bind_lvalue(),
        (v11.as_pointer()).bind_lvalue(),
    );
    assert!(
        (((CxxVector::size((v10.as_pointer()).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((v10.as_pointer()).bind_lvalue(), 0_usize).read()) == 4))
            && (CxxVector::size((v11.as_pointer()).bind_lvalue_const()) == 3_usize))
            && ((CxxVector::element((v11.as_pointer()).bind_lvalue(), 2_usize).read()) == 3)
    );
    object!(foo, Foo::constructor_1());
    ({
        let __tmp_35: Value<i32> = Rc::new(RefCell::new(5));
        CxxVector::push_back_rvalue(
            (field_ptr!(foo.as_pointer(), a)).bind_lvalue(),
            (__tmp_35.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_36: Value<i32> = Rc::new(RefCell::new(6));
        CxxVector::push_back_rvalue(
            (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
            (__tmp_36.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_37: Value<i32> = Rc::new(RefCell::new(7));
        CxxVector::push_back_rvalue(
            (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
            (__tmp_37.as_pointer()).bind_rvalue(),
        )
    });
    Swappable::swap(
        (field_ptr!(foo.as_pointer(), a)).bind_lvalue(),
        (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
    );
    assert!(
        ((CxxVector::size((field_ptr!(foo.as_pointer(), a)).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((field_ptr!(foo.as_pointer(), a)).bind_lvalue(), 1_usize)
                .read())
                == 7))
            && ((CxxVector::element((field_ptr!(foo.as_pointer(), b)).bind_lvalue(), 0_usize)
                .read())
                == 5)
    );
    ({ exchange_1(field_ptr!(foo.as_pointer(), a), v10.as_pointer()) });
    assert!(
        ((CxxVector::size((field_ptr!(foo.as_pointer(), a)).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((field_ptr!(foo.as_pointer(), a)).bind_lvalue(), 0_usize)
                .read())
                == 4))
            && ((CxxVector::element((v10.as_pointer()).bind_lvalue(), 1_usize).read()) == 7)
    );
    object!(v12, CxxVector<i32>, |v12| {
        DefaultConstructible::default_constructor((v12.clone()))
    });
    let moved: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back_rvalue(
        (v12.as_pointer()).bind_lvalue(),
        (moved.as_pointer()).bind_rvalue(),
    );
    assert!(
        ({
            ((CxxVector::element((v12.as_pointer()).bind_lvalue(), 0_usize).read()) == 5)
                && ((*moved.borrow()) == 5)
        })
    );
    object!(v13, CxxVector<Ptr<i32>>, |v13| {
        DefaultConstructible::default_constructor((v13.clone()))
    });
    let moved_ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((moved.as_pointer())));
    CxxVector::push_back_rvalue(
        (v13.as_pointer()).bind_lvalue(),
        (moved_ptr.as_pointer()).bind_rvalue(),
    );
    assert!(
        ({
            ((CxxVector::element((v13.as_pointer()).bind_lvalue(), 0_usize).read())
                == (moved.as_pointer()))
                && ({ (*moved_ptr.borrow()).clone() } == { (moved.as_pointer()) })
        })
    );
    object!(v14, CxxVector<i32>, |v14| {
        let __tmp_38: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (v14.clone()),
            (({
                __tmp_38 = Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3])));
                __tmp_38.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let __rhs = ((CxxVector::at((v14.as_pointer()).bind_lvalue(), 1_usize).read())
        + (CxxVector::back((v14.as_pointer()).bind_lvalue()).read()));
    CxxVector::at((v14.as_pointer()).bind_lvalue(), 0_usize).write(__rhs);
    {
        CxxVector::front((v14.as_pointer()).bind_lvalue()).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((CxxVector::element((v14.as_pointer()).bind_lvalue(), 0_usize).read()) == 6)
            && ((CxxVector::at((v14.as_pointer()).bind_lvalue(), 2_usize).read()) == 3)
    );
    object!(v15, CxxVector<i32>, |v15| {
        let __tmp_39: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (v15.clone()),
            (({
                __tmp_39 = Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3])));
                __tmp_39.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let front: Ptr<i32> = CxxVector::front((v15.as_pointer()).bind_lvalue());
    {
        front.with_mut(|__v| *__v = *__v + 1)
    };
    let mut vp: Ptr<CxxVector<i32>> = (v15.as_pointer());
    let __rhs = (CxxVector::at(((vp).clone()).bind_lvalue(), 0_usize).read());
    CxxVector::back(((vp).clone()).bind_lvalue()).write(__rhs);
    let mut last: Ptr<i32> = (CxxVector::back(((vp).clone()).bind_lvalue()));
    {
        last.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((CxxVector::element((v15.as_pointer()).bind_lvalue(), 0_usize).read()) == 2)
            && ((CxxVector::element((v15.as_pointer()).bind_lvalue(), 2_usize).read()) == 3)
    );
    object!(v16, CxxVector<i32>, |v16| {
        let __tmp_40: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (v16.clone()),
            (({
                __tmp_40 = Rc::new(RefCell::new(CxxInitializerList::new([
                    1, 2, 3, 4, 5, 6, 7, 8,
                ])));
                __tmp_40.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(after_v16, CxxVector<i32>, |after_v16| {
        let __tmp_41: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (after_v16.clone()),
            (({
                __tmp_41 = Rc::new(RefCell::new(CxxInitializerList::new([0])));
                __tmp_41.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(inserted, RandomAccessIterator<i32>, |inserted| {
        let __tmp_44: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_43: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_42: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            let __tmp_45: Value<i32> = Rc::new(RefCell::new(7));
            (inserted.clone()).write(CxxVector::insert_rvalue(
                (v16.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_42.as_pointer()),
                        ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                                Addition::addition(
                                    (__tmp_43.as_pointer()),
                                    ({
                                        (__tmp_44.as_pointer()).write(CxxVector::begin(
                                            (v16.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_44.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_43.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_42.as_pointer()
                })
                .bind_parameter_object(),
                (__tmp_45.as_pointer()).bind_rvalue(),
            ))
        })
    });
    {
        Indirection::indirection((inserted.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
    };
    let nine: Value<i32> = Rc::new(RefCell::new(9));
    object!(inserted_copy, RandomAccessIterator<i32>, |inserted_copy| {
        let __tmp_47: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_46: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (inserted_copy.clone()).write(CxxVector::insert(
            (v16.as_pointer()).bind_lvalue(),
            ({
                CopyConstructible::copy_constructor(
                    (__tmp_46.as_pointer()),
                    ({
                        (__tmp_47.as_pointer())
                            .write(CxxVector::begin((v16.as_pointer()).bind_lvalue()));
                        __tmp_47.as_pointer()
                    })
                    .bind_lvalue_const(),
                );
                __tmp_46.as_pointer()
            })
            .bind_parameter_object(),
            (nine.as_pointer()).bind_lvalue_const(),
        ))
    });
    {
        Indirection::indirection((inserted_copy.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (((CxxVector::element((v16.as_pointer()).bind_lvalue(), 0_usize).read()) == 10)
            && ((CxxVector::element((v16.as_pointer()).bind_lvalue(), 2_usize).read()) == 8))
            && ((CxxVector::element((after_v16.as_pointer()).bind_lvalue(), 0_usize).read()) == 0)
    );
    {
        let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
        object!(longs, CxxVector<i64>, |longs| {
            let __tmp_48: Value<CxxInitializerList<i64>>;
            Constructor::constructor(
                (longs.clone()),
                (({
                    __tmp_48 = Rc::new(RefCell::new(CxxInitializerList::new([10_i64, 20_i64])));
                    __tmp_48.as_pointer()
                })
                .bind_parameter_object(),),
            )
        });
        object!(pos, RandomAccessIterator<i64>, |pos| {
            let __tmp_51: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_50: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_49: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_52: Value<Ptr<i32>>;
            let __tmp_53: Value<Ptr<i32>>;
            (pos.clone()).write(CxxVector::insert_iterators(
                (longs.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_49.as_pointer()),
                        ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                                Addition::addition(
                                    (__tmp_50.as_pointer()),
                                    ({
                                        (__tmp_51.as_pointer()).write(CxxVector::begin(
                                            (longs.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_51.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_50.as_pointer()
                        })
                        .bind_lvalue_const(),
                    );
                    __tmp_49.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_52 = Rc::new(RefCell::new(ints.decay()));
                    __tmp_52.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_53 = Rc::new(RefCell::new(ints.decay().offset((3) as isize)));
                    __tmp_53.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write(((__arg0.read()) as i64));
                },
            ))
        });
        assert!(
            (((CxxVector::size((longs.as_pointer()).bind_lvalue_const()) == 5_usize)
                && ((Indirection::indirection((pos.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .read())
                    == 1_i64))
                && ((CxxVector::element((longs.as_pointer()).bind_lvalue(), 3_usize).read())
                    == 3_i64))
                && ((CxxVector::element((longs.as_pointer()).bind_lvalue(), 4_usize).read())
                    == 20_i64)
        );
        object!(more, CxxVector<i32>, |more| {
            let __tmp_54: Value<CxxInitializerList<i32>>;
            Constructor::constructor(
                (more.clone()),
                (({
                    __tmp_54 = Rc::new(RefCell::new(CxxInitializerList::new([4, 5])));
                    __tmp_54.as_pointer()
                })
                .bind_parameter_object(),),
            )
        });
        {
            let __tmp_56: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_55: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_57: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_58: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __v: Value<RandomAccessIterator<i64>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (longs.as_pointer()).bind_lvalue(),
                    ({
                        CopyConstructible::copy_constructor(
                            (__tmp_55.as_pointer()),
                            ({
                                (__tmp_56.as_pointer())
                                    .write(CxxVector::end((longs.as_pointer()).bind_lvalue()));
                                __tmp_56.as_pointer()
                            })
                            .bind_lvalue_const(),
                        );
                        __tmp_55.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        (__tmp_57.as_pointer())
                            .write(CxxVector::begin((more.as_pointer()).bind_lvalue()));
                        __tmp_57.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        (__tmp_58.as_pointer())
                            .write(CxxVector::end((more.as_pointer()).bind_lvalue()));
                        __tmp_58.as_pointer()
                    })
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        __return.write(((__arg0.read()) as i64));
                    },
                ));
            }
        };
        assert!(
            (CxxVector::size((longs.as_pointer()).bind_lvalue_const()) == 7_usize)
                && ((CxxVector::element((longs.as_pointer()).bind_lvalue(), 6_usize).read())
                    == 5_i64)
        );
        object!(doubles, CxxVector<f64>, |doubles| {
            DefaultConstructible::default_constructor((doubles.clone()))
        });
        {
            let __tmp_60: Value<RandomAccessIterator<f64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_59: Value<RandomAccessIterator<f64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_61: Value<Ptr<i32>>;
            let __tmp_62: Value<Ptr<i32>>;
            {
                let __v: Value<RandomAccessIterator<f64>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (doubles.as_pointer()).bind_lvalue(),
                    ({
                        CopyConstructible::copy_constructor(
                            (__tmp_59.as_pointer()),
                            ({
                                (__tmp_60.as_pointer())
                                    .write(CxxVector::begin((doubles.as_pointer()).bind_lvalue()));
                                __tmp_60.as_pointer()
                            })
                            .bind_lvalue_const(),
                        );
                        __tmp_59.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        __tmp_61 = Rc::new(RefCell::new(ints.decay()));
                        __tmp_61.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        __tmp_62 = Rc::new(RefCell::new(ints.decay().offset((2) as isize)));
                        __tmp_62.as_pointer()
                    })
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        __return.write(((__arg0.read()) as f64));
                    },
                ));
            }
        };
        assert!(
            (CxxVector::size((doubles.as_pointer()).bind_lvalue_const()) == 2_usize)
                && ((CxxVector::element((doubles.as_pointer()).bind_lvalue(), 1_usize).read())
                    == 2_f64)
        );
        object!(wrapped, CxxVector<Wrapped>, |wrapped| {
            DefaultConstructible::default_constructor((wrapped.clone()))
        });
        {
            let __tmp_64: Value<RandomAccessIterator<Wrapped>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_63: Value<RandomAccessIterator<Wrapped>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_65: Value<Ptr<i32>>;
            let __tmp_66: Value<Ptr<i32>>;
            {
                let __v: Value<RandomAccessIterator<Wrapped>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (wrapped.as_pointer()).bind_lvalue(),
                    ({
                        CopyConstructible::copy_constructor(
                            (__tmp_63.as_pointer()),
                            ({
                                (__tmp_64.as_pointer())
                                    .write(CxxVector::begin((wrapped.as_pointer()).bind_lvalue()));
                                __tmp_64.as_pointer()
                            })
                            .bind_lvalue_const(),
                        );
                        __tmp_63.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        __tmp_65 = Rc::new(RefCell::new(ints.decay()));
                        __tmp_65.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        __tmp_66 = Rc::new(RefCell::new(ints.decay().offset((3) as isize)));
                        __tmp_66.as_pointer()
                    })
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        Wrapped::constructor_1(__return.clone(), (__arg0.read()));
                    },
                ));
            }
        };
        assert!(
            (CxxVector::size((wrapped.as_pointer()).bind_lvalue_const()) == 3_usize)
                && (CxxVector::element((wrapped.as_pointer()).bind_lvalue(), 2_usize)
                    .with(|__s| __s.v)
                    == 3)
        );
        object!(same, CxxVector<i32>, |same| {
            let __tmp_67: Value<CxxInitializerList<i32>>;
            Constructor::constructor(
                (same.clone()),
                (({
                    __tmp_67 = Rc::new(RefCell::new(CxxInitializerList::new([7])));
                    __tmp_67.as_pointer()
                })
                .bind_parameter_object(),),
            )
        });
        {
            let __tmp_69: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_68: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_70: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_71: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (same.as_pointer()).bind_lvalue(),
                    ({
                        CopyConstructible::copy_constructor(
                            (__tmp_68.as_pointer()),
                            ({
                                (__tmp_69.as_pointer())
                                    .write(CxxVector::begin((same.as_pointer()).bind_lvalue()));
                                __tmp_69.as_pointer()
                            })
                            .bind_lvalue_const(),
                        );
                        __tmp_68.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        (__tmp_70.as_pointer())
                            .write(CxxVector::begin((more.as_pointer()).bind_lvalue()));
                        __tmp_70.as_pointer()
                    })
                    .bind_parameter_object(),
                    ({
                        (__tmp_71.as_pointer())
                            .write(CxxVector::end((more.as_pointer()).bind_lvalue()));
                        __tmp_71.as_pointer()
                    })
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        __return.write((__arg0.read()));
                    },
                ));
            }
        };
        assert!(
            ((CxxVector::size((same.as_pointer()).bind_lvalue_const()) == 3_usize)
                && ((CxxVector::element((same.as_pointer()).bind_lvalue(), 0_usize).read()) == 4))
                && ((CxxVector::element((same.as_pointer()).bind_lvalue(), 2_usize).read()) == 7)
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
