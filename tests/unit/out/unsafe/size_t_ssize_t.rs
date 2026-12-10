#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn add_sizes_0(mut a: usize, mut b: usize) -> usize {
    return (a).wrapping_add(b);
}
pub unsafe fn take_ulong_1(mut x: u64) -> u64 {
    return x;
}
pub unsafe fn sub_signed_2(mut a: isize, mut b: isize) -> isize {
    return ((a) - (b));
}
pub unsafe fn size_t_in_rules_3() {
    let mut s: [usize; 2] = [1_usize, 2_usize];
    Swappable::swap(
        ((&mut s[(0) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut s[(1) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    Swappable::swap(
        ((&mut a as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut b as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    assert!(((s[(0) as usize]) == (2_usize)) && ((a) == (2_usize)));
    let mut src: [i32; 3] = [1, 2, 3];
    let mut dst: [usize; 3] = [0_usize; 3];
    {
        let mut __tmp_0 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __first = src.as_mut_ptr();
        let mut __out = (dst.as_mut_ptr() as *mut usize).cast::<u64>();
        while NotEqualComparable::is_not_equal(
            (&__first).bind_lvalue_const(),
            (&__tmp_0).bind_lvalue_const(),
        ) {
            {
                let (__lhs, __arg0) = (
                    Indirection::indirection((&__out).bind_lvalue_const()).as_ptr(),
                    Indirection::indirection((&__first).bind_lvalue_const()).as_ptr(),
                );
                (*__lhs) = ((*__arg0) as u64);
            };
            PrefixIncrement::prefix_increment((&raw mut __first).bind_lvalue());
            PrefixIncrement::prefix_increment((&raw mut __out).bind_lvalue());
        }
        __out
    };
    assert!(((dst[(2) as usize]) == (3_usize)));
    let mut ar: [u64; 3] = [1_u64, 2_u64, 3_u64];
    object!(ar2, [u64; 3], |ar2| CopyConstructible::copy_constructor(
        (ar2),
        (&raw const *&mut ar).bind_lvalue_const()
    ));
    {
        for __i in 0..3 {
            assign!(ar2[__i] = ar[__i]);
        }
    };
    object!(ar3, [u64; 3], |ar3| for __i in 0..3 {
        MoveConstructible::move_constructor(
            &raw mut (*(ar3))[__i],
            (&raw mut ar2[__i]).bind_rvalue(),
        );
    });
    {
        for __i in 0..3 {
            assign!(ar3[__i] = RvalueRef(ar[__i]));
        }
    };
    assert!(((ar3[1]) == (2_u64)));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!(((mx) > (mn)));
    let mut m: Map<u64, (u64, u64)> = Map::new();
    {
        temporary!(__tmp_1: u64 );
        (*m.subscript_move(
            {
                temporary!(__tmp_1 = 1_u64);
                &mut __tmp_1
            },
            || 0_u64,
        )) = 2_u64
    };
    let mut key: usize = 3_usize;
    (*m.subscript_move((&mut key as *mut usize).cast::<u64>(), || 0_u64)) = 4_u64;
    {
        temporary!(__tmp_3: u64 );
        temporary!(__tmp_2: BidirectionalIterator<(u64, u64)> );
        temporary!(__tmp_4: BidirectionalIterator<(u64, u64)> );
        assert!(NotEqualComparable::is_not_equal(
            ({
                temporary!(
                    __tmp_2 = m.find(
                        &(*{
                            temporary!(__tmp_3 = 1_u64);
                            &mut __tmp_3
                        })
                    )
                );
                &mut __tmp_2
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_4 = m.end());
                &mut __tmp_4
            })
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_5: BidirectionalIterator<(u64, u64)> );
        assert!(
            (((*Indirection::indirection(
                ({
                    temporary!(__tmp_5 = m.begin());
                    &mut __tmp_5
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .0) == (1_u64))
        )
    };
    object!(m2, Map<u64, (u64, u64)> , |m2| MoveConstructible::move_constructor((m2), (&raw mut m ).bind_rvalue()) );
    assert!(((m2.len()) == (2_usize)));
    let mut p: (u64, u64) = {
        temporary!(__tmp_6: i32 );
        temporary!(__tmp_7: i32 );
        (
            ((*{
                temporary!(__tmp_6 = 1);
                &mut __tmp_6
            }) as u64),
            ((*{
                temporary!(__tmp_7 = 2);
                &mut __tmp_7
            }) as u64),
        )
    };
    assert!(((*p.get_mut::<0>()) == (1_u64)));
    object!(p2, (u64, u64), |p2| {
        temporary!(__tmp_9: (i32, i32) );
        match (({
            temporary!(__tmp_9 = (3, 4));
            &mut __tmp_9
        } as *mut (i32, i32)),)
        {
            (__tmp_8,) => {
                {
                    let (__return, (__arg0,)) = (&raw mut (*(p2)).0, (&raw mut (*__tmp_8).0,));
                    __return.write(((*__arg0) as u64));
                };
                {
                    let (__return, (__arg0,)) = (&raw mut (*(p2)).1, (&raw mut (*__tmp_8).1,));
                    __return.write(((*__arg0) as u64));
                };
            }
        }
    });
    let mut pi: (i32, i32) = (5, 6);
    object!(p3, (u64, u64), |p3| {
        {
            let (__return, (__arg0,)) = (&raw mut (*(p3)).0, (&raw const pi.0,));
            __return.write(((*__arg0) as u64));
        };
        {
            let (__return, (__arg0,)) = (&raw mut (*(p3)).1, (&raw const pi.1,));
            __return.write(((*__arg0) as u64));
        };
    });
    {
        {
            let (__lhs, __arg0) = (&raw mut p.0, &raw const pi.0);
            (*__lhs) = ((*__arg0) as u64);
        };
        {
            let (__lhs, __arg0) = (&raw mut p.1, &raw const pi.1);
            (*__lhs) = ((*__arg0) as u64);
        };
    };
    {
        temporary!(__tmp_11: (i32, i32) );
        match (({
            temporary!(__tmp_11 = (7, 8));
            &mut __tmp_11
        } as *mut (i32, i32)),)
        {
            (__tmp_10,) => {
                {
                    let (__lhs, __arg0) = (&raw mut p.0, &raw mut (*__tmp_10).0);
                    (*__lhs) = ((*__arg0) as u64);
                };
                {
                    let (__lhs, __arg0) = (&raw mut p.1, &raw mut (*__tmp_10).1);
                    (*__lhs) = ((*__arg0) as u64);
                };
            }
        }
    };
    assert!((((p.0) == (7_u64)) && ((p2.1) == (4_u64))) && ((p3.0) == (5_u64)));
    let mut ua: Option<Box<[u64]>> = Some((0..3_usize).map(|_| 0_u64).collect::<Box<[_]>>());
    (*ua.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut u64)
        .add(1_usize)) = 4_u64;
    assert!(
        ((*ua
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut u64)
            .add(1_usize))
            == (4_u64))
    );
    let mut u: Option<Box<u64>> = None;
    {
        let mut __tmp_12 = { (Box::leak(Box::new((3_usize as u64))) as *mut u64) };
        u = if __tmp_12.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_12))
        }
    };
    let mut up: *mut usize =
        (u.as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut u64) as *mut u64)
            .cast::<usize>();
    assert!(
        ((*up) == (3_usize))
            && ((*u
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const u64 as *mut u64))
                == (3_u64))
    );
    object!(v, CxxVector<u64>, |v| Constructor::constructor(
        (v),
        (3_usize,)
    ));
    CxxVector::resize((&mut v).bind_lvalue(), 5_usize);
    {
        temporary!(__tmp_13: RandomAccessIterator<u64> );
        CxxVector::erase((&mut v).bind_lvalue(), {
            let mut __v: RandomAccessIterator<u64> = ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(
                (&raw mut __v),
                ({
                    temporary!(__tmp_13 = CxxVector::begin((&mut v).bind_lvalue()));
                    &mut __tmp_13
                })
                .bind_lvalue_const(),
            );
            __v
        })
    };
    object!(v2, CxxVector<u64>, |v2| {
        Constructor::constructor((v2), ());
        CxxVector::<u64, CxxStdAllocator<u64>>::insert_iterators(
            (v2).bind_lvalue(),
            CxxVector::<u64, CxxStdAllocator<u64>>::end((v2).bind_lvalue()),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write(((*__arg0) as u64));
            },
        );
    });
    assert!(
        ((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (2_u64))
    );
    let mut k: usize = 9_usize;
    {
        temporary!(__tmp_14: u64 );
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_14 = (k as u64));
                &mut __tmp_14
            })
            .bind_lvalue_const(),
        )
    };
    {
        let mut __init: u64 = (k as u64);
        let __elem = CxxVector::emplace_back(
            (&mut v).bind_lvalue(),
            (RvalueRef::<u64>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __tmp_15 = { CxxVector::begin((&mut v).bind_lvalue()) };
        let mut __tmp_16 = { CxxVector::end((&mut v).bind_lvalue()) };
        let mut __it = (__tmp_15).clone();
        while NotEqualComparable::is_not_equal(
            (&__it).bind_lvalue_const(),
            (&__tmp_16).bind_lvalue_const(),
        ) {
            *Indirection::indirection((&__it).bind_lvalue_const()).as_ptr() =
                Clone::clone(&(k as u64));
            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
        }
    };
    Swappable::swap(
        (&mut *CxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        ((&mut k as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut big: usize = {
        temporary!(__tmp_17: u64 );
        (({
            temporary!(__tmp_17 = (k as u64));
            (*{
                let __a: *const _ = &mut *CxxVector::element((&mut v).bind_lvalue(), 1_usize);
                let __b: *const _ = &mut __tmp_17;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize)
    };
    let elem: *mut usize =
        &mut *(&raw mut (*CxxVector::element((&mut v).bind_lvalue(), 2_usize))).cast::<usize>();
    (*elem) = k;
    k = ((*CxxVector::back((&mut v).bind_lvalue())) as usize);
    m2.emplace(((k as u64), (k as u64)));
    {
        temporary!(__tmp_18: BidirectionalIterator<(u64, u64)> );
        assert!(
            ((((*Indirection::indirection(
                ({
                    temporary!(__tmp_18 = m2.find(&(k as u64)));
                    &mut __tmp_18
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .1) as usize)
                == (k))
        )
    };
    (*m2.subscript(&(k as u64), || 0_u64)) = (big as u64);
    let mv: *mut usize = &mut *(&raw mut (*m2.subscript(&(k as u64), || 0_u64))).cast::<usize>();
    (*mv) = 1_usize;
    ar3[(0_usize)] = (k as u64);
    k = (ar3[(1_usize)] as usize);
    let mut pk: (u64, u64) = ((k as u64), (k as u64));
    pk.0 = (k as u64);
    (*u.as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const u64 as *mut u64)) = (k as u64);
    (*ua.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut u64)
        .add(0_usize)) = (k as u64);
    object!(v3, CxxVector<u64>, |v3| {
        temporary!(__tmp_20: [ u64 ; 2] );
        temporary!(__tmp_19: CxxInitializerList<u64> );
        Constructor::constructor(
            (v3),
            (({
                temporary!(
                    __tmp_19 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_20 = [(k as u64), (k as u64),]);
                            &mut __tmp_20
                        } as *const u64),
                        2
                    )
                );
                &mut __tmp_19
            })
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_21: RandomAccessIterator<u64> );
        temporary!(__tmp_22: u64 );
        CxxVector::insert(
            (&mut v3).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<u64> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        temporary!(__tmp_21 = CxxVector::begin((&mut v3).bind_lvalue()));
                        &mut __tmp_21
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            ({
                temporary!(__tmp_22 = (k as u64));
                &mut __tmp_22
            })
            .bind_lvalue_const(),
        )
    };
    {
        temporary!(__tmp_23: u64 );
        CxxVector::resize_value(
            (&mut v3).bind_lvalue(),
            5_usize,
            ({
                temporary!(__tmp_23 = (k as u64));
                &mut __tmp_23
            })
            .bind_lvalue_const(),
        )
    };
    {
        temporary!(__tmp_24: RandomAccessIterator<u64> );
        temporary!(__tmp_27: RandomAccessIterator<u64> );
        assert!(NotEqualComparable::is_not_equal(
            ({
                temporary!(
                    __tmp_24 = {
                        let mut __tmp_25 = { CxxVector::begin((&mut v3).bind_lvalue()) };
                        let mut __tmp_26 = { CxxVector::end((&mut v3).bind_lvalue()) };
                        let mut __it = (__tmp_25).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_26).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(k as u64)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                );
                &mut __tmp_24
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_27 = CxxVector::end((&mut v3).bind_lvalue()));
                &mut __tmp_27
            })
            .bind_lvalue_const()
        ))
    };
    assert!(
        (((CxxVector::size((&mut v3).bind_lvalue_const())) == (5_usize)) && ((big) >= (k)))
            && (((pk.1) as usize) == (k))
    );
    object!(ci, RandomAccessIterator<u64>, |ci| {
        temporary!(__tmp_28: RandomAccessIterator<u64> );
        CopyConstructible::copy_constructor(
            (ci),
            ({
                temporary!(__tmp_28 = CxxVector::begin((&mut v).bind_lvalue()));
                &mut __tmp_28
            })
            .bind_lvalue_const(),
        )
    });
    assert!(((*Indirection::indirection((&mut ci).bind_lvalue_const()).as_ptr()) == (9_u64)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: usize = (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize);
    assert!(((n) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize))));
    let mut ul: u64 = 10_u64;
    let mut sz: usize = 20_usize;
    let mut mixed: usize = ((sz as u64).wrapping_add(ul) as usize);
    assert!(((mixed) == (30_usize)));
    assert!(((sz) > (ul as usize)));
    assert!(((ul as usize) < (sz)));
    assert!(!((sz) == (ul as usize)));
    let mut chain: usize = ((((sz as u64).wrapping_add(ul)).wrapping_add(5_u64))
        .wrapping_add((::std::mem::size_of::<i64>() as u64)) as usize);
    assert!(
        ((chain)
            == (((((20) + (10)) + (5)) as usize)
                .wrapping_add((::std::mem::size_of::<i64>() as usize))))
    );
    let mut acc: usize = 100_usize;
    acc = ((acc as u64).wrapping_add((::std::mem::size_of::<f64>() as u64))) as usize;
    acc = (acc).wrapping_mul(2_usize);
    acc = ((acc as u64).wrapping_sub(ul)) as usize;
    assert!(
        ((acc)
            == (((((100_usize).wrapping_add((::std::mem::size_of::<f64>() as usize))) as usize)
                .wrapping_mul(2_usize) as usize)
                .wrapping_sub(10_usize)))
    );
    sz = (sz).wrapping_add(1_usize);
    assert!(((sz) == (21_usize)));
    let mut fr: usize = add_sizes_0(
        ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)) as usize),
        (ul as usize),
    );
    assert!(
        ((fr)
            == (((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
                .wrapping_add(10_usize)))
    );
    let mut fr2: u64 = take_ulong_1((sz as u64));
    assert!(((fr2) == (21_u64)));
    let mut lo: usize = (({
        temporary!(__tmp_29: u64 );
        temporary!(__tmp_30: u64 );
        {
            temporary!(__tmp_29 = (sz as u64));
            temporary!(__tmp_30 = (::std::mem::size_of::<i64>() as u64).wrapping_add(ul));
            (*{
                let __a: *const _ = &mut __tmp_29;
                let __b: *const _ = &mut __tmp_30;
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    let mut hi: usize = (({
        temporary!(__tmp_31: u64 );
        {
            temporary!(__tmp_31 = (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)));
            (*{
                let __a: *const _ = &mut __tmp_31;
                let __b: *const _ = &mut ul;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    assert!(((lo) == ((::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize))));
    assert!(((hi) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize))));
    let mut bound: usize = (({
        temporary!(__tmp_32: u64 );
        temporary!(__tmp_33: u64 );
        {
            temporary!(__tmp_32 = (sz as u64));
            temporary!(__tmp_33 = (4_usize as u64));
            (*{
                let __a: *const _ = &mut __tmp_32;
                let __b: *const _ = &mut __tmp_33;
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    assert!(((bound) == (4_usize)));
    let mut data: [i32; 8] = [0_i32; 8];
    let mut count: usize = (::std::mem::size_of::<[i32; 8]>() as usize)
        .wrapping_div((::std::mem::size_of::<i32>() as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                data[(i)] = (((i).wrapping_mul(2_usize)) as i32);
            }
            i.postfix_inc();
        }
    }
    let mut total: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                total = (total).wrapping_add((data[(i)] as usize));
            }
            i.postfix_inc();
        }
    }
    assert!(((total) == (56_usize)));
    let mut cond: usize = (if ((sz) > (ul as usize)) {
        (sz as u64).wrapping_add((::std::mem::size_of::<i32>() as u64))
    } else {
        ul
    } as usize);
    assert!(((cond) == ((21_usize).wrapping_add((::std::mem::size_of::<i32>() as usize)))));
    let mut arr: [usize; 4] = [0_usize, 1_usize, 2_usize, 3_usize];
    let mut idx: usize = (if ((::std::mem::size_of::<i32>()) > (2_usize)) {
        2
    } else {
        0
    } as usize);
    assert!(((arr[(idx)]) == (2_usize)));
    let mut s1: isize = 5_isize;
    let mut s2: isize = 12_isize;
    let mut sd: isize = sub_signed_2(s1, s2);
    assert!(((sd) == (-7_i32 as isize)));
    assert!(((sd) < (0_isize)));
    let mut l: i64 = 3_i64;
    let mut sm: isize = (((s2 as i64) + (l)) as isize);
    assert!(((sm) == (15_isize)));
    assert!(((sm) > (l as isize)));
    let mut smin: isize = {
        temporary!(__tmp_34: i64 );
        temporary!(__tmp_35: i64 );
        (({
            temporary!(__tmp_34 = (sd as i64));
            temporary!(__tmp_35 = (sm as i64));
            (*{
                let __a: *const _ = &mut __tmp_34;
                let __b: *const _ = &mut __tmp_35;
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as isize)
    };
    let mut smax: isize = {
        temporary!(__tmp_36: i64 );
        temporary!(__tmp_37: i64 );
        (({
            temporary!(__tmp_36 = (sd as i64));
            temporary!(__tmp_37 = (sm as i64));
            (*{
                let __a: *const _ = &mut __tmp_36;
                let __b: *const _ = &mut __tmp_37;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as isize)
    };
    assert!(((smin) == (-7_i32 as isize)));
    assert!(((smax) == (15_isize)));
    let mut delta: isize = ((sz as isize) - (ul as isize));
    assert!(((delta) == (11_isize)));
    let mut a64: i64 = 100_i64;
    let mut b: isize = 30_isize;
    a64 -= (b as i64);
    assert!(((a64) == (70_i64)));
    a64 += (b as i64);
    assert!(((a64) == (100_i64)));
    let mut c: isize = (-20_i32 as isize);
    a64 -= (c as i64);
    assert!(((a64) == (120_i64)));
    assert!(((((n).wrapping_rem(7_usize)) as i32) == (1)));
    let mx: usize = 5_usize;
    let mut mins: [usize; 4] = {
        temporary!(__tmp_38: u64 );
        temporary!(__tmp_39: u64 );
        temporary!(__tmp_40: u64 );
        temporary!(__tmp_41: u64 );
        [
            0_usize,
            (({
                temporary!(__tmp_38 = 1_u64);
                temporary!(__tmp_39 = (mx as u64));
                (*{
                    let __a: *const _ = &mut __tmp_38;
                    let __b: *const _ = &mut __tmp_39;
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize),
            (({
                temporary!(__tmp_40 = (mx as u64));
                temporary!(__tmp_41 = ((mx).wrapping_sub(3_usize) as u64));
                (*{
                    let __a: *const _ = &mut __tmp_40;
                    let __b: *const _ = &mut __tmp_41;
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize),
            mx,
        ]
    };
    assert!(((mins[(1) as usize]) == (1_usize)));
    assert!(((mins[(2) as usize]) == (2_usize)));
    let mut pr: (u64, i32) = ((sz as u64), 1);
    assert!(((pr.0) == (21_u64)));
    let sizes: [usize; 4] = [1_usize, 2_usize, 3_usize, 4_usize];
    let mut sizes_end: *const usize =
        (sizes.as_ptr().add(sizes.len()) as *const u64).cast::<usize>();
    assert!(
        ((((sizes_end as usize - sizes.as_ptr() as usize) / ::std::mem::size_of::<usize>())
            as i64)
            == (4_i64))
    );
    assert!(((*(sizes_end.offset(-((1) as isize)))) == (4_usize)));
    let mut set: ::libc::fd_set = std::mem::zeroed::<::libc::fd_set>();
    libc::FD_ZERO((&mut set as *mut ::libc::fd_set));
    libc::FD_SET(3, (&mut set as *mut ::libc::fd_set));
    assert!((libc::FD_ISSET(3, (&mut set as *mut ::libc::fd_set).cast_const()) as i32 != 0));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 42;
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (42)));
    assert!(((u32::from_be(u32::to_be(7_u32))) == (7_u32)));
    size_t_in_rules_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
