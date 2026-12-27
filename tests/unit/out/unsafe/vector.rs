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
pub unsafe fn assign_lists_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_1: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            CxxVector::assign_list(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        (temporary!(
                            __tmp_1 = [(*(v).element((1_usize))), (*(v).element((0_usize))), 7,]
                        ) as *const i32),
                        3
                    )
                ))
                .bind_parameter_object(),
            );
        }
    };
    assert!(
        ((((((v).size()) == (3_usize)) && ((*(v).element((0_usize))) == (2)))
            && ((*(v).element((1_usize))) == (1)))
            && ((*(v).element((2_usize))) == (7)))
    );
    let assigned: *mut CxxVector<i32> = {
        temporary!(__tmp_3: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            CxxVector::assign_list(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_2 =
                        CxxInitializerList::new((temporary!(__tmp_3 = [5, 6,]) as *const i32), 2)
                ))
                .bind_parameter_object(),
            );
            &raw mut (v)
        }
    };
    CxxVector::push_back((assigned).bind_lvalue(), (8));
    assert!(((((v).size()) == (3_usize)) && ((*(v).element((2_usize))) == (8))));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assign_lists_2();
    object!(v1, (CxxVector<i32>), |v1| Constructor::construct((v1), ()));
    assert!((((v1).size()) == (0_usize)));
    assert!(((v1).empty()));
    CxxVector::push_back((&mut v1).bind_lvalue(), (1));
    assert!((!((v1).empty())));
    CxxVector::pop_back((&mut v1).bind_lvalue());
    assert!(((v1).empty()));
    let mut s1: usize = (v1).size();
    CxxVector::resize((&mut v1).bind_lvalue(), (100_usize));
    assert!((((v1).size()) == (100_usize)));
    assert!(((*(v1).element((99_usize))) == (0)));
    (*(v1).element((0_usize))) = 40;
    (*(v1).element((99_usize))) = 50;
    assert!(((*(v1).element((0_usize))) == (40)));
    assert!(((*(v1).element((99_usize))) == (50)));
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct((v2), ()));
    assert!((((v2).size()) == (0_usize)));
    CxxVector::push_back((&mut v2).bind_lvalue(), (1));
    CxxVector::push_back((&mut v2).bind_lvalue(), (2));
    CxxVector::push_back((&mut v2).bind_lvalue(), (3));
    assert!((((v2).size()) == (3_usize)));
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_4,
                Constructor::construct(
                    (&raw mut __tmp_4),
                    ((&mut ((v2).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!((((v2).size()) == (2_usize)));
    assert!(((*(v2).element((0_usize))) == (2)));
    assert!(((*(v2).element((1_usize))) == (3)));
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_5,
                Constructor::construct(
                    (&raw mut __tmp_5),
                    ((&mut ((v2).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (100),
        )
    };
    {
        temporary!(__tmp_6: CxxVector<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_6,
                Constructor::construct((&raw mut __tmp_6), ((&mut v2).bind_lvalue_const(),))
            );
            copy_0(ParameterObject::bind(&mut __tmp_6))
        })
    };
    assert!((((v2).size()) == (3_usize)));
    assert!(((*(v2).element((0_usize))) == (100)));
    assert!(((*(v2).element((1_usize))) == (2)));
    assert!(((*(v2).element((2_usize))) == (3)));
    let mut x: i32 = 7;
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_7,
                Constructor::construct(
                    (&raw mut __tmp_7),
                    ((temporary!(
                        __tmp_8,
                        Addition::addition(
                            (&raw mut __tmp_8),
                            (&mut ((v2).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (x),
        )
    };
    assert!((((v2).size()) == (4_usize)));
    assert!(((*(v2).element((0_usize))) == (100)));
    assert!(((*(v2).element((1_usize))) == (7)));
    assert!(((*(v2).element((2_usize))) == (2)));
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_9,
                Constructor::construct(
                    (&raw mut __tmp_9),
                    ((&mut ((v2).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            (&mut (9)).bind_lvalue_const(),
        )
    };
    assert!((((v2).size()) == (6_usize)));
    assert!(((*(v2).element((4_usize))) == (9)));
    assert!(((*(v2).element((5_usize))) == (9)));
    {
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_list(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_10,
                Constructor::construct(
                    (&raw mut __tmp_10),
                    ((temporary!(
                        __tmp_11,
                        Addition::addition(
                            (&raw mut __tmp_11),
                            (&mut ((v2).begin())).bind_lvalue_const(),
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
    assert!((((v2).size()) == (9_usize)));
    assert!(((*(v2).element((1_usize))) == (7)));
    assert!(((*(v2).element((2_usize))) == (11)));
    assert!(((*(v2).element((3_usize))) == (12)));
    assert!(((*(v2).element((4_usize))) == (13)));
    assert!(((*(v2).element((5_usize))) == (2)));
    assert!(((*(v2).element((8_usize))) == (9)));
    object!(src, (CxxVector<i32>), |src| Constructor::construct(
        (src),
        (
            (&mut (CxxInitializerList::new((&mut ([21, 22,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_12,
                Constructor::construct(
                    (&raw mut __tmp_12),
                    ((&mut ((v2).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut ((src).begin())).bind_parameter_object(),
            (&mut ((src).end())).bind_parameter_object(),
        )
    };
    assert!((((v2).size()) == (11_usize)));
    assert!(((*(v2).element((0_usize))) == (21)));
    assert!(((*(v2).element((1_usize))) == (22)));
    assert!(((*(v2).element((2_usize))) == (100)));
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_13,
                Constructor::construct(
                    (&raw mut __tmp_13),
                    ((&mut ((v2).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v2).bind_lvalue(),
            (temporary!(
                __tmp_14,
                Constructor::construct(
                    (&raw mut __tmp_14),
                    ((&mut ((v2).begin())).bind_lvalue_const(),)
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
                    temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    CxxVector::erase(
                        (&mut v2).bind_lvalue(),
                        (temporary!(
                            __tmp_15,
                            Constructor::construct(
                                (&raw mut __tmp_15),
                                ((temporary!(
                                    __tmp_16,
                                    Addition::addition(
                                        (&raw mut __tmp_16),
                                        (&mut ((v2).begin())).bind_lvalue_const(),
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
    assert!((((v2).size()) == (3_usize)));
    assert!(((*(v2).element((0_usize))) == (100)));
    assert!(((*(v2).element((1_usize))) == (2)));
    assert!(((*(v2).element((2_usize))) == (3)));
    let mut s2: usize = (v2).size();
    object!(v3, (CxxVector<i32>), |v3| Constructor::construct(
        (v3),
        ((100_usize), (&mut (1)).bind_lvalue_const())
    ));
    assert!((((v3).size()) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(((*(v3).element((i as usize))) == (1)));
            }
            i.prefix_inc();
        }
    }
    object!(v4, (CxxVector<*mut i32>), |v4| Constructor::construct(
        (v4),
        ((100_usize),)
    ));
    assert!((((v4).size()) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((v4).size())) {
            'for_body: {
                assert!(((*(v4).element((i as usize))).is_null()));
            }
            i.prefix_inc();
        }
    }
    object!(v5, (CxxVector<*const i32>), |v5| Constructor::construct(
        (v5),
        ((100_usize),)
    ));
    assert!((((v5).size()) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((v5).size())) {
            'for_body: {
                assert!(((*(v5).element((i as usize))).is_null()));
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64>), |v6| Constructor::construct(
        (v6),
        ((s2), (&mut (2_f64)).bind_lvalue_const())
    ));
    assert!((((v6).size()) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(((*(v6).element((i as usize))) == (2_f64)));
            }
            i.prefix_inc();
        }
    }
    object!(v7, (CxxVector<(*const i32, i32)>), |v7| {
        Constructor::construct((v7), ((200_usize),))
    });
    assert!((((v7).size()) == (200_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (200_u32)) {
            'for_body: {
                assert!(
                    ((((*(v7).element((i as usize))).0).is_null())
                        && (((*(v7).element((i as usize))).1) == (0)))
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = ((v6).data()).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = (v3).data();
    assert!(((*p2) == (1)));
    assert!(((*(v3).element((0_usize))) == (1)));
    assert!(((*(v3).element((1_usize))) == (1)));
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(((*(v3).element((0_usize))) == (99)));
    assert!(((*(v3).element((1_usize))) == (1)));
    p2.prefix_inc();
    (*p2) = 98;
    assert!(((*(v3).element((0_usize))) == (99)));
    assert!(((*(v3).element((1_usize))) == (98)));
    assert!((((v3).capacity()) == (100_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!((((v3).capacity()) == (200_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (50_usize));
    assert!((((v3).capacity()) == (200_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!((((v3).capacity()) == (200_usize)));
    assert!((((v3).size()) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (201_usize));
    assert!((((v3).capacity()) == (201_usize)));
    assert!((((v3).size()) == (100_usize)));
    assert!(((*(v2).back()) == (3)));
    assert!(((*(v3).back()) == (1)));
    assert!(((*(v4).back()).is_null()));
    assert!(((*(v5).back()).is_null()));
    assert!(((*(v6).back()) == (2_f64)));
    let ref0: *mut f64 = &mut *(v6).back();
    (*ref0) = 5_f64;
    assert!(((*(v6).back()) == (5_f64)));
    let mut x0: f64 = (*(v6).back());
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(((*(v6).back()) == (5_f64)));
    let mut idx: i32 = 0;
    assert!(((*(v6).at((idx as usize))) == (2_f64)));
    assert!(((*(v6).at(((s2).wrapping_sub(1_usize)))) == (5_f64)));
    let ref1: *mut f64 = &mut *(v6).at(((s2).wrapping_sub(1_usize)));
    (*ref1) += 1.5_f64;
    assert!(((*(v6).at(((s2).wrapping_sub(1_usize)))) == (6.5_f64)));
    let mut x1: f64 = (*(v6).at(((s2).wrapping_sub(1_usize))));
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(((*(v6).at(((s2).wrapping_sub(1_usize)))) == (6.5_f64)));
    assert!(
        ((((s1).wrapping_add(s2)).wrapping_add(((*(v2).at((0_usize))) as usize))) == (103_usize))
    );
    let mut a: S = S { x: 1 };
    let mut pa: *mut S = (&mut a as *mut S);
    object!(v8, (CxxVector<*const *mut S>), |v8| Constructor::construct(
        (v8),
        ()
    ));
    CxxVector::push_back(
        (&mut v8).bind_lvalue(),
        ((&mut pa as *mut *mut S).cast_const()),
    );
    assert!((((*(*(*(v8).element((0_usize))))).x) == (1)));
    let mut ppa: *mut *mut S = (&mut pa as *mut *mut S);
    object!(v9, (CxxVector<*mut *mut *mut S>), |v9| {
        Constructor::construct((v9), ())
    });
    CxxVector::push_back((&mut v9).bind_lvalue(), (&mut ppa as *mut *mut *mut S));
    (*(*(*(*(v9).element((0_usize)))))).x = 2;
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
        ((((((v10).size()) == (1_usize)) && ((*(v10).element((0_usize))) == (4)))
            && (((v11).size()) == (3_usize)))
            && ((*(v11).element((2_usize))) == (3)))
    );
    object!(foo, Foo::constructor_1());
    CxxVector::push_back((&mut foo.a).bind_lvalue(), (5));
    CxxVector::push_back((&mut foo.b).bind_lvalue(), (6));
    CxxVector::push_back((&mut foo.b).bind_lvalue(), (7));
    Swappable::swap((&mut foo.a).bind_lvalue(), (&mut foo.b).bind_lvalue());
    assert!(
        (((((foo.a).size()) == (2_usize)) && ((*(foo.a).element((1_usize))) == (7)))
            && ((*(foo.b).element((0_usize))) == (5)))
    );
    exchange_1(LvalueRef::bind(&mut foo.a), LvalueRef::bind(&mut v10));
    assert!(
        (((((foo.a).size()) == (1_usize)) && ((*(foo.a).element((0_usize))) == (4)))
            && ((*(v10).element((1_usize))) == (7)))
    );
    object!(v12, (CxxVector<i32>), |v12| Constructor::construct(
        (v12),
        ()
    ));
    let mut moved: i32 = 5;
    CxxVector::push_back((&mut v12).bind_lvalue(), (moved));
    assert!((((*(v12).element((0_usize))) == (5)) && ((moved) == (5))));
    object!(v13, (CxxVector<*mut i32>), |v13| Constructor::construct(
        (v13),
        ()
    ));
    let mut moved_ptr: *mut i32 = (&mut moved as *mut i32);
    CxxVector::push_back((&mut v13).bind_lvalue(), (moved_ptr));
    assert!(
        (((*(v13).element((0_usize))) == (&mut moved as *mut i32))
            && ((moved_ptr) == (&mut moved as *mut i32)))
    );
    object!(v14, (CxxVector<i32>), |v14| Constructor::construct(
        (v14),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    (*(v14).at((0_usize))) = ((*(v14).at((1_usize))) + (*(v14).back()));
    (*(v14).front()) += 1;
    assert!((((*(v14).element((0_usize))) == (6)) && ((*(v14).at((2_usize))) == (3))));
    object!(v15, (CxxVector<i32>), |v15| Constructor::construct(
        (v15),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let front: *mut i32 = &mut *(v15).front();
    (*front) += 1;
    let mut vp: *mut CxxVector<i32> = (&mut v15 as *mut CxxVector<i32>);
    (*(*vp).back()) = (*(*vp).at((0_usize)));
    let mut last: *mut i32 = (&mut *(*vp).back());
    (*last) += 1;
    assert!((((*(v15).element((0_usize))) == (2)) && ((*(v15).element((2_usize))) == (3))));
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
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v16).bind_lvalue(),
            (temporary!(
                __tmp_17,
                Constructor::construct(
                    (&raw mut __tmp_17),
                    ((temporary!(
                        __tmp_18,
                        Addition::addition(
                            (&raw mut __tmp_18),
                            (&mut ((v16).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (7),
        )
    };
    (*((Indirection::indirection((&mut inserted).bind_lvalue_const())).as_ptr() as *mut i32)) += 1;
    let mut nine: i32 = 9;
    let mut inserted_copy: RandomAccessIterator<i32> = {
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v16).bind_lvalue(),
            (temporary!(
                __tmp_19,
                Constructor::construct(
                    (&raw mut __tmp_19),
                    ((&mut ((v16).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (nine),
        )
    };
    (*((Indirection::indirection((&mut inserted_copy).bind_lvalue_const())).as_ptr()
        as *mut i32)) += 1;
    assert!(
        ((((*(v16).element((0_usize))) == (10)) && ((*(v16).element((2_usize))) == (8)))
            && ((*(after_v16).element((0_usize))) == (0)))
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
            temporary!(__tmp_21: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_20: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_20,
                    Constructor::construct(
                        (&raw mut __tmp_20),
                        ((temporary!(
                            __tmp_21,
                            Addition::addition(
                                (&raw mut __tmp_21),
                                (&mut ((longs).begin())).bind_lvalue_const(),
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
            ((((((longs).size()) == (5_usize))
                && ((*((Indirection::indirection((&mut pos).bind_lvalue_const())).as_ptr()
                    as *mut i64))
                    == (1_i64)))
                && ((*(longs).element((3_usize))) == (3_i64)))
                && ((*(longs).element((4_usize))) == (20_i64)))
        );
        object!(more, (CxxVector<i32>), |more| Constructor::construct(
            (more),
            (
                (&mut (CxxInitializerList::new((&mut ([4, 5,]) as *const i32), 2)))
                    .bind_parameter_object(),
            )
        ));
        {
            temporary!(__tmp_22: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_22,
                    Constructor::construct(
                        (&raw mut __tmp_22),
                        ((&mut ((longs).end())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut ((more).begin())).bind_parameter_object(),
                (&mut ((more).end())).bind_parameter_object(),
            )
        };
        assert!(((((longs).size()) == (7_usize)) && ((*(longs).element((6_usize))) == (5_i64))));
        object!(doubles, (CxxVector<f64>), |doubles| Constructor::construct(
            (doubles),
            ()
        ));
        {
            temporary!(__tmp_23: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut doubles).bind_lvalue(),
                (temporary!(
                    __tmp_23,
                    Constructor::construct(
                        (&raw mut __tmp_23),
                        ((&mut ((doubles).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                (&mut (ints.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
            )
        };
        assert!(
            ((((doubles).size()) == (2_usize)) && ((*(doubles).element((1_usize))) == (2_f64)))
        );
        object!(wrapped, (CxxVector<Wrapped>), |wrapped| {
            Constructor::construct((wrapped), ())
        });
        {
            temporary!(__tmp_24: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut wrapped).bind_lvalue(),
                (temporary!(
                    __tmp_24,
                    Constructor::construct(
                        (&raw mut __tmp_24),
                        ((&mut ((wrapped).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                (&mut (ints.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
            )
        };
        assert!(
            ((((wrapped).size()) == (3_usize)) && (((*(wrapped).element((2_usize))).v) == (3)))
        );
        object!(same, (CxxVector<i32>), |same| Constructor::construct(
            (same),
            (
                (&mut (CxxInitializerList::new((&mut ([7,]) as *const i32), 1)))
                    .bind_parameter_object(),
            )
        ));
        {
            temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut same).bind_lvalue(),
                (temporary!(
                    __tmp_25,
                    Constructor::construct(
                        (&raw mut __tmp_25),
                        ((&mut ((same).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut ((more).begin())).bind_parameter_object(),
                (&mut ((more).end())).bind_parameter_object(),
            )
        };
        assert!(
            (((((same).size()) == (3_usize)) && ((*(same).element((0_usize))) == (4)))
                && ((*(same).element((2_usize))) == (7)))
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
