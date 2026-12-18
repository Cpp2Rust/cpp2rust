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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub x: i32,
}
pub unsafe fn copy_0(copy_vector: ParameterObject<CxxVector<i32>>) {
    let copy_vector = (copy_vector.as_ptr() as *mut CxxVector<i32>);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Foo {
    pub a: CxxVector<i32>,
    pub b: CxxVector<i32>,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).a));
        DefaultConstructible::default_constructor((&raw mut (*this).b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Wrapped {
    pub v: i32,
}
impl Wrapped {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
pub unsafe fn exchange_1(x: LvalueRef<CxxVector<i32>>, y: LvalueRef<CxxVector<i32>>) {
    let x = (x.as_ptr() as *mut CxxVector<i32>);
    let y = (y.as_ptr() as *mut CxxVector<i32>);
    Swappable::swap((x).bind_lvalue(), (y).bind_lvalue());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (0_usize)));
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    CxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut (1)).bind_rvalue());
    assert!((!(CxxVector::empty((&mut v1).bind_lvalue_const()))));
    CxxVector::pop_back((&mut v1).bind_lvalue());
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    let mut s1: usize = CxxVector::size((&mut v1).bind_lvalue_const());
    CxxVector::resize((&mut v1).bind_lvalue(), (100_usize));
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (100_usize)));
    assert!(
        ((*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (0))
    );
    (*((CxxVector::element((&mut v1).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 40;
    (*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 50;
    assert!(
        ((*((CxxVector::element((&mut v1).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (40))
    );
    assert!(
        ((*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (50))
    );
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (0_usize)));
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    Constructor::constructor(
                        (&raw mut __tmp_0),
                        ((temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (2_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (3))
    );
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_rvalue(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::constructor(
                        (&raw mut __tmp_2),
                        ((temporary!(
                            __tmp_3,
                            (&raw mut __tmp_3).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (100)).bind_rvalue(),
            ));
        }
    };
    {
        temporary!(__tmp_4: CxxVector<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_4,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_4),
                    (&mut v2).bind_lvalue_const()
                )
            );
            copy_0(ParameterObject::bind(&mut __tmp_4))
        })
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (100))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (3))
    );
    let mut x: i32 = 7;
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_5,
                    Constructor::constructor(
                        (&raw mut __tmp_5),
                        ((temporary!(
                            __tmp_6,
                            Addition::addition(
                                (&raw mut __tmp_6),
                                (temporary!(
                                    __tmp_7,
                                    (&raw mut __tmp_7)
                                        .write(CxxVector::begin((&mut v2).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                (&(1_isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut x).bind_lvalue_const(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (4_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (100))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_fill(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_8,
                    Constructor::constructor(
                        (&raw mut __tmp_8),
                        ((temporary!(
                            __tmp_9,
                            (&raw mut __tmp_9).write(CxxVector::end((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (2_usize),
                (&mut (9)).bind_lvalue_const(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (6_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (4_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (9))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (5_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (9))
    );
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_list(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    Constructor::constructor(
                        (&raw mut __tmp_10),
                        ((temporary!(
                            __tmp_11,
                            Addition::addition(
                                (&raw mut __tmp_11),
                                (temporary!(
                                    __tmp_12,
                                    (&raw mut __tmp_12)
                                        .write(CxxVector::begin((&mut v2).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                (&(2_isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (CxxInitializerList::new((&mut ([11, 12, 13]) as *const i32), 3)))
                    .bind_parameter_object(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (9_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (11))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (3_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (12))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (4_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (13))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (5_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (8_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (9))
    );
    object!(src, (CxxVector<i32>), |src| Constructor::constructor(
        (src),
        (
            (&mut (CxxInitializerList::new((&mut ([21, 22,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_13,
                    Constructor::constructor(
                        (&raw mut __tmp_13),
                        ((temporary!(
                            __tmp_14,
                            (&raw mut __tmp_14).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_15,
                    (&raw mut __tmp_15).write(CxxVector::begin((&mut src).bind_lvalue()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_16,
                    (&raw mut __tmp_16).write(CxxVector::end((&mut src).bind_lvalue()))
                ))
                .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write((*__arg0));
                },
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (11_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (21))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (22))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (100))
    );
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_17,
                    Constructor::constructor(
                        (&raw mut __tmp_17),
                        ((temporary!(
                            __tmp_18,
                            (&raw mut __tmp_18).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    {
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_19,
                    Constructor::constructor(
                        (&raw mut __tmp_19),
                        ((temporary!(
                            __tmp_20,
                            (&raw mut __tmp_20).write(CxxVector::begin((&mut v2).bind_lvalue()))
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
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::erase(
                            (&mut v2).bind_lvalue(),
                            (temporary!(
                                __tmp_21,
                                Constructor::constructor(
                                    (&raw mut __tmp_21),
                                    ((temporary!(
                                        __tmp_22,
                                        Addition::addition(
                                            (&raw mut __tmp_22),
                                            (temporary!(
                                                __tmp_23,
                                                (&raw mut __tmp_23).write(CxxVector::begin(
                                                    (&mut v2).bind_lvalue()
                                                ))
                                            ))
                                            .bind_lvalue_const(),
                                            (&(1_isize)).bind_lvalue_const()
                                        )
                                    ))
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
    CxxVector::pop_back((&mut v2).bind_lvalue());
    CxxVector::pop_back((&mut v2).bind_lvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (100))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (3))
    );
    let mut s2: usize = CxxVector::size((&mut v2).bind_lvalue_const());
    object!(v3, (CxxVector<i32>), |v3| Constructor::constructor(
        (v3),
        ((100_usize), (&mut (1)).bind_lvalue_const())
    ));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v3).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == (1))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v4, (CxxVector<*mut i32>), |v4| Constructor::constructor(
        (v4),
        ((100_usize),)
    ));
    assert!(((CxxVector::size((&mut v4).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v4).bind_lvalue_const()))) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v4).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut *mut i32))
                        .is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v5, (CxxVector<*const i32>), |v5| Constructor::constructor(
        (v5),
        ((100_usize),)
    ));
    assert!(((CxxVector::size((&mut v5).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v5).bind_lvalue_const()))) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v5).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut *const i32))
                        .is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64>), |v6| Constructor::constructor(
        (v6),
        ((s2), (&mut (2_f64)).bind_lvalue_const())
    ));
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v6).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut f64))
                        == (2_f64))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v7, (CxxVector<(*const i32, i32)>), |v7| {
        Constructor::constructor((v7), ((200_usize),))
    });
    assert!(((CxxVector::size((&mut v7).bind_lvalue_const())) == (200_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (200_u32)) {
            'for_body: {
                assert!(
                    (((*(((&raw const (*(((CxxVector::element(
                        (&mut v7).bind_lvalue(),
                        (i as usize)
                    )
                    .bind_lvalue())
                    .as_ptr() as *mut (*const i32, i32))
                        as *const (*const i32, i32)))
                        .0)
                        .bind_lvalue_const())
                    .as_ptr() as *mut *const i32))
                        .is_null())
                        && ((*(((&raw const (*(((CxxVector::element(
                            (&mut v7).bind_lvalue(),
                            (i as usize)
                        )
                        .bind_lvalue())
                        .as_ptr()
                            as *mut (*const i32, i32))
                            as *const (*const i32, i32)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut i32))
                            == (0)))
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = (CxxVector::data((&mut v6).bind_lvalue())).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = CxxVector::data((&mut v3).bind_lvalue());
    assert!(((*p2) == (1)));
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
    );
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
    );
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (99))
    );
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (1))
    );
    p2.prefix_inc();
    (*p2) = 98;
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (99))
    );
    assert!(
        ((*((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (98))
    );
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (50_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (201_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (201_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(
        ((*((CxxVector::back((&mut v2).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (3))
    );
    assert!(
        ((*((CxxVector::back((&mut v3).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (1))
    );
    assert!(
        ((*((CxxVector::back((&mut v4).bind_lvalue()).bind_lvalue()).as_ptr() as *mut *mut i32))
            .is_null())
    );
    assert!(
        ((*((CxxVector::back((&mut v5).bind_lvalue()).bind_lvalue()).as_ptr() as *mut *const i32))
            .is_null())
    );
    assert!(
        ((*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64))
            == (2_f64))
    );
    let ref0: *mut f64 =
        ((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64);
    (*ref0) = 5_f64;
    assert!(
        ((*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64))
            == (5_f64))
    );
    let mut x0: f64 =
        (*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64));
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(
        ((*((CxxVector::back((&mut v6).bind_lvalue()).bind_lvalue()).as_ptr() as *mut f64))
            == (5_f64))
    );
    let mut idx: i32 = 0;
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), (idx as usize)).bind_lvalue()).as_ptr()
            as *mut f64))
            == (2_f64))
    );
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).bind_lvalue())
            .as_ptr() as *mut f64))
            == (5_f64))
    );
    let ref1: *mut f64 = ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize)))
        .bind_lvalue())
    .as_ptr() as *mut f64);
    (*ref1) += 1.5_f64;
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).bind_lvalue())
            .as_ptr() as *mut f64))
            == (6.5_f64))
    );
    let mut x1: f64 = (*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize)))
        .bind_lvalue())
    .as_ptr() as *mut f64));
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(
        ((*((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).bind_lvalue())
            .as_ptr() as *mut f64))
            == (6.5_f64))
    );
    assert!(
        ((((s1).wrapping_add(s2)).wrapping_add(
            ((*((CxxVector::at((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                as *mut i32)) as usize)
        )) == (103_usize))
    );
    let mut a: S = S { x: 1 };
    let mut pa: *mut S = (&mut a as *mut S);
    object!(v8, (CxxVector<*const *mut S>), |v8| {
        DefaultConstructible::default_constructor((v8))
    });
    CxxVector::push_back_rvalue(
        (&mut v8).bind_lvalue(),
        (&mut ((&mut pa as *mut *mut S).cast_const())).bind_rvalue(),
    );
    assert!(
        (((*(*(*((CxxVector::element((&mut v8).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut *const *mut S))))
            .x)
            == (1))
    );
    let mut ppa: *mut *mut S = (&mut pa as *mut *mut S);
    object!(v9, (CxxVector<*mut *mut *mut S>), |v9| {
        DefaultConstructible::default_constructor((v9))
    });
    CxxVector::push_back_rvalue(
        (&mut v9).bind_lvalue(),
        (&mut (&mut ppa as *mut *mut *mut S)).bind_rvalue(),
    );
    (*(*(*(*((CxxVector::element((&mut v9).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut *mut *mut *mut S)))))
        .x = 2;
    assert!(((a.x) == (2)));
    object!(v10, (CxxVector<i32>), |v10| Constructor::constructor(
        (v10),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(v11, (CxxVector<i32>), |v11| Constructor::constructor(
        (v11),
        (
            (&mut (CxxInitializerList::new((&mut ([4,]) as *const i32), 1)))
                .bind_parameter_object(),
        )
    ));
    Swappable::swap((&mut v10).bind_lvalue(), (&mut v11).bind_lvalue());
    assert!(
        (((((CxxVector::size((&mut v10).bind_lvalue_const())) == (1_usize))
            && ((*((CxxVector::element((&mut v10).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (4)))
            && ((CxxVector::size((&mut v11).bind_lvalue_const())) == (3_usize)))
            && ((*((CxxVector::element((&mut v11).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (3)))
    );
    object!(foo, Foo::constructor_1());
    CxxVector::push_back_rvalue((&mut foo.a).bind_lvalue(), (&mut (5)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut foo.b).bind_lvalue(), (&mut (6)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut foo.b).bind_lvalue(), (&mut (7)).bind_rvalue());
    Swappable::swap((&mut foo.a).bind_lvalue(), (&mut foo.b).bind_lvalue());
    assert!(
        ((((CxxVector::size((&mut foo.a).bind_lvalue_const())) == (2_usize))
            && ((*((CxxVector::element((&mut foo.a).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_ptr() as *mut i32))
                == (7)))
            && ((*((CxxVector::element((&mut foo.b).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_ptr() as *mut i32))
                == (5)))
    );
    exchange_1(LvalueRef::bind(&mut foo.a), LvalueRef::bind(&mut v10));
    assert!(
        ((((CxxVector::size((&mut foo.a).bind_lvalue_const())) == (1_usize))
            && ((*((CxxVector::element((&mut foo.a).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_ptr() as *mut i32))
                == (4)))
            && ((*((CxxVector::element((&mut v10).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (7)))
    );
    object!(v12, (CxxVector<i32>), |v12| {
        DefaultConstructible::default_constructor((v12))
    });
    let mut moved: i32 = 5;
    CxxVector::push_back_rvalue((&mut v12).bind_lvalue(), (&mut moved).bind_rvalue());
    assert!(
        (((*((CxxVector::element((&mut v12).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (5))
            && ((moved) == (5)))
    );
    object!(v13, (CxxVector<*mut i32>), |v13| {
        DefaultConstructible::default_constructor((v13))
    });
    let mut moved_ptr: *mut i32 = (&mut moved as *mut i32);
    CxxVector::push_back_rvalue((&mut v13).bind_lvalue(), (&mut moved_ptr).bind_rvalue());
    assert!(
        (((*((CxxVector::element((&mut v13).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut *mut i32))
            == (&mut moved as *mut i32))
            && ((moved_ptr) == (&mut moved as *mut i32)))
    );
    object!(v14, (CxxVector<i32>), |v14| Constructor::constructor(
        (v14),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    (*((CxxVector::at((&mut v14).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr() as *mut i32)) =
        ((*((CxxVector::at((&mut v14).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            + (*((CxxVector::back((&mut v14).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)));
    (*((CxxVector::front((&mut v14).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) += 1;
    assert!(
        (((*((CxxVector::element((&mut v14).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (6))
            && ((*((CxxVector::at((&mut v14).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (3)))
    );
    object!(v15, (CxxVector<i32>), |v15| Constructor::constructor(
        (v15),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let front: *mut i32 =
        ((CxxVector::front((&mut v15).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32);
    (*front) += 1;
    let mut vp: *mut CxxVector<i32> = (&mut v15 as *mut CxxVector<i32>);
    (*((CxxVector::back((vp).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) =
        (*((CxxVector::at((vp).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr() as *mut i32));
    let mut last: *mut i32 =
        ((CxxVector::back((vp).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32);
    (*last) += 1;
    assert!(
        (((*((CxxVector::element((&mut v15).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (2))
            && ((*((CxxVector::element((&mut v15).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (3)))
    );
    object!(v16, (CxxVector<i32>), |v16| Constructor::constructor(
        (v16),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5, 6, 7, 8,]) as *const i32), 8)))
                .bind_parameter_object(),
        )
    ));
    object!(after_v16, (CxxVector<i32>), |after_v16| {
        Constructor::constructor(
            (after_v16),
            (
                (&mut (CxxInitializerList::new((&mut ([0]) as *const i32), 1)))
                    .bind_parameter_object(),
            ),
        )
    });
    object!(inserted, (RandomAccessIterator<i32>), |inserted| {
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (inserted).write(CxxVector::insert_rvalue(
            (&mut v16).bind_lvalue(),
            (temporary!(
                __tmp_24,
                Constructor::constructor(
                    (&raw mut __tmp_24),
                    ((temporary!(
                        __tmp_25,
                        Addition::addition(
                            (&raw mut __tmp_25),
                            (temporary!(
                                __tmp_26,
                                (&raw mut __tmp_26)
                                    .write(CxxVector::begin((&mut v16).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (7)).bind_rvalue(),
        ))
    });
    (*((Indirection::indirection((&mut inserted).bind_lvalue_const())).as_ptr() as *mut i32)) += 1;
    let mut nine: i32 = 9;
    object!(
        inserted_copy,
        (RandomAccessIterator<i32>),
        |inserted_copy| {
            temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            (inserted_copy).write(CxxVector::insert(
                (&mut v16).bind_lvalue(),
                (temporary!(
                    __tmp_27,
                    Constructor::constructor(
                        (&raw mut __tmp_27),
                        ((temporary!(
                            __tmp_28,
                            (&raw mut __tmp_28).write(CxxVector::begin((&mut v16).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut nine).bind_lvalue_const(),
            ))
        }
    );
    (*((Indirection::indirection((&mut inserted_copy).bind_lvalue_const())).as_ptr()
        as *mut i32)) += 1;
    assert!(
        ((((*((CxxVector::element((&mut v16).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (10))
            && ((*((CxxVector::element((&mut v16).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (8)))
            && ((*((CxxVector::element((&mut after_v16).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_ptr() as *mut i32))
                == (0)))
    );
    {
        let mut ints: [i32; 3] = [1, 2, 3];
        object!(longs, (CxxVector<i64>), |longs| Constructor::constructor(
            (longs),
            (
                (&mut (CxxInitializerList::new((&mut ([10_i64, 20_i64,]) as *const i64), 2)))
                    .bind_parameter_object(),
            )
        ));
        object!(pos, (RandomAccessIterator<i64>), |pos| {
            temporary!(__tmp_31: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_30: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_29: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            (pos).write(CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_29,
                    Constructor::constructor(
                        (&raw mut __tmp_29),
                        ((temporary!(
                            __tmp_30,
                            Addition::addition(
                                (&raw mut __tmp_30),
                                (temporary!(
                                    __tmp_31,
                                    (&raw mut __tmp_31)
                                        .write(CxxVector::begin((&mut longs).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                (&(1_isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                (&mut (ints.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write(((*__arg0) as i64));
                },
            ))
        });
        assert!(
            (((((CxxVector::size((&mut longs).bind_lvalue_const())) == (5_usize))
                && ((*((Indirection::indirection((&mut pos).bind_lvalue_const())).as_ptr()
                    as *mut i64))
                    == (1_i64)))
                && ((*((CxxVector::element((&mut longs).bind_lvalue(), (3_usize)).bind_lvalue())
                    .as_ptr() as *mut i64))
                    == (3_i64)))
                && ((*((CxxVector::element((&mut longs).bind_lvalue(), (4_usize)).bind_lvalue())
                    .as_ptr() as *mut i64))
                    == (20_i64)))
        );
        object!(more, (CxxVector<i32>), |more| Constructor::constructor(
            (more),
            (
                (&mut (CxxInitializerList::new((&mut ([4, 5,]) as *const i32), 2)))
                    .bind_parameter_object(),
            )
        ));
        {
            temporary!(__tmp_33: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_32: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut longs).bind_lvalue(),
                    (temporary!(
                        __tmp_32,
                        Constructor::constructor(
                            (&raw mut __tmp_32),
                            ((temporary!(
                                __tmp_33,
                                (&raw mut __tmp_33)
                                    .write(CxxVector::end((&mut longs).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_34,
                        (&raw mut __tmp_34).write(CxxVector::begin((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_35,
                        (&raw mut __tmp_35).write(CxxVector::end((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        __return.write(((*__arg0) as i64));
                    },
                ));
            }
        };
        assert!(
            (((CxxVector::size((&mut longs).bind_lvalue_const())) == (7_usize))
                && ((*((CxxVector::element((&mut longs).bind_lvalue(), (6_usize)).bind_lvalue())
                    .as_ptr() as *mut i64))
                    == (5_i64)))
        );
        object!(doubles, (CxxVector<f64>), |doubles| {
            DefaultConstructible::default_constructor((doubles))
        });
        {
            temporary!(__tmp_37: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
            temporary!(__tmp_36: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<f64> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut doubles).bind_lvalue(),
                    (temporary!(
                        __tmp_36,
                        Constructor::constructor(
                            (&raw mut __tmp_36),
                            ((temporary!(
                                __tmp_37,
                                (&raw mut __tmp_37)
                                    .write(CxxVector::begin((&mut doubles).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                    (&mut (ints.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        __return.write(((*__arg0) as f64));
                    },
                ));
            }
        };
        assert!(
            (((CxxVector::size((&mut doubles).bind_lvalue_const())) == (2_usize))
                && ((*((CxxVector::element((&mut doubles).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_ptr() as *mut f64))
                    == (2_f64)))
        );
        object!(wrapped, (CxxVector<Wrapped>), |wrapped| {
            DefaultConstructible::default_constructor((wrapped))
        });
        {
            temporary!(__tmp_39: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut wrapped).bind_lvalue(),
                    (temporary!(
                        __tmp_38,
                        Constructor::constructor(
                            (&raw mut __tmp_38),
                            ((temporary!(
                                __tmp_39,
                                (&raw mut __tmp_39)
                                    .write(CxxVector::begin((&mut wrapped).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                    (&mut (ints.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        Wrapped::constructor_1(__return, (*__arg0));
                    },
                ));
            }
        };
        assert!(
            (((CxxVector::size((&mut wrapped).bind_lvalue_const())) == (3_usize))
                && (((*((CxxVector::element((&mut wrapped).bind_lvalue(), (2_usize)).bind_lvalue())
                    .as_ptr() as *mut Wrapped))
                    .v) == (3)))
        );
        object!(same, (CxxVector<i32>), |same| Constructor::constructor(
            (same),
            (
                (&mut (CxxInitializerList::new((&mut ([7,]) as *const i32), 1)))
                    .bind_parameter_object(),
            )
        ));
        {
            temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_43: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut same).bind_lvalue(),
                    (temporary!(
                        __tmp_40,
                        Constructor::constructor(
                            (&raw mut __tmp_40),
                            ((temporary!(
                                __tmp_41,
                                (&raw mut __tmp_41)
                                    .write(CxxVector::begin((&mut same).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_42,
                        (&raw mut __tmp_42).write(CxxVector::begin((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_43,
                        (&raw mut __tmp_43).write(CxxVector::end((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        __return.write((*__arg0));
                    },
                ));
            }
        };
        assert!(
            ((((CxxVector::size((&mut same).bind_lvalue_const())) == (3_usize))
                && ((*((CxxVector::element((&mut same).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_ptr() as *mut i32))
                    == (4)))
                && ((*((CxxVector::element((&mut same).bind_lvalue(), (2_usize)).bind_lvalue())
                    .as_ptr() as *mut i32))
                    == (7)))
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
