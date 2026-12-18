#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Reading {
    pub raw_: i32,
}
impl Reading {
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const Reading);
        return (((*this).raw_ as i64) * (10_i64));
    }
}
operators!(
    Reading,
    is_equal = |__lhs, __rhs| {
        ((Reading::to_i64(LvalueRef::bind(&raw const (*__lhs))))
            == (Reading::to_i64(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_not_equal = |__lhs, __rhs| {
        ((Reading::to_i64(LvalueRef::bind(&raw const (*__lhs))))
            != (Reading::to_i64(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_less = |__lhs, __rhs| {
        ((Reading::to_i64(LvalueRef::bind(&raw const (*__lhs))))
            < (Reading::to_i64(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_greater = |__lhs, __rhs| {
        ((Reading::to_i64(LvalueRef::bind(&raw const (*__lhs))))
            > (Reading::to_i64(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_less_equal = |__lhs, __rhs| {
        ((Reading::to_i64(LvalueRef::bind(&raw const (*__lhs))))
            <= (Reading::to_i64(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((Reading::to_i64(LvalueRef::bind(&raw const (*__lhs))))
            >= (Reading::to_i64(LvalueRef::bind(&raw const (*__rhs)))))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub hits: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Counter >)]
#[constructor(constructor_2, LvalueRef<Const<Counter >>)]
pub struct Observer {
    pub seen: i32,
    pub mutated: bool,
}
impl Observer {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRef<Counter>) {
        let c = (c.as_ptr() as *mut Counter);
        (&raw mut (*this).seen).write((*c).hits.postfix_inc());
        (&raw mut (*this).mutated).write(true);
    }
    pub unsafe fn constructor_2(this: *mut Self, c: LvalueRef<Const<Counter>>) {
        let c = (c.as_ptr() as *const Counter);
        (&raw mut (*this).seen).write((*c).hits);
        (&raw mut (*this).mutated).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable)]
pub struct Entry {
    pub key: i32,
    pub mutated: bool,
}
impl Entry {
    pub unsafe fn constructor_1(this: *mut Self, e: LvalueRef<(i32, i32)>) {
        let e = (e.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).key).write(
            (*(((&raw const (*(e as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
                as *const i32)),
        );
        (&raw mut (*this).mutated).write(true);
        (*(((&raw const (*(e as *const (i32, i32))).1).bind_lvalue_const()).as_ptr() as *mut i32))
            .postfix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, e: LvalueRef<Const<(i32, i32)>>) {
        let e = (e.as_ptr() as *const (i32, i32));
        (&raw mut (*this).key).write(
            (*(((&raw const (*(e as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
                as *const i32)),
        );
        (&raw mut (*this).mutated).write(false);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v1, (CxxVector<u32>), |v1| {
        temporary!(__tmp_0: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v1), ());
            let mut __pos = CxxVector::<u32, CxxAllocator<u32>>::end((v1).bind_lvalue());
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v1).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_0 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_1 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut u32);
                    __return.write((*__arg0));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*((CxxVector::element((&mut v1).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut u32))
            == (1_u32))
            && ((*((CxxVector::element((&mut v1).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut u32))
                == (2_u32)))
            && ((*((CxxVector::element((&mut v1).bind_lvalue(), 2_usize).bind_lvalue()).as_ptr()
                as *mut u32))
                == (3_u32))
    );
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_2: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v2), ());
            let mut __pos = CxxVector::<u64, CxxAllocator<u64>>::end((v2).bind_lvalue());
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (v2).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_2 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_3 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut u32);
                    __return.write(((*__arg0) as u64));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*((CxxVector::element((&mut v2).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut u64))
            == (1_u64))
            && ((*((CxxVector::element((&mut v2).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut u64))
                == (2_u64)))
            && ((*((CxxVector::element((&mut v2).bind_lvalue(), 2_usize).bind_lvalue()).as_ptr()
                as *mut u64))
                == (3_u64))
    );
    object!(v3, (CxxVector<i32>), |v3| {
        temporary!(__tmp_4: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v3), ());
            let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end((v3).bind_lvalue());
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (v3).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_4 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_5 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut u32);
                    __return.write(((*__arg0) as i32));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*((CxxVector::element((&mut v3).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
            && ((*((CxxVector::element((&mut v3).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (2)))
            && ((*((CxxVector::element((&mut v3).bind_lvalue(), 2_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (3))
    );
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v4, (CxxVector<u32>), |v4| {
        temporary!(__tmp_6: *const u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *const u32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v4), ());
            let mut __pos = CxxVector::<u32, CxxAllocator<u32>>::end((v4).bind_lvalue());
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v4).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_6 = src1.as_ptr())).bind_parameter_object(),
                (temporary!(__tmp_7 = src1.as_ptr().add(src1.len()))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *const u32);
                    __return.write((*__arg0));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v4).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*((CxxVector::element((&mut v4).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut u32))
            == (1_u32))
            && ((*((CxxVector::element((&mut v4).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut u32))
                == (2_u32)))
            && ((*((CxxVector::element((&mut v4).bind_lvalue(), 2_usize).bind_lvalue()).as_ptr()
                as *mut u32))
                == (3_u32))
    );
    let mut lit_end: *const libc::c_char =
        match ((c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4]),) {
            (__tmp_8,) => (*__tmp_8).as_ptr().add((*__tmp_8).len()),
        };
    assert!((((*(lit_end.offset(-((1) as isize)))) as i32) == (('\0' as libc::c_char) as i32)));
    assert!((((*(lit_end.offset(-((4) as isize)))) as i32) == (('a' as libc::c_char) as i32)));
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    object!(v5, (CxxVector<u8>), |v5| {
        temporary!(__tmp_9: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: *const u8 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v5), ());
            let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((v5).bind_lvalue());
            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                (v5).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_9 = start)).bind_parameter_object(),
                (temporary!(__tmp_10 = start.offset((len) as isize))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *const u8);
                    __return.write((*__arg0));
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v5).bind_lvalue_const())) == (5_usize)));
    assert!(
        (((*((CxxVector::element((&mut v5).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut u8)) as i32)
            == (10))
            && (((*((CxxVector::element((&mut v5).bind_lvalue(), 4_usize).bind_lvalue()).as_ptr()
                as *mut u8)) as i32)
                == (50))
    );
    let mut m: Map<i32, (i32, i32)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*((m.subscript_move(&mut (1), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 10;
    (*((m.subscript_move(&mut (2), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 20;
    (*((m.subscript_move(&mut (3), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 30;
    object!(v6, (CxxVector<(i32, i32)>), |v6| {
        temporary!(__tmp_11: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v6), ());
            let mut __pos =
                CxxVector::<(i32, i32), CxxAllocator<(i32, i32)>>::end((v6).bind_lvalue());
            CxxVector::<(i32, i32), CxxAllocator<(i32, i32)>>::insert_iterators(
                (v6).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_11, (&raw mut __tmp_11).write(m.begin())))
                    .bind_parameter_object(),
                (temporary!(__tmp_12, (&raw mut __tmp_12).write(m.end()))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut (i32, i32));
                    {
                        {
                            let (__return, (__arg0,)) = (
                                &raw mut (*(__return)).0,
                                ((&(*__arg0).0).bind_lvalue_const(),),
                            );
                            let __arg0 = (__arg0.as_ptr() as *const i32);
                            __return.write((*__arg0));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                &raw mut (*(__return)).1,
                                ((&(*__arg0).1).bind_lvalue_const(),),
                            );
                            let __arg0 = (__arg0.as_ptr() as *const i32);
                            __return.write((*__arg0));
                        };
                    };
                },
            );
        }
    });
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((*(((&raw const (*(((CxxVector::element((&mut v6).bind_lvalue(), 0_usize).bind_lvalue())
            .as_ptr() as *mut (i32, i32)) as *const (i32, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (1))
            && ((*(((&raw const (*(((CxxVector::element((&mut v6).bind_lvalue(), 0_usize)
                .bind_lvalue())
            .as_ptr() as *mut (i32, i32))
                as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (10))
    );
    assert!(
        ((*(((&raw const (*(((CxxVector::element((&mut v6).bind_lvalue(), 2_usize).bind_lvalue())
            .as_ptr() as *mut (i32, i32)) as *const (i32, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (3))
            && ((*(((&raw const (*(((CxxVector::element((&mut v6).bind_lvalue(), 2_usize)
                .bind_lvalue())
            .as_ptr() as *mut (i32, i32))
                as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (30))
    );
    {
        temporary!(__tmp_15: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut v6).bind_lvalue(),
                (temporary!(
                    __tmp_13,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_13),
                        (temporary!(
                            __tmp_14,
                            Addition::addition(
                                (&raw mut __tmp_14),
                                (temporary!(
                                    __tmp_15,
                                    (&raw mut __tmp_15)
                                        .write(CxxVector::begin((&mut v6).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                (&1_isize).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (temporary!(__tmp_16, (&raw mut __tmp_16).write(m.begin())))
                    .bind_parameter_object(),
                (temporary!(__tmp_17, (&raw mut __tmp_17).write(m.end()))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut (i32, i32));
                    {
                        {
                            let (__return, (__arg0,)) = (
                                &raw mut (*(__return)).0,
                                ((&(*__arg0).0).bind_lvalue_const(),),
                            );
                            let __arg0 = (__arg0.as_ptr() as *const i32);
                            __return.write((*__arg0));
                        };
                        {
                            let (__return, (__arg0,)) = (
                                &raw mut (*(__return)).1,
                                ((&(*__arg0).1).bind_lvalue_const(),),
                            );
                            let __arg0 = (__arg0.as_ptr() as *const i32);
                            __return.write((*__arg0));
                        };
                    };
                },
            ));
        }
    };
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (6_usize)));
    assert!(
        (((*(((&raw const (*(((CxxVector::element((&mut v6).bind_lvalue(), 1_usize).bind_lvalue())
            .as_ptr() as *mut (i32, i32)) as *const (i32, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (1))
            && ((*(((&raw const (*(((CxxVector::element((&mut v6).bind_lvalue(), 3_usize)
                .bind_lvalue())
            .as_ptr() as *mut (i32, i32))
                as *const (i32, i32)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (3)))
            && ((*(((&raw const (*(((CxxVector::element((&mut v6).bind_lvalue(), 4_usize)
                .bind_lvalue())
            .as_ptr() as *mut (i32, i32))
                as *const (i32, i32)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (2))
    );
    let mut ints: [i32; 3] = [4, 5, 6];
    object!(v7, (CxxVector<Degrees>), |v7| {
        temporary!(__tmp_18: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_19: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v7), ());
            let mut __pos = CxxVector::<Degrees, CxxAllocator<Degrees>>::end((v7).bind_lvalue());
            CxxVector::<Degrees, CxxAllocator<Degrees>>::insert_iterators(
                (v7).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_18 = ints.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_19 = ints.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    Degrees::constructor_1(__return, (*__arg0));
                },
            );
        }
    });
    assert!(
        (((*((CxxVector::element((&mut v7).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
            as *mut Degrees))
            .value)
            == (5))
    );
    let mut readings: [Reading; 2] = [Reading { raw_: 4 }, Reading { raw_: 5 }];
    object!(v8, (CxxVector<i64>), |v8| {
        temporary!(__tmp_20: *mut Reading = ZeroInitialization::zero_init());
        temporary!(__tmp_21: *mut Reading = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v8), ());
            let mut __pos = CxxVector::<i64, CxxAllocator<i64>>::end((v8).bind_lvalue());
            CxxVector::<i64, CxxAllocator<i64>>::insert_iterators(
                (v8).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_20 = readings.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_21 = readings.as_mut_ptr().offset((2) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut Reading);
                    __return.write(Reading::to_i64(LvalueRef::bind(&raw const (*__arg0))));
                },
            );
        }
    });
    assert!(
        ((*((CxxVector::element((&mut v8).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut i64))
            == (40_i64))
            && ((*((CxxVector::element((&mut v8).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut i64))
                == (50_i64))
    );
    let mut counters: [Counter; 2] = [Counter { hits: 1 }, Counter { hits: 2 }];
    object!(v9, (CxxVector<Observer>), |v9| {
        temporary!(__tmp_22: *mut Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_23: *mut Counter = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v9), ());
            let mut __pos = CxxVector::<Observer, CxxAllocator<Observer>>::end((v9).bind_lvalue());
            CxxVector::<Observer, CxxAllocator<Observer>>::insert_iterators(
                (v9).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_22 = counters.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_23 = counters.as_mut_ptr().offset((2) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut Counter);
                    Observer::constructor_1(__return, LvalueRef::bind(__arg0));
                },
            );
        }
    });
    assert!(
        (((*((CxxVector::element((&mut v9).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut Observer))
            .mutated)
            && (((*((CxxVector::element((&mut v9).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut Observer))
                .seen) == (2)))
            && ((counters[(1) as usize].hits) == (3))
    );
    let mut const_counters: *const Counter = (counters.as_mut_ptr()).cast_const();
    object!(v10, (CxxVector<Observer>), |v10| {
        temporary!(__tmp_24: *const Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_25: *const Counter = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v10), ());
            let mut __pos = CxxVector::<Observer, CxxAllocator<Observer>>::end((v10).bind_lvalue());
            CxxVector::<Observer, CxxAllocator<Observer>>::insert_iterators(
                (v10).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_24 = const_counters)).bind_parameter_object(),
                (temporary!(__tmp_25 = const_counters.offset((2) as isize)))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *const Counter);
                    Observer::constructor_2(__return, LvalueRef::bind(__arg0));
                },
            );
        }
    });
    assert!(
        ((!((*((CxxVector::element((&mut v10).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut Observer))
            .mutated))
            && (((*((CxxVector::element((&mut v10).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut Observer))
                .seen) == (3)))
            && ((counters[(1) as usize].hits) == (3))
    );
    {
        temporary!(__tmp_27: RandomAccessIterator<Observer> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<Observer> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Observer> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut v10).bind_lvalue(),
                (temporary!(
                    __tmp_26,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_26),
                        (temporary!(
                            __tmp_27,
                            (&raw mut __tmp_27).write(CxxVector::begin((&mut v10).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (&mut (counters.as_mut_ptr())).bind_parameter_object(),
                (&mut (counters.as_mut_ptr().offset((1) as isize))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut Counter);
                    Observer::constructor_1(__return, LvalueRef::bind(__arg0));
                },
            ));
        }
    };
    assert!(
        ((*((CxxVector::element((&mut v10).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut Observer))
            .mutated)
            && ((counters[(0) as usize].hits) == (3))
    );
    object!(v11, (CxxVector<Entry>), |v11| {
        temporary!(__tmp_28: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v11), ());
            let mut __pos = CxxVector::<Entry, CxxAllocator<Entry>>::end((v11).bind_lvalue());
            CxxVector::<Entry, CxxAllocator<Entry>>::insert_iterators(
                (v11).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_28, (&raw mut __tmp_28).write(m.begin())))
                    .bind_parameter_object(),
                (temporary!(__tmp_29, (&raw mut __tmp_29).write(m.end()))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut (i32, i32));
                    Entry::constructor_1(__return, LvalueRef::bind(__arg0));
                },
            );
        }
    });
    assert!(
        (((*((CxxVector::element((&mut v11).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut Entry))
            .mutated)
            && (((*((CxxVector::element((&mut v11).bind_lvalue(), 2_usize).bind_lvalue()).as_ptr()
                as *mut Entry))
                .key) == (3)))
            && ((*((m.subscript_move(&mut (3), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
                == (31))
    );
    let cm: *const Map<i32, (i32, i32)> = &m;
    object!(v12, (CxxVector<Entry>), |v12| {
        temporary!(__tmp_30: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            Constructor::constructor((v12), ());
            let mut __pos = CxxVector::<Entry, CxxAllocator<Entry>>::end((v12).bind_lvalue());
            CxxVector::<Entry, CxxAllocator<Entry>>::insert_iterators(
                (v12).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_30, (&raw mut __tmp_30).write((*cm).begin())))
                    .bind_parameter_object(),
                (temporary!(__tmp_31, (&raw mut __tmp_31).write((*cm).end())))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *const (i32, i32));
                    Entry::constructor_2(__return, LvalueRef::bind(__arg0));
                },
            );
        }
    });
    assert!(
        (!((*((CxxVector::element((&mut v12).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut Entry))
            .mutated))
            && ((*((m.subscript_move(&mut (3), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
                == (31))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
