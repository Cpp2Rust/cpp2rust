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
pub fn exchange_1(x: LvalueRef<CxxVector<i32>>, y: LvalueRef<CxxVector<i32>>) {
    let x = x.as_pointer();
    let y = y.as_pointer();
    Swappable::swap(((x).clone()).bind_lvalue(), ((y).clone()).bind_lvalue());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 0_usize));
    assert!((CxxVector::empty((v1.as_pointer()).bind_lvalue_const())));
    CxxVector::push_back_rvalue(
        (v1.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    assert!((!(CxxVector::empty((v1.as_pointer()).bind_lvalue_const()))));
    CxxVector::pop_back((v1.as_pointer()).bind_lvalue());
    assert!((CxxVector::empty((v1.as_pointer()).bind_lvalue_const())));
    let mut s1: usize = CxxVector::size((v1.as_pointer()).bind_lvalue_const());
    CxxVector::resize((v1.as_pointer()).bind_lvalue(), (100_usize));
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!(
        (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (99_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 0)
    );
    (CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(40);
    (CxxVector::element((v1.as_pointer()).bind_lvalue(), (99_usize)).bind_lvalue())
        .as_pointer()
        .write(50);
    assert!(
        (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 40)
    );
    assert!(
        (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (99_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 50)
    );
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 0_usize));
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    Constructor::constructor(
                        (__tmp_0.as_pointer()),
                        ((temporary!(
                            __tmp_1,
                            (__tmp_1.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
    );
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::constructor(
                        (__tmp_2.as_pointer()),
                        ((temporary!(
                            __tmp_3,
                            (__tmp_3.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(100))).as_pointer()).bind_rvalue(),
            ));
        }
    };
    {
        temporary!(__tmp_4: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4,
                CopyConstructible::copy_constructor(
                    (__tmp_4.as_pointer()),
                    (v2.as_pointer()).bind_lvalue_const()
                )
            );
            copy_0(ParameterObject::bind(__tmp_4.as_pointer()))
        })
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 100)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
    );
    let x: Value<i32> = Rc::new(RefCell::new(7));
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_5,
                    Constructor::constructor(
                        (__tmp_5.as_pointer()),
                        ((temporary!(__tmp_6, {
                            let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                            Addition::addition(
                                (__tmp_6.as_pointer()),
                                (temporary!(
                                    __tmp_7,
                                    (__tmp_7.as_pointer())
                                        .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (x.as_pointer()).bind_lvalue_const(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 4_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 100)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_fill(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_8,
                    Constructor::constructor(
                        (__tmp_8.as_pointer()),
                        ((temporary!(
                            __tmp_9,
                            (__tmp_9.as_pointer())
                                .write(CxxVector::end((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (2_usize),
                ((Rc::new(RefCell::new(9))).as_pointer()).bind_lvalue_const(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 6_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (4_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 9)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (5_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 9)
    );
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_list(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    Constructor::constructor(
                        (__tmp_10.as_pointer()),
                        ((temporary!(__tmp_11, {
                            let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                            Addition::addition(
                                (__tmp_11.as_pointer()),
                                (temporary!(
                                    __tmp_12,
                                    (__tmp_12.as_pointer())
                                        .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(CxxInitializerList::new(
                    ((Rc::new(RefCell::new(Box::<[_]>::from([11, 12, 13])))).decay()),
                    3,
                ))))
                .as_pointer())
                .bind_parameter_object(),
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 9_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 11)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (3_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 12)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (4_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 13)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (5_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (8_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 9)
    );
    object!(src, (CxxVector<i32>), |src| Constructor::constructor(
        (src.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([21, 22,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_13,
                    Constructor::constructor(
                        (__tmp_13.as_pointer()),
                        ((temporary!(
                            __tmp_14,
                            (__tmp_14.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_15,
                    (__tmp_15.as_pointer())
                        .write(CxxVector::begin((src.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_16,
                    (__tmp_16.as_pointer()).write(CxxVector::end((src.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                },
            ));
        }
    };
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 11_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 21)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 22)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 100)
    );
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_17,
                    Constructor::constructor(
                        (__tmp_17.as_pointer()),
                        ((temporary!(
                            __tmp_18,
                            (__tmp_18.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v2.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_19,
                    Constructor::constructor(
                        (__tmp_19.as_pointer()),
                        ((temporary!(
                            __tmp_20,
                            (__tmp_20.as_pointer())
                                .write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::erase(
                            (v2.as_pointer()).bind_lvalue(),
                            (temporary!(
                                __tmp_21,
                                Constructor::constructor(
                                    (__tmp_21.as_pointer()),
                                    ((temporary!(__tmp_22, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                        Addition::addition(
                                            (__tmp_22.as_pointer()),
                                            (temporary!(
                                                __tmp_23,
                                                (__tmp_23.as_pointer()).write(CxxVector::begin(
                                                    (v2.as_pointer()).bind_lvalue()
                                                ))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    }))
                                    .bind_lvalue_const(),)
                                )
                            ))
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
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 100)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
    );
    let mut s2: usize = CxxVector::size((v2.as_pointer()).bind_lvalue_const());
    object!(v3, (CxxVector<i32>), |v3| Constructor::constructor(
        (v3.clone()),
        (
            (100_usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const()
        )
    ));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!(
                    (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .read())
                        == 1)
                );
            }
            i.prefix_inc();
        }
    }
    object!(v4, (CxxVector<Ptr<i32>>), |v4| Constructor::constructor(
        (v4.clone()),
        ((100_usize),)
    ));
    assert!((CxxVector::size((v4.as_pointer()).bind_lvalue_const()) == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((v4.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                assert!(
                    (((CxxVector::element((v4.as_pointer()).bind_lvalue(), (i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .read())
                    .is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v5, (CxxVector<Ptr<i32>>), |v5| Constructor::constructor(
        (v5.clone()),
        ((100_usize),)
    ));
    assert!((CxxVector::size((v5.as_pointer()).bind_lvalue_const()) == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((v5.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                assert!(
                    (((CxxVector::element((v5.as_pointer()).bind_lvalue(), (i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .read())
                    .is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64>), |v6| Constructor::constructor(
        (v6.clone()),
        (
            (s2),
            ((Rc::new(RefCell::new(2_f64))).as_pointer()).bind_lvalue_const()
        )
    ));
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == s2));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!(
                    (((CxxVector::element((v6.as_pointer()).bind_lvalue(), (i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .read())
                        == 2_f64)
                );
            }
            i.prefix_inc();
        }
    }
    object!(v7, (CxxVector<(Value<Ptr<i32>>, Value<i32>)>), |v7| {
        Constructor::constructor((v7.clone()), ((200_usize),))
    });
    assert!((CxxVector::size((v7.as_pointer()).bind_lvalue_const()) == 200_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < 200_u32) {
            'for_body: {
                assert!(
                    (((({
                        (*(CxxVector::element((v7.as_pointer()).bind_lvalue(), (i as usize))
                            .bind_lvalue())
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .0
                        .as_pointer()
                        .bind_lvalue_const()
                    })
                    .as_pointer()
                    .read())
                    .is_null())
                        && ((({
                            (*(CxxVector::element((v7.as_pointer()).bind_lvalue(), (i as usize))
                                .bind_lvalue())
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .1
                            .as_pointer()
                            .bind_lvalue_const()
                        })
                        .as_pointer()
                        .read())
                            == 0))
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = CxxVector::data((v6.as_pointer()).bind_lvalue());
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> = CxxVector::data((v3.as_pointer()).bind_lvalue());
    assert!(((p2.read()) == 1));
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 99)
    );
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    p2.prefix_inc();
    p2.write(98);
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 99)
    );
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 98)
    );
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (200_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (50_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (200_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 200_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    CxxVector::reserve((v3.as_pointer()).bind_lvalue(), (201_usize));
    assert!((CxxVector::capacity((v3.as_pointer()).bind_lvalue_const()) == 201_usize));
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 100_usize));
    assert!(
        (((CxxVector::back((v2.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
    );
    assert!(
        (((CxxVector::back((v3.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
    );
    assert!(
        (((CxxVector::back((v4.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
        .is_null())
    );
    assert!(
        (((CxxVector::back((v5.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
        .is_null())
    );
    assert!(
        (((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 2_f64)
    );
    let ref0: Ptr<f64> =
        (CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue()).as_pointer();
    ref0.write(5_f64);
    assert!(
        (((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 5_f64)
    );
    let mut x0: f64 = ((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
        .as_pointer()
        .read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!(
        (((CxxVector::back((v6.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 5_f64)
    );
    let mut idx: i32 = 0;
    assert!(
        (((CxxVector::at((v6.as_pointer()).bind_lvalue(), (idx as usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2_f64)
    );
    assert!(
        (((CxxVector::at(
            (v6.as_pointer()).bind_lvalue(),
            ((s2).wrapping_sub(1_usize))
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 5_f64)
    );
    let ref1: Ptr<f64> = (CxxVector::at(
        (v6.as_pointer()).bind_lvalue(),
        ((s2).wrapping_sub(1_usize)),
    )
    .bind_lvalue())
    .as_pointer();
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!(
        (((CxxVector::at(
            (v6.as_pointer()).bind_lvalue(),
            ((s2).wrapping_sub(1_usize))
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 6.5_f64)
    );
    let mut x1: f64 = ((CxxVector::at(
        (v6.as_pointer()).bind_lvalue(),
        ((s2).wrapping_sub(1_usize)),
    )
    .bind_lvalue())
    .as_pointer()
    .read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!(
        (((CxxVector::at(
            (v6.as_pointer()).bind_lvalue(),
            ((s2).wrapping_sub(1_usize))
        )
        .bind_lvalue())
        .as_pointer()
        .read())
            == 6.5_f64)
    );
    assert!(
        (((s1).wrapping_add(s2)).wrapping_add(
            (((CxxVector::at((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read()) as usize)
        ) == 103_usize)
    );
    let a: Value<S> = Rc::new(RefCell::new(S { x: 1 }));
    let pa: Value<Ptr<S>> = Rc::new(RefCell::new((a.as_pointer())));
    object!(v8, (CxxVector<Ptr<Ptr<S>>>), |v8| {
        DefaultConstructible::default_constructor((v8.clone()))
    });
    CxxVector::push_back_rvalue(
        (v8.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new((pa.as_pointer())))).as_pointer()).bind_rvalue(),
    );
    assert!(
        ((((CxxVector::element((v8.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
        .read())
        .with(|__s| __s.x)
            == 1)
    );
    let ppa: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
    object!(v9, (CxxVector<Ptr<Ptr<Ptr<S>>>>), |v9| {
        DefaultConstructible::default_constructor((v9.clone()))
    });
    CxxVector::push_back_rvalue(
        (v9.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new((ppa.as_pointer())))).as_pointer()).bind_rvalue(),
    );
    field!(
        ((((CxxVector::element((v9.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
        .read())
        .read()),
        x
    )
    .write(2);
    assert!(({ (*a.borrow()).x } == 2));
    object!(v10, (CxxVector<i32>), |v10| Constructor::constructor(
        (v10.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(v11, (CxxVector<i32>), |v11| Constructor::constructor(
        (v11.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([4,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    Swappable::swap(
        (v10.as_pointer()).bind_lvalue(),
        (v11.as_pointer()).bind_lvalue(),
    );
    assert!(
        ((((CxxVector::size((v10.as_pointer()).bind_lvalue_const()) == 1_usize)
            && (((CxxVector::element((v10.as_pointer()).bind_lvalue(), (0_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 4))
            && (CxxVector::size((v11.as_pointer()).bind_lvalue_const()) == 3_usize))
            && (((CxxVector::element((v11.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3))
    );
    object!(foo, Foo::constructor_1());
    CxxVector::push_back_rvalue(
        (field_ptr!(foo.as_pointer(), a)).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
        ((Rc::new(RefCell::new(6))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
        ((Rc::new(RefCell::new(7))).as_pointer()).bind_rvalue(),
    );
    Swappable::swap(
        (field_ptr!(foo.as_pointer(), a)).bind_lvalue(),
        (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
    );
    assert!(
        (((CxxVector::size((field_ptr!(foo.as_pointer(), a)).bind_lvalue_const()) == 2_usize)
            && (((CxxVector::element(
                (field_ptr!(foo.as_pointer(), a)).bind_lvalue(),
                (1_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .read())
                == 7))
            && (((CxxVector::element(
                (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .read())
                == 5))
    );
    ({
        exchange_1(
            LvalueRef::bind(field_ptr!(foo.as_pointer(), a)),
            LvalueRef::bind(v10.as_pointer()),
        )
    });
    assert!(
        (((CxxVector::size((field_ptr!(foo.as_pointer(), a)).bind_lvalue_const()) == 1_usize)
            && (((CxxVector::element(
                (field_ptr!(foo.as_pointer(), a)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .read())
                == 4))
            && (((CxxVector::element((v10.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 7))
    );
    object!(v12, (CxxVector<i32>), |v12| {
        DefaultConstructible::default_constructor((v12.clone()))
    });
    let moved: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back_rvalue(
        (v12.as_pointer()).bind_lvalue(),
        (moved.as_pointer()).bind_rvalue(),
    );
    assert!(
        ({
            (((CxxVector::element((v12.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 5)
                && ((*moved.borrow()) == 5)
        })
    );
    object!(v13, (CxxVector<Ptr<i32>>), |v13| {
        DefaultConstructible::default_constructor((v13.clone()))
    });
    let moved_ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((moved.as_pointer())));
    CxxVector::push_back_rvalue(
        (v13.as_pointer()).bind_lvalue(),
        (moved_ptr.as_pointer()).bind_rvalue(),
    );
    assert!(
        ({
            (((CxxVector::element((v13.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == (moved.as_pointer()))
                && ({ (*moved_ptr.borrow()).clone() } == { (moved.as_pointer()) })
        })
    );
    object!(v14, (CxxVector<i32>), |v14| Constructor::constructor(
        (v14.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let __rhs = (((CxxVector::at((v14.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .read())
        + ((CxxVector::back((v14.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read()));
    (CxxVector::at((v14.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(__rhs);
    {
        (CxxVector::front((v14.as_pointer()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((((CxxVector::element((v14.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 6)
            && (((CxxVector::at((v14.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3))
    );
    object!(v15, (CxxVector<i32>), |v15| Constructor::constructor(
        (v15.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let front: Ptr<i32> =
        (CxxVector::front((v15.as_pointer()).bind_lvalue()).bind_lvalue()).as_pointer();
    {
        front.with_mut(|__v| *__v = *__v + 1)
    };
    let mut vp: Ptr<CxxVector<i32>> = (v15.as_pointer());
    let __rhs = ((CxxVector::at(((vp).clone()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .read());
    (CxxVector::back(((vp).clone()).bind_lvalue()).bind_lvalue())
        .as_pointer()
        .write(__rhs);
    let mut last: Ptr<i32> =
        ((CxxVector::back(((vp).clone()).bind_lvalue()).bind_lvalue()).as_pointer());
    {
        last.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((((CxxVector::element((v15.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
            && (((CxxVector::element((v15.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3))
    );
    object!(v16, (CxxVector<i32>), |v16| Constructor::constructor(
        (v16.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5, 6, 7, 8,])))).decay()),
            8
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(after_v16, (CxxVector<i32>), |after_v16| {
        Constructor::constructor(
            (after_v16.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([0])))).decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(inserted, (RandomAccessIterator<i32>), |inserted| {
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (inserted.clone()).write(CxxVector::insert_rvalue(
            (v16.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_24,
                Constructor::constructor(
                    (__tmp_24.as_pointer()),
                    ((temporary!(__tmp_25, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_25.as_pointer()),
                            (temporary!(
                                __tmp_26,
                                (__tmp_26.as_pointer())
                                    .write(CxxVector::begin((v16.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(7))).as_pointer()).bind_rvalue(),
        ))
    });
    {
        (Indirection::indirection((inserted.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
    };
    let nine: Value<i32> = Rc::new(RefCell::new(9));
    object!(
        inserted_copy,
        (RandomAccessIterator<i32>),
        |inserted_copy| {
            temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (inserted_copy.clone()).write(CxxVector::insert(
                (v16.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_27,
                    Constructor::constructor(
                        (__tmp_27.as_pointer()),
                        ((temporary!(
                            __tmp_28,
                            (__tmp_28.as_pointer())
                                .write(CxxVector::begin((v16.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (nine.as_pointer()).bind_lvalue_const(),
            ))
        }
    );
    {
        (Indirection::indirection((inserted_copy.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (((((CxxVector::element((v16.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 10)
            && (((CxxVector::element((v16.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 8))
            && (((CxxVector::element((after_v16.as_pointer()).bind_lvalue(), (0_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 0))
    );
    {
        let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
        object!(longs, (CxxVector<i64>), |longs| Constructor::constructor(
            (longs.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([10_i64, 20_i64,])))).decay()),
                2
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        object!(pos, (RandomAccessIterator<i64>), |pos| {
            temporary!(__tmp_31: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (pos.clone()).write(CxxVector::insert_iterators(
                (longs.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_29,
                    Constructor::constructor(
                        (__tmp_29.as_pointer()),
                        ((temporary!(__tmp_30, {
                            let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                            Addition::addition(
                                (__tmp_30.as_pointer()),
                                (temporary!(
                                    __tmp_31,
                                    (__tmp_31.as_pointer()).write(CxxVector::begin(
                                        (longs.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay().offset((3) as isize)))).as_pointer())
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as i64));
                },
            ))
        });
        assert!(
            ((((CxxVector::size((longs.as_pointer()).bind_lvalue_const()) == 5_usize)
                && (((Indirection::indirection((pos.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    == 1_i64))
                && (((CxxVector::element((longs.as_pointer()).bind_lvalue(), (3_usize))
                    .bind_lvalue())
                .as_pointer()
                .read())
                    == 3_i64))
                && (((CxxVector::element((longs.as_pointer()).bind_lvalue(), (4_usize))
                    .bind_lvalue())
                .as_pointer()
                .read())
                    == 20_i64))
        );
        object!(more, (CxxVector<i32>), |more| Constructor::constructor(
            (more.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).decay()),
                2
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        {
            temporary!(__tmp_33: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_32: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i64>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (longs.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_32,
                        Constructor::constructor(
                            (__tmp_32.as_pointer()),
                            ((temporary!(
                                __tmp_33,
                                (__tmp_33.as_pointer())
                                    .write(CxxVector::end((longs.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_34,
                        (__tmp_34.as_pointer())
                            .write(CxxVector::begin((more.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_35,
                        (__tmp_35.as_pointer())
                            .write(CxxVector::end((more.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = __arg0.as_pointer();
                        __return.write(((__arg0.read()) as i64));
                    },
                ));
            }
        };
        assert!(
            ((CxxVector::size((longs.as_pointer()).bind_lvalue_const()) == 7_usize)
                && (((CxxVector::element((longs.as_pointer()).bind_lvalue(), (6_usize))
                    .bind_lvalue())
                .as_pointer()
                .read())
                    == 5_i64))
        );
        object!(doubles, (CxxVector<f64>), |doubles| {
            DefaultConstructible::default_constructor((doubles.clone()))
        });
        {
            temporary!(__tmp_37: Value<RandomAccessIterator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_36: Value<RandomAccessIterator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<f64>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (doubles.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_36,
                        Constructor::constructor(
                            (__tmp_36.as_pointer()),
                            ((temporary!(
                                __tmp_37,
                                (__tmp_37.as_pointer())
                                    .write(CxxVector::begin((doubles.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    ((Rc::new(RefCell::new(ints.decay()))).as_pointer()).bind_parameter_object(),
                    ((Rc::new(RefCell::new(ints.decay().offset((2) as isize)))).as_pointer())
                        .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = __arg0.as_pointer();
                        __return.write(((__arg0.read()) as f64));
                    },
                ));
            }
        };
        assert!(
            ((CxxVector::size((doubles.as_pointer()).bind_lvalue_const()) == 2_usize)
                && (((CxxVector::element((doubles.as_pointer()).bind_lvalue(), (1_usize))
                    .bind_lvalue())
                .as_pointer()
                .read())
                    == 2_f64))
        );
        object!(wrapped, (CxxVector<Wrapped>), |wrapped| {
            DefaultConstructible::default_constructor((wrapped.clone()))
        });
        {
            temporary!(__tmp_39: Value<RandomAccessIterator<Wrapped> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<RandomAccessIterator<Wrapped> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Wrapped>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (wrapped.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_38,
                        Constructor::constructor(
                            (__tmp_38.as_pointer()),
                            ((temporary!(
                                __tmp_39,
                                (__tmp_39.as_pointer())
                                    .write(CxxVector::begin((wrapped.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    ((Rc::new(RefCell::new(ints.decay()))).as_pointer()).bind_parameter_object(),
                    ((Rc::new(RefCell::new(ints.decay().offset((3) as isize)))).as_pointer())
                        .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = __arg0.as_pointer();
                        Wrapped::constructor_1(__return.clone(), (__arg0.read()));
                    },
                ));
            }
        };
        assert!(
            ((CxxVector::size((wrapped.as_pointer()).bind_lvalue_const()) == 3_usize)
                && ((CxxVector::element((wrapped.as_pointer()).bind_lvalue(), (2_usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.v)
                    == 3))
        );
        object!(same, (CxxVector<i32>), |same| Constructor::constructor(
            (same.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([7,])))).decay()),
                1
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        {
            temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_43: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::insert_iterators(
                    (same.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_40,
                        Constructor::constructor(
                            (__tmp_40.as_pointer()),
                            ((temporary!(
                                __tmp_41,
                                (__tmp_41.as_pointer())
                                    .write(CxxVector::begin((same.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_42,
                        (__tmp_42.as_pointer())
                            .write(CxxVector::begin((more.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_43,
                        (__tmp_43.as_pointer())
                            .write(CxxVector::end((more.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = __arg0.as_pointer();
                        __return.write((__arg0.read()));
                    },
                ));
            }
        };
        assert!(
            (((CxxVector::size((same.as_pointer()).bind_lvalue_const()) == 3_usize)
                && (((CxxVector::element((same.as_pointer()).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_pointer()
                .read())
                    == 4))
                && (((CxxVector::element((same.as_pointer()).bind_lvalue(), (2_usize))
                    .bind_lvalue())
                .as_pointer()
                .read())
                    == 7))
        );
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
