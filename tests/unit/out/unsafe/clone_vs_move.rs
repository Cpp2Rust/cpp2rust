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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Bar {
    pub w: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Foo {
    pub x: i32,
    pub y: *mut i32,
    pub z: *mut i32,
    pub a: [i32; 3],
    pub bar: Bar,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
    PrefixIncrement::prefix_increment((&mut x2).bind_lvalue());
    assert!(((x1) == (1)));
    assert!(((x2) == (2)));
    let mut x3: f64 = 3_f64;
    let mut x4: f64 = x3;
    PrefixIncrement::prefix_increment((&mut x4).bind_lvalue());
    assert!(((x3) == (3_f64)));
    assert!(((x4) == (4_f64)));
    let reference: *mut i32 = &mut x1;
    let mut x5: i32 = (*reference);
    PrefixIncrement::prefix_increment((&mut x5).bind_lvalue());
    assert!(((*reference) == (1)));
    assert!(((x5) == (2)));
    let mut pointer: *mut i32 = (&mut x1 as *mut i32);
    let mut x6: i32 = (*pointer);
    PrefixIncrement::prefix_increment((&mut x6).bind_lvalue());
    assert!(((*pointer) == (1)));
    assert!(((x6) == (2)));
    let mut other_pointer: *mut i32 = pointer;
    assert!(((other_pointer) == (pointer)));
    PrefixIncrement::prefix_increment((other_pointer).bind_lvalue());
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
    PrefixIncrement::prefix_increment((&mut f2.x).bind_lvalue());
    PrefixIncrement::prefix_increment((f2.y).bind_lvalue());
    assert!(((f2.x) == (2)));
    assert!(((*f2.y) == (3)));
    assert!(((f1.x) == (1)));
    assert!(((*f1.y) == (3)));
    PrefixIncrement::prefix_increment((f2.z).bind_lvalue());
    assert!(((*f2.y) == (4)));
    assert!(((f2.z) == (&mut x1 as *mut i32)));
    assert!(((*f2.z) == (4)));
    assert!(((*f1.y) == (4)));
    assert!(((f1.z) == (&mut x1 as *mut i32)));
    assert!(((*f1.z) == (4)));
    PrefixIncrement::prefix_increment((&mut f2.a[(0) as usize]).bind_lvalue());
    PrefixIncrement::prefix_increment((&mut f2.a[(1) as usize]).bind_lvalue());
    PrefixIncrement::prefix_increment((&mut f2.a[(2) as usize]).bind_lvalue());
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
    let mut v1: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                UnsafeCxxVector::push_back((&mut v1).bind_lvalue(), (&mut i).bind_lvalue_const());
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    let mut v2: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut v1).bind_lvalue_const());
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), (i as usize))) == (i))
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                PrefixIncrement::prefix_increment(
                    (&mut *UnsafeCxxVector::element((&mut v2).bind_lvalue(), (i as usize)))
                        .bind_lvalue(),
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), (i as usize)))
                        == ((i) + (1)))
                );
                assert!(
                    ((*UnsafeCxxVector::element((&mut v1).bind_lvalue(), (i as usize))) == (i))
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    let mut m1: UnsafeCxxVector<UnsafeCxxVector<i32>> = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<i32>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<i32>>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                UnsafeCxxVector::push_back_rvalue(
                    (&mut m1).bind_lvalue(),
                    (&mut {
                        {
                            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                                ZeroInitialization::zero_init();
                            Constructor::constructor(&raw mut __v, (10_usize,));
                            __v
                        }
                    })
                        .bind_rvalue(),
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    let mut m2: UnsafeCxxVector<UnsafeCxxVector<i32>> = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<i32>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<i32>>,
        > = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut m1).bind_lvalue_const());
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((UnsafeCxxVector::size(
                        (&mut *UnsafeCxxVector::element((&mut m1).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                assert!(
                    ((UnsafeCxxVector::size(
                        (&mut *UnsafeCxxVector::element((&mut m2).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (10)) {
                        'for_body: {
                            assert!(
                                ((*UnsafeCxxVector::element(
                                    (&mut *UnsafeCxxVector::element(
                                        (&mut m1).bind_lvalue(),
                                        (i as usize)
                                    ))
                                        .bind_lvalue(),
                                    (j as usize)
                                )) == (0))
                            );
                            assert!(
                                ((*UnsafeCxxVector::element(
                                    (&mut *UnsafeCxxVector::element(
                                        (&mut m2).bind_lvalue(),
                                        (i as usize)
                                    ))
                                        .bind_lvalue(),
                                    (j as usize)
                                )) == (0))
                            );
                        }
                        PrefixIncrement::prefix_increment((&mut j).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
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
                            PrefixIncrement::prefix_increment(
                                (&mut *UnsafeCxxVector::element(
                                    (&mut *UnsafeCxxVector::element(
                                        (&mut m2).bind_lvalue(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue(),
                                    (j as usize),
                                ))
                                    .bind_lvalue(),
                            );
                        }
                        PrefixIncrement::prefix_increment((&mut j).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((UnsafeCxxVector::size(
                        (&mut *UnsafeCxxVector::element((&mut m1).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                assert!(
                    ((UnsafeCxxVector::size(
                        (&mut *UnsafeCxxVector::element((&mut m2).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    )) == (10_usize))
                );
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (10)) {
                        'for_body: {
                            assert!(
                                ((*UnsafeCxxVector::element(
                                    (&mut *UnsafeCxxVector::element(
                                        (&mut m1).bind_lvalue(),
                                        (i as usize)
                                    ))
                                        .bind_lvalue(),
                                    (j as usize)
                                )) == (0))
                            );
                            assert!(
                                ((*UnsafeCxxVector::element(
                                    (&mut *UnsafeCxxVector::element(
                                        (&mut m2).bind_lvalue(),
                                        (i as usize)
                                    ))
                                        .bind_lvalue(),
                                    (j as usize)
                                )) == (1))
                            );
                        }
                        PrefixIncrement::prefix_increment((&mut j).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    let mut map1: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                (*map1.subscript(&i, || 0_i32)) = i;
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    let mut map2: UnsafeMap<i32, (i32, i32)> = copy_constructed(&mut map1);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(((*map2.subscript(&i, || 0_i32)) == (i)));
                PrefixIncrement::prefix_increment(
                    (&mut (*map2.subscript(&i, || 0_i32))).bind_lvalue(),
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(((*map1.subscript(&i, || 0_i32)) == (i)));
                assert!(((*map2.subscript(&i, || 0_i32)) == ((i) + (1))));
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    let mut pair1: (i32, i32) = (1, 2);
    let mut pair2: (i32, i32) = (
        copy_constructed(&raw const (*&mut pair1).0),
        copy_constructed(&raw const (*&mut pair1).1),
    );
    pair2.0 = ((pair2.0) * (10));
    pair2.1 = ((pair2.1) * (10));
    assert!(((pair2.0) == (10)));
    assert!(((pair2.1) == (20)));
    assert!(((pair1.0) == (1)));
    assert!(((pair1.1) == (2)));
    let mut pair3: (UnsafeCxxVector<i32>, i32) = (
        {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, (0_usize,));
            __v
        },
        0,
    );
    let mut pair4: (UnsafeCxxVector<i32>, i32) = (
        copy_constructed(&raw const (*&mut pair3).0),
        copy_constructed(&raw const (*&mut pair3).1),
    );
    UnsafeCxxVector::push_back_rvalue((&mut pair4.0).bind_lvalue(), (&mut 1).bind_rvalue());
    pair4.1 = 1;
    assert!(((UnsafeCxxVector::size((&mut pair4.0).bind_lvalue_const())) == (1_usize)));
    assert!(((pair4.1) == (1)));
    assert!(((UnsafeCxxVector::size((&mut pair3.0).bind_lvalue_const())) == (0_usize)));
    assert!(((pair3.1) == (0)));
    let mut s1: Vec<libc::c_char> = vec![('a' as libc::c_char); (3_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect();
    let mut s2: Vec<libc::c_char> = s1.clone();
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
    PrefixIncrement::prefix_increment((&mut b2.w).bind_lvalue());
    assert!(((b1.w) == (1)));
    assert!(((b2.w) == (2)));
    let mut v4: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        CopyAssignable::copy_assign(
            (&mut v4).bind_lvalue().as_ptr(),
            (&mut v2).bind_lvalue_const(),
        );
        &mut *(&mut v4).bind_lvalue().as_ptr()
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element((&mut v4).bind_lvalue(), (i as usize)))
                        == ((i) + (1)))
                );
                PrefixIncrement::prefix_increment(
                    (&mut *UnsafeCxxVector::element((&mut v4).bind_lvalue(), (i as usize)))
                        .bind_lvalue(),
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element((&mut v4).bind_lvalue(), (i as usize)))
                        == ((i) + (2)))
                );
                assert!(
                    ((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), (i as usize)))
                        == ((i) + (1)))
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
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
    PrefixIncrement::prefix_increment((r2.b).bind_lvalue());
    assert!(((ra) == (10)));
    assert!(((rb) == (3)));
    assert!(((*r1.a) == (10)));
    assert!(((*r1.b) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
