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
        ((&mut s[(0) as usize] as *mut usize).cast::<u64>()).bind::<LvalueRef<u64>>(),
        ((&mut s[(1) as usize] as *mut usize).cast::<u64>()).bind::<LvalueRef<u64>>(),
    );
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    Swappable::swap(
        ((&mut a as *mut usize).cast::<u64>()).bind::<LvalueRef<u64>>(),
        ((&mut b as *mut usize).cast::<u64>()).bind::<LvalueRef<u64>>(),
    );
    assert!(((s[(0) as usize]) == (2_usize)) && ((a) == (2_usize)));
    let mut src: [i32; 3] = [1, 2, 3];
    let mut dst: [usize; 3] = [0_usize; 3];
    {
        let mut __tmp_0 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __first = src.as_mut_ptr();
        let mut __out = (dst.as_mut_ptr() as *mut usize).cast::<u64>();
        while <*mut i32 as NotEqualComparable>::is_not_equal((&__first).bind(), (&__tmp_0).bind()) {
            object!(__value, u64, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), (&raw mut __value).bind());
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(((dst[(2) as usize]) == (3_usize)));
    let mut ar: [u64; 3] = [1_u64, 2_u64, 3_u64];
    let mut ar2: [u64; 3] = copy_constructed(&mut ar);
    {
        for __i in 0..3 {
            assign!(ar2[__i] = ar[__i]);
        }
    };
    let mut ar3: [u64; 3] = ar2.clone();
    {
        for __i in 0..3 {
            assign!(ar3[__i] = RvalueRef(ar[__i]));
        }
    };
    assert!(((ar3[1]) == (2_u64)));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!(((mx) > (mn)));
    let mut m: UnsafeMap<u64, (u64, u64)> = UnsafeMap::new();
    {
        let mut __tmp_1: u64;
        (*{
            __tmp_1 = 1_u64;
            &raw mut (*m.subscript_move(&mut __tmp_1, |__k| cpp_move!(__k), || 0_u64))
        }) = 2_u64
    };
    let mut key: usize = 3_usize;
    (*m.subscript_move(
        (&mut key as *mut usize).cast::<u64>(),
        |__k| cpp_move!(__k),
        || 0_u64,
    )) = 4_u64;
    assert!(NotEqualComparable::is_not_equal(
        (&mut { m.find(&1_u64) })
            .bind::<LvalueRef<Const<UnsafeBidirectionalIterator<(u64, u64)>>>>(),
        (&mut { m.end() }).bind::<LvalueRef<Const<UnsafeBidirectionalIterator<(u64, u64)>>>>()
    ));
    assert!((((*m.begin().iter_deref()).0) == (1_u64)));
    let mut m2: UnsafeMap<u64, (u64, u64)> = std::mem::take(&mut m);
    assert!(((m2.len()) == (2_usize)));
    let mut p: (u64, u64) = ((1 as u64), (2 as u64));
    assert!(((*p.get_mut::<0>()) == (1_u64)));
    let mut p2: (u64, u64) = match ((&mut { (3, 4) } as *mut (i32, i32)),) {
        (__tmp_4,) => {
            object!(__first, u64, |__this| ConstructibleFrom::construct(
                __this,
                (RvalueRef::<i32>::bind(&raw mut (*__tmp_4).0),)
            ));
            object!(__second, u64, |__this| ConstructibleFrom::construct(
                __this,
                (RvalueRef::<i32>::bind(&raw mut (*__tmp_4).1),)
            ));
            (
                move_constructed(&raw mut __first),
                move_constructed(&raw mut __second),
            )
        }
    };
    let mut pi: (i32, i32) = (5, 6);
    let mut p3: (u64, u64) = {
        object!(__first, u64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind(&raw const pi.0),)
        ));
        object!(__second, u64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind(&raw const pi.1),)
        ));
        (
            move_constructed(&raw mut __first),
            move_constructed(&raw mut __second),
        )
    };
    {
        object!(__first, u64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind(&raw const pi.0),
            __this
        ));
        object!(__second, u64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind(&raw const pi.1),
            __this
        ));
        MoveAssignable::move_assign(&raw mut p.0, (&raw mut __first).bind());
        MoveAssignable::move_assign(&raw mut p.1, (&raw mut __second).bind());
    };
    match ((&mut { (7, 8) } as *mut (i32, i32)),) {
        (__tmp_5,) => {
            object!(__first, u64, |__this| ConvertibleTo::convert(
                RvalueRef::<i32>::bind(&raw mut (*__tmp_5).0),
                __this
            ));
            object!(__second, u64, |__this| ConvertibleTo::convert(
                RvalueRef::<i32>::bind(&raw mut (*__tmp_5).1),
                __this
            ));
            MoveAssignable::move_assign(&raw mut p.0, (&raw mut __first).bind());
            MoveAssignable::move_assign(&raw mut p.1, (&raw mut __second).bind());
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
        let mut __tmp_6 = { (Box::leak(Box::new((3_usize as u64))) as *mut u64) };
        u = if __tmp_6.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_6))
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
    let mut v: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> = {
        let mut __v: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (3_usize,));
        __v
    };
    UnsafeCxxVector::resize(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
        5_usize,
    );
    UnsafeCxxVector::erase(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
        <UnsafeRandomAccessIterator<u64>>::from(UnsafeCxxVector::begin(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
        )),
    );
    let mut v2: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> = {
        let mut __v: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<u64, UnsafeCxxStdAllocator<u64>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<u64, UnsafeCxxStdAllocator<u64>>::end(LvalueRef::bind(&raw mut __v)),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
        );
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v).bind::<LvalueRef<Const<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>>()
        )) == (4_usize))
            && ((*UnsafeCxxVector::element(
                (&mut v2).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
                1_usize
            )) == (2_u64))
    );
    let mut k: usize = 9_usize;
    {
        let mut __tmp_7: u64 = (k as u64);
        UnsafeCxxVector::push_back(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            (&mut __tmp_7).bind::<LvalueRef<Const<u64>>>(),
        )
    };
    {
        let mut __init: u64 = (k as u64);
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            (RvalueRef::<u64>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __tmp_8 = {
            UnsafeCxxVector::begin(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            )
        };
        let mut __tmp_9 = {
            UnsafeCxxVector::end(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            )
        };
        let mut __it = (__tmp_8).clone();
        while <UnsafeRandomAccessIterator<u64> as NotEqualComparable>::is_not_equal(
            (&__it).bind(),
            (&__tmp_9).bind(),
        ) {
            *__it.iter_deref() = Clone::clone(&(k as u64));
            __it.iter_inc();
        }
    };
    Swappable::swap(
        (&mut *UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            0_usize,
        ))
            .bind::<LvalueRef<u64>>(),
        ((&mut k as *mut usize).cast::<u64>()).bind::<LvalueRef<u64>>(),
    );
    let mut big: usize = (({
        let mut __tmp_10: u64 = (k as u64);
        (*{
            let __a: *const _ = &mut *UnsafeCxxVector::element(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
                1_usize,
            );
            let __b: *const _ = &mut __tmp_10;
            if <u64 as LessThanComparable>::is_less(__a.bind(), __b.bind()) {
                __b
            } else {
                __a
            }
        })
    }) as usize);
    let elem: *mut usize = &mut *(&raw mut (*UnsafeCxxVector::element(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
        2_usize,
    )))
        .cast::<usize>();
    (*elem) = k;
    k = ((*UnsafeCxxVector::back(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
    )) as usize);
    m2.emplace(((k as u64), (k as u64)));
    assert!(((((*m2.find(&(k as u64)).iter_deref()).1) as usize) == (k)));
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
    let mut v3: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> = {
        let mut __v: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (
                (&mut { UnsafeCxxInitializerList::new([(k as u64), (k as u64)]) })
                    .bind::<ParameterObject<UnsafeCxxInitializerList<u64>>>(),
            ),
        );
        __v
    };
    {
        let mut __tmp_11: u64 = (k as u64);
        UnsafeCxxVector::insert(
            (&mut v3).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            <UnsafeRandomAccessIterator<u64>>::from(UnsafeCxxVector::begin(
                (&mut v3).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            )),
            (&mut __tmp_11).bind::<LvalueRef<Const<u64>>>(),
        )
    };
    {
        let mut __tmp_12: u64 = (k as u64);
        UnsafeCxxVector::resize_value(
            (&mut v3).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            5_usize,
            (&mut __tmp_12).bind::<LvalueRef<Const<u64>>>(),
        )
    };
    assert!(NotEqualComparable::is_not_equal(
        (&mut {
            {
                let mut __tmp_14 = {
                    UnsafeCxxVector::begin(
                        (&mut v3)
                            .bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
                    )
                };
                let mut __tmp_15 = {
                    UnsafeCxxVector::end(
                        (&mut v3)
                            .bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
                    )
                };
                let mut __it = (__tmp_14).clone();
                while <UnsafeRandomAccessIterator<u64> as NotEqualComparable>::is_not_equal(
                    (&__it).bind(),
                    (&__tmp_15).bind(),
                ) && !<u64 as Cpp17EqualityComparable<u64>>::is_equal(
                    __it.iter_deref().bind(),
                    (&(k as u64)).bind(),
                ) {
                    __it.iter_inc();
                }
                __it
            }
        })
            .bind::<LvalueRef<Const<UnsafeRandomAccessIterator<u64>>>>(),
        (&mut {
            UnsafeCxxVector::end(
                (&mut v3).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            )
        })
            .bind::<LvalueRef<Const<UnsafeRandomAccessIterator<u64>>>>()
    ));
    assert!(
        (((UnsafeCxxVector::size(
            (&mut v3).bind::<LvalueRef<Const<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>>()
        )) == (5_usize))
            && ((big) >= (k)))
            && (((pk.1) as usize) == (k))
    );
    let mut ci: UnsafeRandomAccessIterator<u64> =
        <UnsafeRandomAccessIterator<u64>>::from(UnsafeCxxVector::begin(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
        ));
    assert!(((*ci.iter_deref()) == (9_u64)));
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
        let mut __tmp_17: u64 = (sz as u64);
        let mut __tmp_18: u64 = (::std::mem::size_of::<i64>() as u64).wrapping_add(ul);
        (*{
            let __a: *const _ = &mut __tmp_17;
            let __b: *const _ = &mut __tmp_18;
            if <u64 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
                __b
            } else {
                __a
            }
        })
    }) as usize);
    let mut hi: usize = (({
        let mut __tmp_19: u64 = (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64));
        (*{
            let __a: *const _ = &mut __tmp_19;
            let __b: *const _ = &mut ul;
            if <u64 as LessThanComparable>::is_less(__a.bind(), __b.bind()) {
                __b
            } else {
                __a
            }
        })
    }) as usize);
    assert!(((lo) == ((::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize))));
    assert!(((hi) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize))));
    let mut bound: usize = (({
        let mut __tmp_20: u64 = (sz as u64);
        let mut __tmp_21: u64 = (4_usize as u64);
        (*{
            let __a: *const _ = &mut __tmp_20;
            let __b: *const _ = &mut __tmp_21;
            if <u64 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
                __b
            } else {
                __a
            }
        })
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
    let mut smin: isize = (({
        let mut __tmp_22: i64 = (sd as i64);
        let mut __tmp_23: i64 = (sm as i64);
        (*{
            let __a: *const _ = &mut __tmp_22;
            let __b: *const _ = &mut __tmp_23;
            if <i64 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
                __b
            } else {
                __a
            }
        })
    }) as isize);
    let mut smax: isize = (({
        let mut __tmp_24: i64 = (sd as i64);
        let mut __tmp_25: i64 = (sm as i64);
        (*{
            let __a: *const _ = &mut __tmp_24;
            let __b: *const _ = &mut __tmp_25;
            if <i64 as LessThanComparable>::is_less(__a.bind(), __b.bind()) {
                __b
            } else {
                __a
            }
        })
    }) as isize);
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
    let mut mins: [usize; 4] = [
        0_usize,
        (({
            let mut __tmp_26: u64 = 1_u64;
            let mut __tmp_27: u64 = (mx as u64);
            (*{
                let __a: *const _ = &mut __tmp_26;
                let __b: *const _ = &mut __tmp_27;
                if <u64 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize),
        (({
            let mut __tmp_28: u64 = (mx as u64);
            let mut __tmp_29: u64 = ((mx).wrapping_sub(3_usize) as u64);
            (*{
                let __a: *const _ = &mut __tmp_28;
                let __b: *const _ = &mut __tmp_29;
                if <u64 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize),
        mx,
    ];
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
