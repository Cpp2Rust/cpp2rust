extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    {
        let __a: *mut _ = (&mut s[(0) as usize] as *mut usize).cast::<u64>();
        let __b: *mut _ = (&mut s[(1) as usize] as *mut usize).cast::<u64>();
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    {
        let __a: *mut _ = (&mut a as *mut usize).cast::<u64>();
        let __b: *mut _ = (&mut b as *mut usize).cast::<u64>();
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    assert!(((s[(0) as usize]) == (2_usize)) && ((a) == (2_usize)));
    let mut src: [i32; 3] = [1, 2, 3];
    let mut dst: [usize; 3] = [0_usize; 3];
    {
        let mut __tmp_0 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __first = src.as_mut_ptr();
        let mut __out = (dst.as_mut_ptr() as *mut usize).cast::<u64>();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <*mut i32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*mut i32>>::bind(&__first),
                LvalueRefUnsafe::<Const<*mut i32>>::bind(&__tmp_0),
            ),
        ) {
            object_unsafe!(__value, u64, |__this| ConvertibleToUnsafe::convert(
                LvalueRefUnsafe::<i32>::bind(__first.iter_deref()),
                __this
            ));
            MoveAssignableUnsafe::move_assign(
                __out.iter_deref(),
                RvalueRefUnsafe::<u64>::bind(&raw mut __value),
            );
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(((dst[(2) as usize]) == (3_usize)));
    let mut ar: [u64; 3] = [1_u64, 2_u64, 3_u64];
    let mut ar2: [u64; 3] = copy_constructed_unsafe(&mut ar);
    {
        for __i in 0..3 {
            assign_unsafe!(ar2[__i] = ar[__i]);
        }
    };
    let mut ar3: [u64; 3] = ar2.clone();
    {
        for __i in 0..3 {
            assign_unsafe!(ar3[__i] = RvalueRefUnsafe(ar[__i]));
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
            &raw mut (*m.subscript_move(&mut __tmp_1, |__k| cpp_move_unsafe!(__k), || 0_u64))
        }) = 2_u64
    };
    let mut key: usize = 3_usize;
    (*m.subscript_move(
        (&mut key as *mut usize).cast::<u64>(),
        |__k| cpp_move_unsafe!(__k),
        || 0_u64,
    )) = 4_u64;
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::not_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(u64, u64)>>>::bind(
                &m.find(&1_u64)
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(u64, u64)>>>::bind(&m.end()),
        )
    ));
    assert!((((*m.begin().iter_deref()).0) == (1_u64)));
    let mut m2: UnsafeMap<u64, (u64, u64)> = std::mem::take(&mut m);
    assert!(((m2.len()) == (2_usize)));
    let mut p: (u64, u64) = ((1 as u64), (2 as u64));
    assert!(((*p.get_mut::<0>()) == (1_u64)));
    let mut p2: (u64, u64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_2,) => {
            object_unsafe!(__first, u64, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_2).0),)
            ));
            object_unsafe!(__second, u64, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_2).1),)
            ));
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    let mut pi: (i32, i32) = (5, 6);
    let mut p3: (u64, u64) = {
        object_unsafe!(__first, u64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const pi.0),)
        ));
        object_unsafe!(__second, u64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const pi.1),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    {
        object_unsafe!(__first, u64, |__this| ConvertibleToUnsafe::convert(
            LvalueRefUnsafe::<Const<i32>>::bind(&raw const pi.0),
            __this
        ));
        object_unsafe!(__second, u64, |__this| ConvertibleToUnsafe::convert(
            LvalueRefUnsafe::<Const<i32>>::bind(&raw const pi.1),
            __this
        ));
        MoveAssignableUnsafe::move_assign(
            &raw mut p.0,
            RvalueRefUnsafe::<u64>::bind(&raw mut __first),
        );
        MoveAssignableUnsafe::move_assign(
            &raw mut p.1,
            RvalueRefUnsafe::<u64>::bind(&raw mut __second),
        );
    };
    match ((&mut (7, 8) as *mut (i32, i32)),) {
        (__tmp_3,) => {
            object_unsafe!(__first, u64, |__this| ConvertibleToUnsafe::convert(
                RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_3).0),
                __this
            ));
            object_unsafe!(__second, u64, |__this| ConvertibleToUnsafe::convert(
                RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_3).1),
                __this
            ));
            MoveAssignableUnsafe::move_assign(
                &raw mut p.0,
                RvalueRefUnsafe::<u64>::bind(&raw mut __first),
            );
            MoveAssignableUnsafe::move_assign(
                &raw mut p.1,
                RvalueRefUnsafe::<u64>::bind(&raw mut __second),
            );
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
        let mut __tmp_4 = { (Box::leak(Box::new((3_usize as u64))) as *mut u64) };
        u = if __tmp_4.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_4))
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
    let mut v: Vec<u64> = Vec::from_fn(3_usize, |_| 0_u64);
    v.resize_with(5_usize, || 0_u64);
    {
        let mut __tmp_5 = { <UnsafeRandomAccessIterator<u64>>::from(v.begin()) };
        let pos = __tmp_5.iter_distance(&UnsafeRandomAccessIterator::Vec(v.as_mut_ptr())) as usize;
        v.remove(pos);
        (__tmp_5).clone()
    };
    let mut v2: Vec<u64> = {
        let mut __tmp_6 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<u64> = Vec::new();
        let mut __it = src.as_mut_ptr();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <*mut i32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*mut i32>>::bind(&__it),
                LvalueRefUnsafe::<Const<*mut i32>>::bind(&__tmp_6),
            ),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v.len()) == (4_usize)) && ((v2[(1_usize)]) == (2_u64)));
    let mut k: usize = 9_usize;
    {
        let mut __tmp_7: u64 = (k as u64);
        v.push_copied(&mut __tmp_7)
    };
    v.push_mut((k as u64));
    {
        let mut __tmp_8 = { v.begin() };
        let mut __tmp_9 = { v.end() };
        let mut __it = (__tmp_8).clone();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <UnsafeRandomAccessIterator<u64> as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u64>>>::bind(&__it),
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u64>>>::bind(&__tmp_9),
            ),
        ) {
            *__it.iter_deref() = Clone::clone(&(k as u64));
            __it.iter_inc();
        }
    };
    {
        let __a: *mut _ = &mut v[(0_usize)];
        let __b: *mut _ = (&mut k as *mut usize).cast::<u64>();
        SwappableUnsafe::swap(&mut *__a, __b)
    };
    let mut big: usize = (({
        let mut __tmp_10: u64 = (k as u64);
        (*{
            let __a: *const _ = &mut v[(1_usize)];
            let __b: *const _ = &mut __tmp_10;
            if ConvertibleToUnsafe::<bool>::convert_value(<u64 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<u64>>::bind(__a),
                LvalueRefUnsafe::<Const<u64>>::bind(__b),
            )) {
                __b
            } else {
                __a
            }
        })
    }) as usize);
    let elem: *mut usize = &mut *(&raw mut v[(2_usize)]).cast::<usize>();
    (*elem) = k;
    k = ((*{
        let __n = v.len() - 1;
        &mut v[__n]
    }) as usize);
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
    let mut v3: Vec<u64> = Vec::from([(k as u64), (k as u64)]);
    {
        let mut __tmp_11: u64 = (k as u64);
        {
            let pos = <UnsafeRandomAccessIterator<u64>>::from(v3.begin())
                .iter_distance(&UnsafeRandomAccessIterator::Vec(v3.as_mut_ptr()))
                as usize;
            UnsafeRandomAccessIterator::Vec(
                v3.insert_mut(pos, copy_constructed_unsafe(&mut __tmp_11)),
            )
        }
    };
    {
        let mut __tmp_12: u64 = (k as u64);
        {
            if 5_usize <= v3.len() {
                v3.truncate(5_usize);
                return;
            }
            let __a2: u64 = copy_constructed_unsafe(&mut __tmp_12);
            v3.resize_with(5_usize - 1, || copy_constructed_unsafe(&__a2));
            v3.push(__a2)
        }
    };
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::not_equal(
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u64>>>::bind(&{
                let mut __tmp_13 = { v3.begin() };
                let mut __tmp_14 = { v3.end() };
                let mut __it = (__tmp_13).clone();
                while ConvertibleToUnsafe::<bool>::convert_value( <UnsafeRandomAccessIterator<u64 >  as WeaklyEqualityComparableWithUnsafe>::not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u64 > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u64 > >>::bind(&__tmp_14 ), ), ) && !ConvertibleToUnsafe::<bool>::convert_value( <u64  as WeaklyEqualityComparableWithUnsafe<u64 >>::equal( LvalueRefUnsafe::<Const<u64 >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<u64 >>::bind(&( k as u64 ) ), ), ) { __it.iter_inc(); }
                __it
            }),
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<u64>>>::bind(&v3.end()),
        )
    ));
    assert!((((v3.len()) == (5_usize)) && ((big) >= (k))) && (((pk.1) as usize) == (k)));
    let mut ci: UnsafeRandomAccessIterator<u64> =
        <UnsafeRandomAccessIterator<u64>>::from(v.begin());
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
    let mut fr: usize = (unsafe {
        add_sizes_0(
            ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)) as usize),
            (ul as usize),
        )
    });
    assert!(
        ((fr)
            == (((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
                .wrapping_add(10_usize)))
    );
    let mut fr2: u64 = (unsafe { take_ulong_1((sz as u64)) });
    assert!(((fr2) == (21_u64)));
    let mut lo: usize = (({
        let mut __tmp_15: u64 = (sz as u64);
        let mut __tmp_16: u64 = (::std::mem::size_of::<i64>() as u64).wrapping_add(ul);
        (*{
            let __a: *const _ = &mut __tmp_15;
            let __b: *const _ = &mut __tmp_16;
            if ConvertibleToUnsafe::<bool>::convert_value(<u64 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<u64>>::bind(__b),
                LvalueRefUnsafe::<Const<u64>>::bind(__a),
            )) {
                __b
            } else {
                __a
            }
        })
    }) as usize);
    let mut hi: usize = (({
        let mut __tmp_17: u64 = (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64));
        (*{
            let __a: *const _ = &mut __tmp_17;
            let __b: *const _ = &mut ul;
            if ConvertibleToUnsafe::<bool>::convert_value(<u64 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<u64>>::bind(__a),
                LvalueRefUnsafe::<Const<u64>>::bind(__b),
            )) {
                __b
            } else {
                __a
            }
        })
    }) as usize);
    assert!(((lo) == ((::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize))));
    assert!(((hi) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize))));
    let mut bound: usize = (({
        let mut __tmp_18: u64 = (sz as u64);
        let mut __tmp_19: u64 = (4_usize as u64);
        (*{
            let __a: *const _ = &mut __tmp_18;
            let __b: *const _ = &mut __tmp_19;
            if ConvertibleToUnsafe::<bool>::convert_value(<u64 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<u64>>::bind(__b),
                LvalueRefUnsafe::<Const<u64>>::bind(__a),
            )) {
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
    let mut sd: isize = (unsafe { sub_signed_2(s1, s2) });
    assert!(((sd) == (-7_i32 as isize)));
    assert!(((sd) < (0_isize)));
    let mut l: i64 = 3_i64;
    let mut sm: isize = (((s2 as i64) + (l)) as isize);
    assert!(((sm) == (15_isize)));
    assert!(((sm) > (l as isize)));
    let mut smin: isize = (({
        let mut __tmp_20: i64 = (sd as i64);
        let mut __tmp_21: i64 = (sm as i64);
        (*{
            let __a: *const _ = &mut __tmp_20;
            let __b: *const _ = &mut __tmp_21;
            if ConvertibleToUnsafe::<bool>::convert_value(<i64 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i64>>::bind(__b),
                LvalueRefUnsafe::<Const<i64>>::bind(__a),
            )) {
                __b
            } else {
                __a
            }
        })
    }) as isize);
    let mut smax: isize = (({
        let mut __tmp_22: i64 = (sd as i64);
        let mut __tmp_23: i64 = (sm as i64);
        (*{
            let __a: *const _ = &mut __tmp_22;
            let __b: *const _ = &mut __tmp_23;
            if ConvertibleToUnsafe::<bool>::convert_value(<i64 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i64>>::bind(__a),
                LvalueRefUnsafe::<Const<i64>>::bind(__b),
            )) {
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
            let mut __tmp_24: u64 = 1_u64;
            let mut __tmp_25: u64 = (mx as u64);
            (*{
                let __a: *const _ = &mut __tmp_24;
                let __b: *const _ = &mut __tmp_25;
                if ConvertibleToUnsafe::<bool>::convert_value(
                    <u64 as LessThanComparableUnsafe>::less(
                        LvalueRefUnsafe::<Const<u64>>::bind(__b),
                        LvalueRefUnsafe::<Const<u64>>::bind(__a),
                    ),
                ) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize),
        (({
            let mut __tmp_26: u64 = (mx as u64);
            let mut __tmp_27: u64 = ((mx).wrapping_sub(3_usize) as u64);
            (*{
                let __a: *const _ = &mut __tmp_26;
                let __b: *const _ = &mut __tmp_27;
                if ConvertibleToUnsafe::<bool>::convert_value(
                    <u64 as LessThanComparableUnsafe>::less(
                        LvalueRefUnsafe::<Const<u64>>::bind(__b),
                        LvalueRefUnsafe::<Const<u64>>::bind(__a),
                    ),
                ) {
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
    (unsafe { size_t_in_rules_3() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
