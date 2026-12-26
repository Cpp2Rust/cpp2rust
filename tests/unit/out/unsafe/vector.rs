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
#[is_copy_constructible]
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
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Foo {
    pub a: CxxVector<i32>,
    pub b: CxxVector<i32>,
}
impl Foo {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Foo>) {
        let _a0 = (_a0.as_ptr() as *mut Foo);
        Constructor::construct((&raw mut (*this).a), ((&mut (*_a0).a).bind_rvalue(),));
        Constructor::construct((&raw mut (*this).b), ((&mut (*_a0).b).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).a), ());
        Constructor::construct((&raw mut (*this).b), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
    object!(v1, (CxxVector<i32>), |v1| Constructor::construct((v1), ()));
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (0_usize)));
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    CxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut (1)).bind_rvalue());
    assert!((!(CxxVector::empty((&mut v1).bind_lvalue_const()))));
    CxxVector::pop_back((&mut v1).bind_lvalue());
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    let mut s1: usize = CxxVector::size((&mut v1).bind_lvalue_const());
    CxxVector::resize((&mut v1).bind_lvalue(), (100_usize));
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (100_usize)));
    assert!(((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).read()) == (0)));
    (*((CxxVector::element((&mut v1).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)) = 40;
    (*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize))).as_ptr() as *mut i32)) = 50;
    assert!(((CxxVector::element((&mut v1).bind_lvalue(), (0_usize)).read()) == (40)));
    assert!(((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).read()) == (50)));
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct((v2), ()));
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (0_usize)));
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (&raw mut __tmp_0),
                    ((&mut (CxxVector::begin((&mut v2).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (2_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (3)));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_rvalue(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    (&raw mut __tmp_1),
                    ((&mut (CxxVector::begin((&mut v2).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (100)).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: CxxVector<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_2,
                Constructor::construct((&raw mut __tmp_2), ((&mut v2).bind_lvalue_const(),))
            );
            copy_0(ParameterObject::bind(&mut __tmp_2))
        })
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (100)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (3)));
    let mut x: i32 = 7;
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_3,
                Constructor::construct(
                    (&raw mut __tmp_3),
                    ((temporary!(
                        __tmp_4,
                        Addition::addition(
                            (&raw mut __tmp_4),
                            (&mut (CxxVector::begin((&mut v2).bind_lvalue()))).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut x).bind_lvalue_const(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (4_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (100)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (7)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (2)));
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_5,
                Constructor::construct(
                    (&raw mut __tmp_5),
                    ((&mut (CxxVector::end((&mut v2).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            (&mut (9)).bind_lvalue_const(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (6_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (4_usize)).read()) == (9)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (5_usize)).read()) == (9)));
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_list(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_6,
                Constructor::construct(
                    (&raw mut __tmp_6),
                    ((temporary!(
                        __tmp_7,
                        Addition::addition(
                            (&raw mut __tmp_7),
                            (&mut (CxxVector::begin((&mut v2).bind_lvalue()))).bind_lvalue_const(),
                            (&(2_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (CxxInitializerList::new((&mut ([11, 12, 13]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (9_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (7)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (11)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (3_usize)).read()) == (12)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (4_usize)).read()) == (13)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (5_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (8_usize)).read()) == (9)));
    object!(src, (CxxVector<i32>), |src| Constructor::construct(
        (src),
        (
            (&mut (CxxInitializerList::new((&mut ([21, 22,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_8,
                Constructor::construct(
                    (&raw mut __tmp_8),
                    ((&mut (CxxVector::begin((&mut v2).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (CxxVector::begin((&mut src).bind_lvalue()))).bind_parameter_object(),
            (&mut (CxxVector::end((&mut src).bind_lvalue()))).bind_parameter_object(),
        )
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (11_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (21)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (22)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (100)));
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_9,
                Constructor::construct(
                    (&raw mut __tmp_9),
                    ((&mut (CxxVector::begin((&mut v2).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_10,
                Constructor::construct(
                    (&raw mut __tmp_10),
                    ((&mut (CxxVector::begin((&mut v2).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    CxxVector::erase(
                        (&mut v2).bind_lvalue(),
                        (temporary!(
                            __tmp_11,
                            Constructor::construct(
                                (&raw mut __tmp_11),
                                ((temporary!(
                                    __tmp_12,
                                    Addition::addition(
                                        (&raw mut __tmp_12),
                                        (&mut (CxxVector::begin((&mut v2).bind_lvalue())))
                                            .bind_lvalue_const(),
                                        (&(1_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    CxxVector::pop_back((&mut v2).bind_lvalue());
    CxxVector::pop_back((&mut v2).bind_lvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (100)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (3)));
    let mut s2: usize = CxxVector::size((&mut v2).bind_lvalue_const());
    object!(v3, (CxxVector<i32>), |v3| Constructor::construct(
        (v3),
        ((100_usize), (&mut (1)).bind_lvalue_const())
    ));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v3).bind_lvalue(), (i as usize)).read()) == (1))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v4, (CxxVector<*mut i32>), |v4| Constructor::construct(
        (v4),
        ((100_usize),)
    ));
    assert!(((CxxVector::size((&mut v4).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v4).bind_lvalue_const()))) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v4).bind_lvalue(), (i as usize)).read()).is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v5, (CxxVector<*const i32>), |v5| Constructor::construct(
        (v5),
        ((100_usize),)
    ));
    assert!(((CxxVector::size((&mut v5).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v5).bind_lvalue_const()))) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v5).bind_lvalue(), (i as usize)).read()).is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64>), |v6| Constructor::construct(
        (v6),
        ((s2), (&mut (2_f64)).bind_lvalue_const())
    ));
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v6).bind_lvalue(), (i as usize)).read()) == (2_f64))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v7, (CxxVector<(*const i32, i32)>), |v7| {
        Constructor::construct((v7), ((200_usize),))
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
                    ))
                    .as_ptr() as *mut (*const i32, i32))
                        as *const (*const i32, i32)))
                        .0)
                        .bind_lvalue_const())
                    .as_ptr() as *mut *const i32))
                        .is_null())
                        && ((*(((&raw const (*(((CxxVector::element(
                            (&mut v7).bind_lvalue(),
                            (i as usize)
                        ))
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
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).read()) == (1)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).read()) == (1)));
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).read()) == (99)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).read()) == (1)));
    p2.prefix_inc();
    (*p2) = 98;
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).read()) == (99)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).read()) == (98)));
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
    assert!(((CxxVector::back((&mut v2).bind_lvalue()).read()) == (3)));
    assert!(((CxxVector::back((&mut v3).bind_lvalue()).read()) == (1)));
    assert!(((CxxVector::back((&mut v4).bind_lvalue()).read()).is_null()));
    assert!(((CxxVector::back((&mut v5).bind_lvalue()).read()).is_null()));
    assert!(((CxxVector::back((&mut v6).bind_lvalue()).read()) == (2_f64)));
    let ref0: *mut f64 = ((CxxVector::back((&mut v6).bind_lvalue())).as_ptr() as *mut f64);
    (*ref0) = 5_f64;
    assert!(((CxxVector::back((&mut v6).bind_lvalue()).read()) == (5_f64)));
    let mut x0: f64 = (CxxVector::back((&mut v6).bind_lvalue()).read());
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(((CxxVector::back((&mut v6).bind_lvalue()).read()) == (5_f64)));
    let mut idx: i32 = 0;
    assert!(((CxxVector::at((&mut v6).bind_lvalue(), (idx as usize)).read()) == (2_f64)));
    assert!(
        ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read()) == (5_f64))
    );
    let ref1: *mut f64 = ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))))
        .as_ptr() as *mut f64);
    (*ref1) += 1.5_f64;
    assert!(
        ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read())
            == (6.5_f64))
    );
    let mut x1: f64 = (CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read());
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(
        ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read())
            == (6.5_f64))
    );
    assert!(
        ((((s1).wrapping_add(s2))
            .wrapping_add(((CxxVector::at((&mut v2).bind_lvalue(), (0_usize)).read()) as usize)))
            == (103_usize))
    );
    let mut a: S = S { x: 1 };
    let mut pa: *mut S = (&mut a as *mut S);
    object!(v8, (CxxVector<*const *mut S>), |v8| Constructor::construct(
        (v8),
        ()
    ));
    CxxVector::push_back_rvalue(
        (&mut v8).bind_lvalue(),
        (&mut ((&mut pa as *mut *mut S).cast_const())).bind_rvalue(),
    );
    assert!((((*(*(CxxVector::element((&mut v8).bind_lvalue(), (0_usize)).read()))).x) == (1)));
    let mut ppa: *mut *mut S = (&mut pa as *mut *mut S);
    object!(v9, (CxxVector<*mut *mut *mut S>), |v9| {
        Constructor::construct((v9), ())
    });
    CxxVector::push_back_rvalue(
        (&mut v9).bind_lvalue(),
        (&mut (&mut ppa as *mut *mut *mut S)).bind_rvalue(),
    );
    (*(*(*(CxxVector::element((&mut v9).bind_lvalue(), (0_usize)).read())))).x = 2;
    assert!(((a.x) == (2)));
    object!(v10, (CxxVector<i32>), |v10| Constructor::construct(
        (v10),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(v11, (CxxVector<i32>), |v11| Constructor::construct(
        (v11),
        (
            (&mut (CxxInitializerList::new((&mut ([4,]) as *const i32), 1)))
                .bind_parameter_object(),
        )
    ));
    Swappable::swap((&mut v10).bind_lvalue(), (&mut v11).bind_lvalue());
    assert!(
        (((((CxxVector::size((&mut v10).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::element((&mut v10).bind_lvalue(), (0_usize)).read()) == (4)))
            && ((CxxVector::size((&mut v11).bind_lvalue_const())) == (3_usize)))
            && ((CxxVector::element((&mut v11).bind_lvalue(), (2_usize)).read()) == (3)))
    );
    object!(foo, Foo::constructor_1());
    CxxVector::push_back_rvalue((&mut foo.a).bind_lvalue(), (&mut (5)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut foo.b).bind_lvalue(), (&mut (6)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut foo.b).bind_lvalue(), (&mut (7)).bind_rvalue());
    Swappable::swap((&mut foo.a).bind_lvalue(), (&mut foo.b).bind_lvalue());
    assert!(
        ((((CxxVector::size((&mut foo.a).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut foo.a).bind_lvalue(), (1_usize)).read()) == (7)))
            && ((CxxVector::element((&mut foo.b).bind_lvalue(), (0_usize)).read()) == (5)))
    );
    exchange_1(LvalueRef::bind(&mut foo.a), LvalueRef::bind(&mut v10));
    assert!(
        ((((CxxVector::size((&mut foo.a).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::element((&mut foo.a).bind_lvalue(), (0_usize)).read()) == (4)))
            && ((CxxVector::element((&mut v10).bind_lvalue(), (1_usize)).read()) == (7)))
    );
    object!(v12, (CxxVector<i32>), |v12| Constructor::construct(
        (v12),
        ()
    ));
    let mut moved: i32 = 5;
    CxxVector::push_back_rvalue((&mut v12).bind_lvalue(), (&mut moved).bind_rvalue());
    assert!(
        (((CxxVector::element((&mut v12).bind_lvalue(), (0_usize)).read()) == (5))
            && ((moved) == (5)))
    );
    object!(v13, (CxxVector<*mut i32>), |v13| Constructor::construct(
        (v13),
        ()
    ));
    let mut moved_ptr: *mut i32 = (&mut moved as *mut i32);
    CxxVector::push_back_rvalue((&mut v13).bind_lvalue(), (&mut moved_ptr).bind_rvalue());
    assert!(
        (((CxxVector::element((&mut v13).bind_lvalue(), (0_usize)).read())
            == (&mut moved as *mut i32))
            && ((moved_ptr) == (&mut moved as *mut i32)))
    );
    object!(v14, (CxxVector<i32>), |v14| Constructor::construct(
        (v14),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    (*((CxxVector::at((&mut v14).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)) =
        ((CxxVector::at((&mut v14).bind_lvalue(), (1_usize)).read())
            + (CxxVector::back((&mut v14).bind_lvalue()).read()));
    (*((CxxVector::front((&mut v14).bind_lvalue())).as_ptr() as *mut i32)) += 1;
    assert!(
        (((CxxVector::element((&mut v14).bind_lvalue(), (0_usize)).read()) == (6))
            && ((CxxVector::at((&mut v14).bind_lvalue(), (2_usize)).read()) == (3)))
    );
    object!(v15, (CxxVector<i32>), |v15| Constructor::construct(
        (v15),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let front: *mut i32 = ((CxxVector::front((&mut v15).bind_lvalue())).as_ptr() as *mut i32);
    (*front) += 1;
    let mut vp: *mut CxxVector<i32> = (&mut v15 as *mut CxxVector<i32>);
    (*((CxxVector::back((vp).bind_lvalue())).as_ptr() as *mut i32)) =
        (CxxVector::at((vp).bind_lvalue(), (0_usize)).read());
    let mut last: *mut i32 = ((CxxVector::back((vp).bind_lvalue())).as_ptr() as *mut i32);
    (*last) += 1;
    assert!(
        (((CxxVector::element((&mut v15).bind_lvalue(), (0_usize)).read()) == (2))
            && ((CxxVector::element((&mut v15).bind_lvalue(), (2_usize)).read()) == (3)))
    );
    object!(v16, (CxxVector<i32>), |v16| Constructor::construct(
        (v16),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5, 6, 7, 8,]) as *const i32), 8)))
                .bind_parameter_object(),
        )
    ));
    object!(after_v16, (CxxVector<i32>), |after_v16| {
        Constructor::construct(
            (after_v16),
            (
                (&mut (CxxInitializerList::new((&mut ([0]) as *const i32), 1)))
                    .bind_parameter_object(),
            ),
        )
    });
    let mut inserted: RandomAccessIterator<i32> = {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_rvalue(
            (&mut v16).bind_lvalue(),
            (temporary!(
                __tmp_13,
                Constructor::construct(
                    (&raw mut __tmp_13),
                    ((temporary!(
                        __tmp_14,
                        Addition::addition(
                            (&raw mut __tmp_14),
                            (&mut (CxxVector::begin((&mut v16).bind_lvalue()))).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (7)).bind_rvalue(),
        )
    };
    (*((Indirection::indirection((&mut inserted).bind_lvalue_const())).as_ptr() as *mut i32)) += 1;
    let mut nine: i32 = 9;
    let mut inserted_copy: RandomAccessIterator<i32> = {
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v16).bind_lvalue(),
            (temporary!(
                __tmp_15,
                Constructor::construct(
                    (&raw mut __tmp_15),
                    ((&mut (CxxVector::begin((&mut v16).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut nine).bind_lvalue_const(),
        )
    };
    (*((Indirection::indirection((&mut inserted_copy).bind_lvalue_const())).as_ptr()
        as *mut i32)) += 1;
    assert!(
        ((((CxxVector::element((&mut v16).bind_lvalue(), (0_usize)).read()) == (10))
            && ((CxxVector::element((&mut v16).bind_lvalue(), (2_usize)).read()) == (8)))
            && ((CxxVector::element((&mut after_v16).bind_lvalue(), (0_usize)).read()) == (0)))
    );
    {
        let mut ints: [i32; 3] = [1, 2, 3];
        object!(longs, (CxxVector<i64>), |longs| Constructor::construct(
            (longs),
            (
                (&mut (CxxInitializerList::new((&mut ([10_i64, 20_i64,]) as *const i64), 2)))
                    .bind_parameter_object(),
            )
        ));
        let mut pos: RandomAccessIterator<i64> = {
            temporary!(__tmp_17: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_16,
                    Constructor::construct(
                        (&raw mut __tmp_16),
                        ((temporary!(
                            __tmp_17,
                            Addition::addition(
                                (&raw mut __tmp_17),
                                (&mut (CxxVector::begin((&mut longs).bind_lvalue())))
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
            )
        };
        assert!(
            (((((CxxVector::size((&mut longs).bind_lvalue_const())) == (5_usize))
                && ((Indirection::indirection((&mut pos).bind_lvalue_const()).read())
                    == (1_i64)))
                && ((CxxVector::element((&mut longs).bind_lvalue(), (3_usize)).read())
                    == (3_i64)))
                && ((CxxVector::element((&mut longs).bind_lvalue(), (4_usize)).read())
                    == (20_i64)))
        );
        object!(more, (CxxVector<i32>), |more| Constructor::construct(
            (more),
            (
                (&mut (CxxInitializerList::new((&mut ([4, 5,]) as *const i32), 2)))
                    .bind_parameter_object(),
            )
        ));
        {
            temporary!(__tmp_18: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_18,
                    Constructor::construct(
                        (&raw mut __tmp_18),
                        ((&mut (CxxVector::end((&mut longs).bind_lvalue()))).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (CxxVector::begin((&mut more).bind_lvalue()))).bind_parameter_object(),
                (&mut (CxxVector::end((&mut more).bind_lvalue()))).bind_parameter_object(),
            )
        };
        assert!(
            (((CxxVector::size((&mut longs).bind_lvalue_const())) == (7_usize))
                && ((CxxVector::element((&mut longs).bind_lvalue(), (6_usize)).read()) == (5_i64)))
        );
        object!(doubles, (CxxVector<f64>), |doubles| Constructor::construct(
            (doubles),
            ()
        ));
        {
            temporary!(__tmp_19: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut doubles).bind_lvalue(),
                (temporary!(
                    __tmp_19,
                    Constructor::construct(
                        (&raw mut __tmp_19),
                        ((&mut (CxxVector::begin((&mut doubles).bind_lvalue())))
                            .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                (&mut (ints.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
            )
        };
        assert!(
            (((CxxVector::size((&mut doubles).bind_lvalue_const())) == (2_usize))
                && ((CxxVector::element((&mut doubles).bind_lvalue(), (1_usize)).read())
                    == (2_f64)))
        );
        object!(wrapped, (CxxVector<Wrapped>), |wrapped| {
            Constructor::construct((wrapped), ())
        });
        {
            temporary!(__tmp_20: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut wrapped).bind_lvalue(),
                (temporary!(
                    __tmp_20,
                    Constructor::construct(
                        (&raw mut __tmp_20),
                        ((&mut (CxxVector::begin((&mut wrapped).bind_lvalue())))
                            .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                (&mut (ints.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
            )
        };
        assert!(
            (((CxxVector::size((&mut wrapped).bind_lvalue_const())) == (3_usize))
                && (((*((CxxVector::element((&mut wrapped).bind_lvalue(), (2_usize))).as_ptr()
                    as *mut Wrapped))
                    .v)
                    == (3)))
        );
        object!(same, (CxxVector<i32>), |same| Constructor::construct(
            (same),
            (
                (&mut (CxxInitializerList::new((&mut ([7,]) as *const i32), 1)))
                    .bind_parameter_object(),
            )
        ));
        {
            temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut same).bind_lvalue(),
                (temporary!(
                    __tmp_21,
                    Constructor::construct(
                        (&raw mut __tmp_21),
                        (
                            (&mut (CxxVector::begin((&mut same).bind_lvalue())))
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                (&mut (CxxVector::begin((&mut more).bind_lvalue()))).bind_parameter_object(),
                (&mut (CxxVector::end((&mut more).bind_lvalue()))).bind_parameter_object(),
            )
        };
        assert!(
            ((((CxxVector::size((&mut same).bind_lvalue_const())) == (3_usize))
                && ((CxxVector::element((&mut same).bind_lvalue(), (0_usize)).read()) == (4)))
                && ((CxxVector::element((&mut same).bind_lvalue(), (2_usize)).read()) == (7)))
        );
    }
    return 0;
}
impl Constructor<(LvalueRef<i32>,)> for Wrapped {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        Wrapped::constructor_1(__return, (*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Wrapped {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
