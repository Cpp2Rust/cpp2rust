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
pub struct Bar {
    pub w: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Foo {
    pub x: i32,
    pub y: *mut i32,
    pub z: *mut i32,
    pub a: [i32; 3],
    pub bar: Bar,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Refs {
    pub a: *mut i32,
    pub b: *mut i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 1;
    let mut x2: i32 = x1;
    x2.prefix_inc();
    assert!(((x1) == (1)));
    assert!(((x2) == (2)));
    let mut x3: f64 = 3_f64;
    let mut x4: f64 = x3;
    x4.prefix_inc();
    assert!(((x3) == (3_f64)));
    assert!(((x4) == (4_f64)));
    let reference: *mut i32 = &mut x1;
    let mut x5: i32 = (*reference);
    x5.prefix_inc();
    assert!(((*reference) == (1)));
    assert!(((x5) == (2)));
    let mut pointer: *mut i32 = (&mut x1 as *mut i32);
    let mut x6: i32 = (*pointer);
    x6.prefix_inc();
    assert!(((*pointer) == (1)));
    assert!(((x6) == (2)));
    let mut other_pointer: *mut i32 = pointer;
    assert!(((other_pointer) == (pointer)));
    (*other_pointer).prefix_inc();
    assert!(((*other_pointer) == (*pointer)));
    let mut f1: Foo = Foo {
        x: 1,
        y: &mut x1,
        z: (&mut x1 as *mut i32),
        a: [0, 1, 2],
        bar: Bar { w: 10 },
    };
    assert!(((f1.x) == (1)));
    assert!(((*f1.y) == (2)));
    assert!(((f1.z) == (&mut x1 as *mut i32)));
    assert!(((*f1.z) == (2)));
    let mut f2: Foo = f1;
    f2.x.prefix_inc();
    (*f2.y).prefix_inc();
    assert!(((f2.x) == (2)));
    assert!(((*f2.y) == (3)));
    assert!(((f1.x) == (1)));
    assert!(((*f1.y) == (3)));
    (*f2.z).prefix_inc();
    assert!(((*f2.y) == (4)));
    assert!(((f2.z) == (&mut x1 as *mut i32)));
    assert!(((*f2.z) == (4)));
    assert!(((*f1.y) == (4)));
    assert!(((f1.z) == (&mut x1 as *mut i32)));
    assert!(((*f1.z) == (4)));
    f2.a[(0) as usize].prefix_inc();
    f2.a[(1) as usize].prefix_inc();
    f2.a[(2) as usize].prefix_inc();
    assert!(((f2.a[(0) as usize]) == (1)));
    assert!(((f2.a[(1) as usize]) == (2)));
    assert!(((f2.a[(2) as usize]) == (3)));
    assert!(((f1.a[(0) as usize]) == (0)));
    assert!(((f1.a[(1) as usize]) == (1)));
    assert!(((f1.a[(2) as usize]) == (2)));
    f2.bar.w = 20;
    assert!(((f2.bar.w) == (20)));
    assert!(((f1.bar.w) == (10)));
    let mut N: i32 = 5;
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                CxxVector::push_back((&mut v1).bind_lvalue(), (&mut i).bind_lvalue_const());
            }
            i.prefix_inc();
        }
    }
    object!(v2, (CxxVector<i32>), |v2| {
        CopyConstructible::copy_constructor((v2), (&mut v1).bind_lvalue_const())
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v2).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == (i))
                );
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                (*((CxxVector::element((&mut v2).bind_lvalue(), (i as usize)).bind_lvalue())
                    .as_ptr() as *mut i32))
                    .prefix_inc();
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v2).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == ((i) + (1)))
                );
                assert!(
                    ((*((CxxVector::element((&mut v1).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == (i))
                );
            }
            i.prefix_inc();
        }
    }
    object!(m1, (CxxVector<CxxVector<i32>>), |m1| {
        DefaultConstructible::default_constructor((m1))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                {
                    temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
                    CxxVector::push_back_rvalue(
                        (&mut m1).bind_lvalue(),
                        (temporary!(
                            __tmp_0,
                            Constructor::constructor((&raw mut __tmp_0), ((10_usize),))
                        ))
                        .bind_rvalue(),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    object!(m2, (CxxVector<CxxVector<i32>>), |m2| {
        CopyConstructible::copy_constructor((m2), (&mut m1).bind_lvalue_const())
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((CxxVector::size(
                        ((CxxVector::element((&mut m1).bind_lvalue(), (i as usize)).bind_lvalue())
                            .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                assert!(
                    ((CxxVector::size(
                        ((CxxVector::element((&mut m2).bind_lvalue(), (i as usize)).bind_lvalue())
                            .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (10)) {
                        'for_body: {
                            assert!(
                                ((*((CxxVector::element(
                                    ((CxxVector::element((&mut m1).bind_lvalue(), (i as usize))
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut CxxVector<i32>)
                                        .bind_lvalue(),
                                    (j as usize)
                                )
                                .bind_lvalue())
                                .as_ptr() as *mut i32))
                                    == (0))
                            );
                            assert!(
                                ((*((CxxVector::element(
                                    ((CxxVector::element((&mut m2).bind_lvalue(), (i as usize))
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut CxxVector<i32>)
                                        .bind_lvalue(),
                                    (j as usize)
                                )
                                .bind_lvalue())
                                .as_ptr() as *mut i32))
                                    == (0))
                            );
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (10)) {
                        'for_body: {
                            (*((CxxVector::element(
                                ((CxxVector::element((&mut m2).bind_lvalue(), (i as usize))
                                    .bind_lvalue())
                                .as_ptr() as *mut CxxVector<i32>)
                                    .bind_lvalue(),
                                (j as usize),
                            )
                            .bind_lvalue())
                            .as_ptr() as *mut i32))
                                .postfix_inc();
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((CxxVector::size(
                        ((CxxVector::element((&mut m1).bind_lvalue(), (i as usize)).bind_lvalue())
                            .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                assert!(
                    ((CxxVector::size(
                        ((CxxVector::element((&mut m2).bind_lvalue(), (i as usize)).bind_lvalue())
                            .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (10)) {
                        'for_body: {
                            assert!(
                                ((*((CxxVector::element(
                                    ((CxxVector::element((&mut m1).bind_lvalue(), (i as usize))
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut CxxVector<i32>)
                                        .bind_lvalue(),
                                    (j as usize)
                                )
                                .bind_lvalue())
                                .as_ptr() as *mut i32))
                                    == (0))
                            );
                            assert!(
                                ((*((CxxVector::element(
                                    ((CxxVector::element((&mut m2).bind_lvalue(), (i as usize))
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut CxxVector<i32>)
                                        .bind_lvalue(),
                                    (j as usize)
                                )
                                .bind_lvalue())
                                .as_ptr() as *mut i32))
                                    == (1))
                            );
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    let mut map1: Map<i32, (i32, i32)> = Map::new();
    let _dtor_map1 = std::mem::DropGuard::new(&raw mut map1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                (*(((map1).subscript(&(i), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = i;
            }
            i.prefix_inc();
        }
    }
    object!(map2, (Map<i32, (i32, i32)>), |map2| {
        CopyConstructible::copy_constructor((map2), (&raw const *(&mut map1)).bind_lvalue_const())
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*(((map2).subscript(&(i), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
                        == (i))
                );
                (*(((map2).subscript(&(i), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
                    .prefix_inc();
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*(((map1).subscript(&(i), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
                        == (i))
                );
                assert!(
                    ((*(((map2).subscript(&(i), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
                        == ((i) + (1)))
                );
            }
            i.prefix_inc();
        }
    }
    let mut pair1: (i32, i32) = ((1), (2));
    object!(pair2, ((i32, i32)), |pair2| {
        CopyConstructible::copy_constructor(
            &raw mut (*(pair2)).0,
            (&raw const (*(&mut pair1).bind_lvalue_const().as_const_ptr()).0).bind_lvalue_const(),
        );
        CopyConstructible::copy_constructor(
            &raw mut (*(pair2)).1,
            (&raw const (*(&mut pair1).bind_lvalue_const().as_const_ptr()).1).bind_lvalue_const(),
        );
    });
    (*(((&raw const (*(&mut pair2 as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
        as *mut i32)) = ((*(((&raw const (*(&mut pair2 as *const (i32, i32))).0)
        .bind_lvalue_const())
    .as_ptr() as *mut i32))
        * (10));
    (*(((&raw const (*(&mut pair2 as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
        as *mut i32)) = ((*(((&raw const (*(&mut pair2 as *const (i32, i32))).1)
        .bind_lvalue_const())
    .as_ptr() as *mut i32))
        * (10));
    assert!(
        ((*(((&raw const (*(&mut pair2 as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (10))
    );
    assert!(
        ((*(((&raw const (*(&mut pair2 as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (20))
    );
    assert!(
        ((*(((&raw const (*(&mut pair1 as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (1))
    );
    assert!(
        ((*(((&raw const (*(&mut pair1 as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (2))
    );
    let mut pair3: (CxxVector<i32>, i32) = (
        ({
            let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
            Constructor::constructor((&raw mut __v), ((0_usize),));
            __v
        }),
        (0),
    );
    let _dtor_pair3 = std::mem::DropGuard::new(&raw mut pair3, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(pair4, ((CxxVector<i32>, i32)), |pair4| {
        CopyConstructible::copy_constructor(
            &raw mut (*(pair4)).0,
            (&raw const (*(&mut pair3).bind_lvalue_const().as_const_ptr()).0).bind_lvalue_const(),
        );
        CopyConstructible::copy_constructor(
            &raw mut (*(pair4)).1,
            (&raw const (*(&mut pair3).bind_lvalue_const().as_const_ptr()).1).bind_lvalue_const(),
        );
    });
    CxxVector::push_back_rvalue(
        (&mut (*(((&raw const (*(&mut pair4 as *const (CxxVector<i32>, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut CxxVector<i32>)))
            .bind_lvalue(),
        (&mut (1)).bind_rvalue(),
    );
    (*(((&raw const (*(&mut pair4 as *const (CxxVector<i32>, i32))).1).bind_lvalue_const()).as_ptr()
        as *mut i32)) = 1;
    assert!(
        ((CxxVector::size(
            (&mut (*(((&raw const (*(&mut pair4 as *const (CxxVector<i32>, i32))).0)
                .bind_lvalue_const())
            .as_ptr() as *mut CxxVector<i32>)))
                .bind_lvalue_const()
        )) == (1_usize))
    );
    assert!(
        ((*(((&raw const (*(&mut pair4 as *const (CxxVector<i32>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (1))
    );
    assert!(
        ((CxxVector::size(
            (&mut (*(((&raw const (*(&mut pair3 as *const (CxxVector<i32>, i32))).0)
                .bind_lvalue_const())
            .as_ptr() as *mut CxxVector<i32>)))
                .bind_lvalue_const()
        )) == (0_usize))
    );
    assert!(
        ((*(((&raw const (*(&mut pair3 as *const (CxxVector<i32>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (0))
    );
    let mut s1: Vec<libc::c_char> = vec![('a' as libc::c_char); (3_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect();
    let _dtor_s1 = std::mem::DropGuard::new(&raw mut s1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut s2: Vec<libc::c_char> = (s1).clone();
    let _dtor_s2 = std::mem::DropGuard::new(&raw mut s2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    s2[(0_usize)] = ('b' as libc::c_char);
    s2[(1_usize)] = ('b' as libc::c_char);
    s2[(2_usize)] = ('b' as libc::c_char);
    assert!(((s2[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((s2[(1_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((s2[(2_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((s1[(0_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((s1[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((s1[(2_usize)] as i32) == (('a' as libc::c_char) as i32)));
    let mut b1: Bar = Bar { w: 1 };
    let mut b2: Bar = Bar { w: 2 };
    b2 = b1;
    b2.w.postfix_inc();
    assert!(((b1.w) == (1)));
    assert!(((b2.w) == (2)));
    object!(v4, (CxxVector<i32>), |v4| {
        DefaultConstructible::default_constructor((v4))
    });
    CopyAssignable::copy_assign((&mut v4).bind_lvalue(), (&mut v2).bind_lvalue_const());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v4).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == ((i) + (1)))
                );
                (*((CxxVector::element((&mut v4).bind_lvalue(), (i as usize)).bind_lvalue())
                    .as_ptr() as *mut i32))
                    .prefix_inc();
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*((CxxVector::element((&mut v4).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == ((i) + (2)))
                );
                assert!(
                    ((*((CxxVector::element((&mut v2).bind_lvalue(), (i as usize)).bind_lvalue())
                        .as_ptr() as *mut i32))
                        == ((i) + (1)))
                );
            }
            i.prefix_inc();
        }
    }
    let mut ra: i32 = 1;
    let mut rb: i32 = 2;
    let mut r1: Refs = Refs {
        a: &mut ra,
        b: &mut rb,
    };
    let mut r2: Refs = r1;
    (*r2.a) = 10;
    (*r2.b).prefix_inc();
    assert!(((ra) == (10)));
    assert!(((rb) == (3)));
    assert!(((*r1.a) == (10)));
    assert!(((*r1.b) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
