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
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.raw_) as i64) * 10_i64);
    }
}
operators!(
    Reading,
    is_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64(LvalueRef::bind((__lhs).clone())) }) } == {
            ({ Reading::to_i64(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64(LvalueRef::bind((__lhs).clone())) }) } != {
            ({ Reading::to_i64(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ Reading::to_i64(LvalueRef::bind((__lhs).clone())) }) } < {
            ({ Reading::to_i64(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ Reading::to_i64(LvalueRef::bind((__lhs).clone())) }) } > {
            ({ Reading::to_i64(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64(LvalueRef::bind((__lhs).clone())) }) } <= {
            ({ Reading::to_i64(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64(LvalueRef::bind((__lhs).clone())) }) } >= {
            ({ Reading::to_i64(LvalueRef::bind((__rhs).clone())) })
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Counter >)]
#[constructor(constructor_2, LvalueRef<Const<Counter >>)]
#[byte_size(8)]
pub struct Observer {
    #[offset(0)]
    pub seen: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Observer {
    pub fn constructor_1(this: Ptr<Self>, c: LvalueRef<Counter>) {
        let c = c.as_pointer();
        field!(this, seen).write(field!(c, hits).with_mut(|__v| __v.postfix_inc()));
        field!(this, mutated).write(true);
    }
    pub fn constructor_2(this: Ptr<Self>, c: LvalueRef<Const<Counter>>) {
        let c = c.as_pointer();
        field!(this, seen).write(c.with(|__s| __s.hits));
        field!(this, mutated).write(false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable)]
#[byte_size(8)]
pub struct Entry {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Entry {
    pub fn constructor_1(this: Ptr<Self>, e: LvalueRef<(Value<i32>, Value<i32>)>) {
        let e = e.as_pointer();
        field!(this, key).write(
            (({ (*e.upgrade().deref()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read()),
        );
        field!(this, mutated).write(true);
        ({ (*e.upgrade().deref()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with_mut(|__v| __v.postfix_inc());
    }
    pub fn constructor_2(this: Ptr<Self>, e: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let e = e.as_pointer();
        field!(this, key).write(
            (({ (*e.upgrade().deref()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read()),
        );
        field!(this, mutated).write(false);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(v1, (CxxVector<u32>), |v1| {
        temporary!(__tmp_0: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v1.clone()));
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v1.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v1.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_0 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_1 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_u32)
            && (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 2_u32))
            && (((CxxVector::element((v1.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3_u32))
    );
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_2: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v2.clone()));
            let __pos: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(CxxVector::end((v2.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v2.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_2 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_3 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as u64));
                },
            );
        }
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_u64)
            && (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 2_u64))
            && (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3_u64))
    );
    object!(v3, (CxxVector<i32>), |v3| {
        temporary!(__tmp_4: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v3.clone()));
            let __pos: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(CxxVector::end((v3.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v3.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_4 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_5 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as i32));
                },
            );
        }
    });
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1)
            && (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 2))
            && (((CxxVector::element((v3.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3))
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(v4, (CxxVector<u32>), |v4| {
        temporary!(__tmp_6: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v4.clone()));
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v4.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v4.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_6 = Rc::new(RefCell::new(src1.decay())))).bind_parameter_object(),
                (temporary!(__tmp_7 = Rc::new(RefCell::new((src1.decay()).to_end()))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v4.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((((CxxVector::element((v4.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_u32)
            && (((CxxVector::element((v4.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 2_u32))
            && (((CxxVector::element((v4.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3_u32))
    );
    let mut lit_end: Ptr<i8> = (Ptr::<i8>::from_string_literal(b"abc")).to_end();
    assert!(((((lit_end.offset(-((1) as isize))).read()) as i32) == (('\0' as i8) as i32)));
    assert!(((((lit_end.offset(-((4) as isize))).read()) as i32) == (('a' as i8) as i32)));
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        10_u8, 20_u8, 30_u8, 40_u8, 50_u8,
    ])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    object!(v5, (CxxVector<u8>), |v5| {
        temporary!(__tmp_8: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v5.clone()));
            let __pos: Value<RandomAccessIterator<u8>> =
                Rc::new(RefCell::new(CxxVector::end((v5.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v5.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_8 = Rc::new(RefCell::new((start).clone()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_9 = Rc::new(RefCell::new(start.offset((len) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v5.as_pointer()).bind_lvalue_const()) == 5_usize));
    assert!(
        (((((CxxVector::element((v5.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read()) as i32)
            == 10)
            && ((((CxxVector::element((v5.as_pointer()).bind_lvalue(), (4_usize)).bind_lvalue())
                .as_pointer()
                .read()) as i32)
                == 50))
    );
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_11 = Rc::new(RefCell::new(1))),) {
            (__tmp_10,) => {
                ({
                    (*m.borrow_mut())
                        .subscript_move((__tmp_10), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(10)
    };
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_13 = Rc::new(RefCell::new(2))),) {
            (__tmp_12,) => {
                ({
                    (*m.borrow_mut())
                        .subscript_move((__tmp_12), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(20)
    };
    {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_15 = Rc::new(RefCell::new(3))),) {
            (__tmp_14,) => {
                ({
                    (*m.borrow_mut())
                        .subscript_move((__tmp_14), || 0_i32)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(30)
    };
    object!(v6, (CxxVector<(Value<i32>, Value<i32>)>), |v6| {
        temporary!(__tmp_16: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v6.clone()));
            let __pos: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(CxxVector::end((v6.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v6.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_16,
                    (__tmp_16.as_pointer()).write(
                        (m.as_pointer())
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin())
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_17,
                    (__tmp_17.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
                    )
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    {
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.0.as_pointer()),
                                ((*__arg0.upgrade().deref())
                                    .0
                                    .as_pointer()
                                    .bind_lvalue_const(),),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __return.write((__arg0.read()));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.1.as_pointer()),
                                ((*__arg0.upgrade().deref())
                                    .1
                                    .as_pointer()
                                    .bind_lvalue_const(),),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __return.write((__arg0.read()));
                        };
                    };
                },
            );
        }
    });
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((({
            (*(CxxVector::element((v6.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .upgrade()
                .deref())
            .0
            .as_pointer()
            .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 1)
            && ((({
                (*(CxxVector::element((v6.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 10))
    );
    assert!(
        (((({
            (*(CxxVector::element((v6.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .upgrade()
                .deref())
            .0
            .as_pointer()
            .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 3)
            && ((({
                (*(CxxVector::element((v6.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 30))
    );
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (v6.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_18,
                    Constructor::constructor(
                        (__tmp_18.as_pointer()),
                        ((temporary!(__tmp_19, {
                            let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                            Addition::addition(
                                (__tmp_19.as_pointer()),
                                (temporary!(
                                    __tmp_20,
                                    (__tmp_20.as_pointer())
                                        .write(CxxVector::begin((v6.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_21,
                    (__tmp_21.as_pointer()).write(
                        (m.as_pointer())
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin())
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_22,
                    (__tmp_22.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
                    )
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    {
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.0.as_pointer()),
                                ((*__arg0.upgrade().deref())
                                    .0
                                    .as_pointer()
                                    .bind_lvalue_const(),),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __return.write((__arg0.read()));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                (__return.clone()).with(|__p| __p.1.as_pointer()),
                                ((*__arg0.upgrade().deref())
                                    .1
                                    .as_pointer()
                                    .bind_lvalue_const(),),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __return.write((__arg0.read()));
                        };
                    };
                },
            ));
        }
    };
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == 6_usize));
    assert!(
        ((((({
            (*(CxxVector::element((v6.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .upgrade()
                .deref())
            .0
            .as_pointer()
            .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 1)
            && ((({
                (*(CxxVector::element((v6.as_pointer()).bind_lvalue(), (3_usize)).bind_lvalue())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .0
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 3))
            && ((({
                (*(CxxVector::element((v6.as_pointer()).bind_lvalue(), (4_usize)).bind_lvalue())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .0
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 2))
    );
    let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
    object!(v7, (CxxVector<Degrees>), |v7| {
        temporary!(__tmp_23: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v7.clone()));
            let __pos: Value<RandomAccessIterator<Degrees>> =
                Rc::new(RefCell::new(CxxVector::end((v7.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v7.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_23 = Rc::new(RefCell::new(ints.decay()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_24 = Rc::new(RefCell::new(ints.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    Degrees::constructor_1(__return.clone(), (__arg0.read()));
                },
            );
        }
    });
    assert!(
        ((CxxVector::element((v7.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.value)
            == 5)
    );
    let readings: Value<Box<[Reading]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Reading { raw_: 4 },
        Reading { raw_: 5 },
    ])));
    object!(v8, (CxxVector<i64>), |v8| {
        temporary!(__tmp_25: Value<Ptr< Reading > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<Ptr< Reading > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v8.clone()));
            let __pos: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(CxxVector::end((v8.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v8.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_25 = Rc::new(RefCell::new(readings.decay()))))
                    .bind_parameter_object(),
                (temporary!(
                    __tmp_26 = Rc::new(RefCell::new(readings.decay().offset((2) as isize)))
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(({ Reading::to_i64(LvalueRef::bind((__arg0).clone())) }));
                },
            );
        }
    });
    assert!(
        ((((CxxVector::element((v8.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 40_i64)
            && (((CxxVector::element((v8.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 50_i64))
    );
    let counters: Value<Box<[Counter]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Counter { hits: 1 },
        Counter { hits: 2 },
    ])));
    object!(v9, (CxxVector<Observer>), |v9| {
        temporary!(__tmp_27: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v9.clone()));
            let __pos: Value<RandomAccessIterator<Observer>> =
                Rc::new(RefCell::new(CxxVector::end((v9.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v9.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_27 = Rc::new(RefCell::new(counters.decay()))))
                    .bind_parameter_object(),
                (temporary!(
                    __tmp_28 = Rc::new(RefCell::new(counters.decay().offset((2) as isize)))
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    Observer::constructor_1(__return.clone(), LvalueRef::bind((__arg0).clone()));
                },
            );
        }
    });
    assert!(
        ((((CxxVector::element((v9.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.mutated))
            && ((CxxVector::element((v9.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.seen)
                == 2))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    let mut const_counters: Ptr<Counter> = counters.decay();
    object!(v10, (CxxVector<Observer>), |v10| {
        temporary!(__tmp_29: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v10.clone()));
            let __pos: Value<RandomAccessIterator<Observer>> =
                Rc::new(RefCell::new(CxxVector::end((v10.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v10.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_29 = Rc::new(RefCell::new((const_counters).clone()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_30 = Rc::new(RefCell::new(const_counters.offset((2) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    Observer::constructor_2(__return.clone(), LvalueRef::bind((__arg0).clone()));
                },
            );
        }
    });
    assert!(
        (((!((CxxVector::element((v10.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.mutated)))
            && ((CxxVector::element((v10.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.seen)
                == 3))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<Observer> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<Observer> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Observer>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (v10.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_31,
                    Constructor::constructor(
                        (__tmp_31.as_pointer()),
                        ((temporary!(
                            __tmp_32,
                            (__tmp_32.as_pointer())
                                .write(CxxVector::begin((v10.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(counters.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(counters.decay().offset((1) as isize)))).as_pointer())
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    Observer::constructor_1(__return.clone(), LvalueRef::bind((__arg0).clone()));
                },
            ));
        }
    };
    assert!(
        (((CxxVector::element((v10.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.mutated))
            && ({ (*counters.borrow())[(0) as usize].hits } == 3))
    );
    object!(v11, (CxxVector<Entry>), |v11| {
        temporary!(__tmp_33: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v11.clone()));
            let __pos: Value<RandomAccessIterator<Entry>> =
                Rc::new(RefCell::new(CxxVector::end((v11.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v11.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_33,
                    (__tmp_33.as_pointer()).write(
                        (m.as_pointer())
                            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin())
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_34,
                    (__tmp_34.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end())
                    )
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    Entry::constructor_1(__return.clone(), LvalueRef::bind((__arg0).clone()));
                },
            );
        }
    });
    assert!(
        ((((CxxVector::element((v11.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.mutated))
            && ((CxxVector::element((v11.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.key)
                == 3))
            && (((match ((Rc::new(RefCell::new(3))).as_pointer(),) {
                (__tmp_35,) => {
                    ({
                        (*m.borrow_mut())
                            .subscript_move((__tmp_35), || 0_i32)
                            .bind_lvalue()
                    })
                }
            })
            .as_pointer()
            .read())
                == 31))
    );
    let cm: Ptr<Map<i32, (Value<i32>, Value<i32>)>> = m.as_pointer();
    object!(v12, (CxxVector<Entry>), |v12| {
        temporary!(__tmp_36: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v12.clone()));
            let __pos: Value<RandomAccessIterator<Entry>> =
                Rc::new(RefCell::new(CxxVector::end((v12.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v12.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_36,
                    (__tmp_36.as_pointer())
                        .write((cm).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_37,
                    (__tmp_37.as_pointer())
                        .write((cm).with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()))
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    Entry::constructor_2(__return.clone(), LvalueRef::bind((__arg0).clone()));
                },
            );
        }
    });
    assert!(
        ((!((CxxVector::element((v12.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.mutated)))
            && (((match ((Rc::new(RefCell::new(3))).as_pointer(),) {
                (__tmp_38,) => {
                    ({
                        (*m.borrow_mut())
                            .subscript_move((__tmp_38), || 0_i32)
                            .bind_lvalue()
                    })
                }
            })
            .as_pointer()
            .read())
                == 31))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
