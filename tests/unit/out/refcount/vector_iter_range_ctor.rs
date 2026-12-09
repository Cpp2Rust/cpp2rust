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
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl Degrees {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Reading {
    #[offset(0)]
    pub raw_: i32,
}
impl Reading {
    pub fn to_i64(this: Ptr<Self>) -> i64 {
        return ((this.with(|__s| __s.raw_) as i64) * 10_i64);
    }
}
operators!(
    Reading,
    is_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } == { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } != { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } < { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } > { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } <= { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } >= { ({ Reading::to_i64((__rhs).clone()) }) })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    object!(v1, CxxVector<u32>, |v1| {
        let __tmp_0: Value<Ptr<u32>>;
        let __tmp_1: Value<Ptr<u32>>;
        {
            DefaultConstructible::default_constructor((v1.clone()));
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v1.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v1.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    __tmp_0 = Rc::new(RefCell::new(src.decay()));
                    __tmp_0.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_1 = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
                    __tmp_1.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()) == 1_u32)
            && ((CxxVector::element((v1.as_pointer()).bind_lvalue(), 1_usize).read()) == 2_u32))
            && ((CxxVector::element((v1.as_pointer()).bind_lvalue(), 2_usize).read()) == 3_u32)
    );
    object!(v2, CxxVector<u64>, |v2| {
        let __tmp_2: Value<Ptr<u32>>;
        let __tmp_3: Value<Ptr<u32>>;
        {
            DefaultConstructible::default_constructor((v2.clone()));
            let __pos: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(CxxVector::end((v2.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v2.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    __tmp_2 = Rc::new(RefCell::new(src.decay()));
                    __tmp_2.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_3 = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
                    __tmp_3.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write(((__arg0.read()) as u64));
                },
            );
        }
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), 0_usize).read()) == 1_u64)
            && ((CxxVector::element((v2.as_pointer()).bind_lvalue(), 1_usize).read()) == 2_u64))
            && ((CxxVector::element((v2.as_pointer()).bind_lvalue(), 2_usize).read()) == 3_u64)
    );
    object!(v3, CxxVector<i32>, |v3| {
        let __tmp_4: Value<Ptr<u32>>;
        let __tmp_5: Value<Ptr<u32>>;
        {
            DefaultConstructible::default_constructor((v3.clone()));
            let __pos: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(CxxVector::end((v3.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v3.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    __tmp_4 = Rc::new(RefCell::new(src.decay()));
                    __tmp_4.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_5 = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
                    __tmp_5.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write(((__arg0.read()) as i32));
                },
            );
        }
    });
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v3.as_pointer()).bind_lvalue(), 0_usize).read()) == 1)
            && ((CxxVector::element((v3.as_pointer()).bind_lvalue(), 1_usize).read()) == 2))
            && ((CxxVector::element((v3.as_pointer()).bind_lvalue(), 2_usize).read()) == 3)
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    object!(v4, CxxVector<u32>, |v4| {
        let __tmp_6: Value<Ptr<u32>>;
        let __tmp_7: Value<Ptr<u32>>;
        {
            DefaultConstructible::default_constructor((v4.clone()));
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v4.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v4.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    __tmp_6 = Rc::new(RefCell::new(src1.decay()));
                    __tmp_6.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_7 = Rc::new(RefCell::new(src1.decay().to_end()));
                    __tmp_7.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v4.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v4.as_pointer()).bind_lvalue(), 0_usize).read()) == 1_u32)
            && ((CxxVector::element((v4.as_pointer()).bind_lvalue(), 1_usize).read()) == 2_u32))
            && ((CxxVector::element((v4.as_pointer()).bind_lvalue(), 2_usize).read()) == 3_u32)
    );
    let mut lit_end: Ptr<i8> = Ptr::<i8>::from_string_literal(b"abc").to_end();
    assert!(((((lit_end.offset(-((1) as isize))).read()) as i32) == (('\0' as i8) as i32)));
    assert!(((((lit_end.offset(-((4) as isize))).read()) as i32) == (('a' as i8) as i32)));
    let buf: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::new([10_u8, 20_u8, 30_u8, 40_u8, 50_u8])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    object!(v5, CxxVector<u8>, |v5| {
        let __tmp_8: Value<Ptr<u8>>;
        let __tmp_9: Value<Ptr<u8>>;
        {
            DefaultConstructible::default_constructor((v5.clone()));
            let __pos: Value<RandomAccessIterator<u8>> =
                Rc::new(RefCell::new(CxxVector::end((v5.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v5.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    __tmp_8 = Rc::new(RefCell::new((start).clone()));
                    __tmp_8.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_9 = Rc::new(RefCell::new(start.offset((len) as isize)));
                    __tmp_9.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v5.as_pointer()).bind_lvalue_const()) == 5_usize));
    assert!(
        (((CxxVector::element((v5.as_pointer()).bind_lvalue(), 0_usize).read()) as i32) == 10)
            && (((CxxVector::element((v5.as_pointer()).bind_lvalue(), 4_usize).read()) as i32)
                == 50)
    );
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_10,) => ({ (*m.borrow_mut()).subscript_move(__tmp_10, || 0_i32) }),
    }
    .write(10);
    match (Rc::new(RefCell::new(2)).as_pointer(),) {
        (__tmp_11,) => ({ (*m.borrow_mut()).subscript_move(__tmp_11, || 0_i32) }),
    }
    .write(20);
    match (Rc::new(RefCell::new(3)).as_pointer(),) {
        (__tmp_12,) => ({ (*m.borrow_mut()).subscript_move(__tmp_12, || 0_i32) }),
    }
    .write(30);
    object!(v6, CxxVector<(Value<i32>, Value<i32>)>, |v6| {
        let __tmp_13: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_14: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            DefaultConstructible::default_constructor((v6.clone()));
            let __pos: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(CxxVector::end((v6.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v6.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    (__tmp_13.as_pointer()).write(
                        m.as_pointer()
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
                    );
                    __tmp_13.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    (__tmp_14.as_pointer()).write(
                        m.as_pointer()
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
                    );
                    __tmp_14.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    {
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.0.as_pointer()),
                                ((*__arg0.upgrade().deref()).0.as_pointer(),),
                            );
                            __return.write((__arg0.read()));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.1.as_pointer()),
                                ((*__arg0.upgrade().deref()).1.as_pointer(),),
                            );
                            __return.write((__arg0.read()));
                        };
                    };
                },
            );
        }
    });
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ({
            ((*(*CxxVector::element((v6.as_pointer()).bind_lvalue(), 0_usize)
                .upgrade()
                .deref())
            .0
            .borrow())
                == 1)
                && ((*(*CxxVector::element((v6.as_pointer()).bind_lvalue(), 0_usize)
                    .upgrade()
                    .deref())
                .1
                .borrow())
                    == 10)
        })
    );
    assert!(
        ({
            ((*(*CxxVector::element((v6.as_pointer()).bind_lvalue(), 2_usize)
                .upgrade()
                .deref())
            .0
            .borrow())
                == 3)
                && ((*(*CxxVector::element((v6.as_pointer()).bind_lvalue(), 2_usize)
                    .upgrade()
                    .deref())
                .1
                .borrow())
                    == 30)
        })
    );
    {
        let __tmp_17: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_16: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_15: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_18: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_19: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (v6.as_pointer()).bind_lvalue(),
                ({
                    CopyConstructible::copy_constructor(
                        (__tmp_15.as_pointer()),
                        ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                                Addition::addition(
                                    (__tmp_16.as_pointer()),
                                    ({
                                        (__tmp_17.as_pointer()).write(CxxVector::begin(
                                            (v6.as_pointer()).bind_lvalue(),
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
                    (__tmp_18.as_pointer()).write(
                        m.as_pointer()
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
                    );
                    __tmp_18.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    (__tmp_19.as_pointer()).write(
                        m.as_pointer()
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
                    );
                    __tmp_19.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    {
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.0.as_pointer()),
                                ((*__arg0.upgrade().deref()).0.as_pointer(),),
                            );
                            __return.write((__arg0.read()));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.1.as_pointer()),
                                ((*__arg0.upgrade().deref()).1.as_pointer(),),
                            );
                            __return.write((__arg0.read()));
                        };
                    };
                },
            ));
        }
    };
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == 6_usize));
    assert!(
        ({
            (((*(*CxxVector::element((v6.as_pointer()).bind_lvalue(), 1_usize)
                .upgrade()
                .deref())
            .0
            .borrow())
                == 1)
                && ((*(*CxxVector::element((v6.as_pointer()).bind_lvalue(), 3_usize)
                    .upgrade()
                    .deref())
                .0
                .borrow())
                    == 3))
                && ((*(*CxxVector::element((v6.as_pointer()).bind_lvalue(), 4_usize)
                    .upgrade()
                    .deref())
                .0
                .borrow())
                    == 2)
        })
    );
    let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([4, 5, 6])));
    object!(v7, CxxVector<Degrees>, |v7| {
        let __tmp_20: Value<Ptr<i32>>;
        let __tmp_21: Value<Ptr<i32>>;
        {
            DefaultConstructible::default_constructor((v7.clone()));
            let __pos: Value<RandomAccessIterator<Degrees>> =
                Rc::new(RefCell::new(CxxVector::end((v7.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v7.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    __tmp_20 = Rc::new(RefCell::new(ints.decay()));
                    __tmp_20.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_21 = Rc::new(RefCell::new(ints.decay().offset((3) as isize)));
                    __tmp_21.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    Degrees::constructor_1(__return.clone(), (__arg0.read()));
                },
            );
        }
    });
    assert!(
        (CxxVector::element((v7.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.value) == 5)
    );
    let readings: Value<Box<[Reading]>> = Rc::new(RefCell::new(Box::new([
        Reading { raw_: 4 },
        Reading { raw_: 5 },
    ])));
    object!(v8, CxxVector<i64>, |v8| {
        let __tmp_22: Value<Ptr<Reading>>;
        let __tmp_23: Value<Ptr<Reading>>;
        {
            DefaultConstructible::default_constructor((v8.clone()));
            let __pos: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(CxxVector::end((v8.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v8.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                ({
                    __tmp_22 = Rc::new(RefCell::new(readings.decay()));
                    __tmp_22.as_pointer()
                })
                .bind_parameter_object(),
                ({
                    __tmp_23 = Rc::new(RefCell::new(readings.decay().offset((2) as isize)));
                    __tmp_23.as_pointer()
                })
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write(({ Reading::to_i64((__arg0).clone()) }));
                },
            );
        }
    });
    assert!(
        ((CxxVector::element((v8.as_pointer()).bind_lvalue(), 0_usize).read()) == 40_i64)
            && ((CxxVector::element((v8.as_pointer()).bind_lvalue(), 1_usize).read()) == 50_i64)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
