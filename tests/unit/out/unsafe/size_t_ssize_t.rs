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
    swap(
        ((&mut s[(0) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut s[(1) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    swap(
        ((&mut a as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut b as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    assert!((((s[(0) as usize]) == (2_usize)) && ((a) == (2_usize))));
    let mut src: [i32; 3] = [1, 2, 3];
    let mut dst: [usize; 3] = [0_usize; 3];
    {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: *mut u64 = ZeroInitialization::zero_init());
        {
            let mut __v: *mut u64 = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_0 = src.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_1 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(__tmp_2 = (dst.as_mut_ptr() as *mut usize).cast::<u64>()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <u64 as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.bind_lvalue_const()),
                        Indirection::indirection(__first.bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                Constructor::construct((&raw mut __v), (__out.bind_rvalue(),));
            };
        }
    };
    assert!(((dst[(2) as usize]) == (3_usize)));
    let mut ar: [u64; 3] = ([1_u64, 2_u64, 3_u64]);
    object!(ar2, ([u64; 3]), |ar2| Constructor::construct(
        (ar2),
        ((&raw const *(&mut ar)).bind_lvalue_const(),)
    ));
    {
        for __i in 0..3 {
            assign!((ar2)[__i] = (ar)[__i]);
        }
        (&raw mut (ar2)).bind_lvalue()
    };
    object!(ar3, ([u64; 3]), |ar3| for __i in 0..3 {
        Constructor::construct(
            &raw mut (*(ar3))[__i],
            ((&raw mut (ar2)[__i]).bind_rvalue(),),
        );
    });
    {
        for __i in 0..3 {
            assign!((ar3)[__i] = RvalueRef((ar)[__i]));
        }
        (&raw mut (ar3)).bind_lvalue()
    };
    assert!((((&mut (ar3)[1]).bind_lvalue().read()) == (2_u64)));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!(((mx) > (mn)));
    let mut m: Map<u64, (u64, u64)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    (*(((m).subscript_move((&mut (1_u64)), || 0_u64)).as_ptr() as *mut u64)) = 2_u64;
    let mut key: usize = 3_usize;
    (*(((m).subscript_move(((&mut key as *mut usize).cast::<u64>()), || 0_u64)).as_ptr()
        as *mut u64)) = 4_u64;
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut ((m).find(&(1_u64)))).bind_lvalue_const(),
            (&mut ((m).end())).bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_3: BidirectionalIterator<(u64, u64)> = ZeroInitialization::zero_init());
        assert!(
            ((*(((&raw const (*(Indirection::indirection(
                (temporary!(__tmp_3 = (m).begin())).bind_lvalue_const()
            )
            .as_ptr() as *const (u64, u64)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *const u64))
                == (1_u64))
        )
    };
    object!(m2, (Map<u64, (u64, u64)>), |m2| Constructor::construct(
        (m2),
        ((&raw mut (m)).bind_rvalue(),)
    ));
    assert!((((m2).len()) == (2_usize)));
    let mut p: (u64, u64) = ((1 as u64), (2 as u64));
    assert!((((p).get_mut::<0>().bind_lvalue().read()) == (1_u64)));
    object!(p2, ((u64, u64)), |p2| Constructor::construct(
        (p2),
        ((&mut (((3), (4)))).bind_rvalue(),)
    ));
    let mut pi: (i32, i32) = ((5), (6));
    object!(p3, ((u64, u64)), |p3| Constructor::construct(
        (p3),
        ((&mut pi).bind_lvalue_const(),)
    ));
    AssignableFrom::assign_from((&mut p).bind_lvalue(), (&mut pi).bind_lvalue_const());
    AssignableFrom::assign_from((&mut p).bind_lvalue(), (&mut (((7), (8)))).bind_rvalue());
    assert!(
        ((((*(((&raw const (*(&mut p as *const (u64, u64))).0).bind_lvalue_const()).as_ptr()
            as *mut u64))
            == (7_u64))
            && ((*(((&raw const (*(&mut p2 as *const (u64, u64))).1).bind_lvalue_const()).as_ptr()
                as *mut u64))
                == (4_u64)))
            && ((*(((&raw const (*(&mut p3 as *const (u64, u64))).0).bind_lvalue_const()).as_ptr()
                as *mut u64))
                == (5_u64)))
    );
    let mut ua: Option<Box<[u64]>> = Some((0..(3_usize)).map(|_| 0_u64).collect::<Box<[_]>>());
    let _dtor_ua = DestroyGuard::new(&raw mut ua);
    (*(((ua)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut u64)
        .add((1_usize))
        .bind_lvalue())
    .as_ptr() as *mut u64)) = 4_u64;
    assert!(
        (((ua)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut u64)
            .add((1_usize))
            .bind_lvalue()
            .read())
            == (4_u64))
    );
    let mut u: Option<Box<u64>> = None;
    let _dtor_u = DestroyGuard::new(&raw mut u);
    {
        let mut __tmp_4 = { (Box::leak(Box::new((3_usize as u64))) as *mut u64) };
        (u) = if (__tmp_4).is_null() {
            None
        } else {
            Some(Box::from_raw((__tmp_4)))
        }
    };
    let mut up: *mut usize =
        ((u).as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut u64) as *mut u64)
            .cast::<usize>();
    assert!(
        (((*up) == (3_usize))
            && (((u)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const u64 as *mut u64)
                .bind_lvalue()
                .read())
                == (3_u64)))
    );
    object!(v, (CxxVector<u64>), |v| Constructor::construct(
        (v),
        ((3_usize),)
    ));
    CxxVector::resize((&mut v).bind_lvalue(), (5_usize));
    {
        temporary!(__tmp_5: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_5,
                Constructor::construct(
                    (&raw mut __tmp_5),
                    ((&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_6: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v2), ());
            let mut __pos = CxxVector::<u64, CxxAllocator<u64>>::end((v2).bind_lvalue());
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (v2).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_6 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_7 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (2_u64)))
    );
    let mut k: usize = 9_usize;
    CxxVector::push_back(
        (&mut v).bind_lvalue(),
        (&mut (k as u64)).bind_lvalue_const(),
    );
    CxxVector::emplace_back((&mut v).bind_lvalue(), (k as u64));
    {
        temporary!(__tmp_8: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_8 = CxxVector::begin((&mut v).bind_lvalue())))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_9 = CxxVector::end((&mut v).bind_lvalue())))
                .bind_parameter_object()
                .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <u64 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(k as u64)).bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
        }
    };
    swap(
        ((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut u64)
            .bind_lvalue(),
        ((&mut k as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut big: usize = {
        temporary!(__tmp_10: u64 = ZeroInitialization::zero_init());
        ((*{
            temporary!(__tmp_10 = (k as u64));
            (({
                let __a: *const _ =
                    ((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr() as *mut u64);
                let __b: *const _ = (&mut __tmp_10);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const u64)
        }) as usize)
    };
    let elem: *mut usize =
        &mut *(&raw mut (*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr()
            as *mut u64)))
            .cast::<usize>();
    (*elem) = k;
    k = ((CxxVector::back((&mut v).bind_lvalue()).read()) as usize);
    (m2).emplace(map_emplace_constructed::<
        (u64, u64),
        CxxAllocator<(u64, u64)>,
        _,
        _,
    >((
        <LvalueRef<u64>>::bind(&mut *(&raw mut k).cast::<u64>()),
        <LvalueRef<u64>>::bind(&mut *(&raw mut k).cast::<u64>()),
    )));
    {
        temporary!(__tmp_11: BidirectionalIterator<(u64, u64)> = ZeroInitialization::zero_init());
        assert!(
            (((*(((&raw const (*(Indirection::indirection(
                (temporary!(__tmp_11 = (m2).find(&(k as u64)))).bind_lvalue_const()
            )
            .as_ptr() as *const (u64, u64)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut u64)) as usize)
                == (k))
        )
    };
    (*(((m2).subscript(&(k as u64), || 0_u64)).as_ptr() as *mut u64)) = (big as u64);
    let mv: *mut usize = &mut *(&raw mut (*(((m2).subscript(&(k as u64), || 0_u64)).as_ptr()
        as *mut u64)))
        .cast::<usize>();
    (*mv) = 1_usize;
    ar3[(0_usize)] = (k as u64);
    k = (ar3[(1_usize)] as usize);
    let mut pk: (u64, u64) = ((k as u64), (k as u64));
    (*(((&raw const (*(&mut pk as *const (u64, u64))).0).bind_lvalue_const()).as_ptr()
        as *mut u64)) = (k as u64);
    (*(((u)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const u64 as *mut u64)
        .bind_lvalue())
    .as_ptr() as *mut u64)) = (k as u64);
    (*(((ua)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut u64)
        .add((0_usize))
        .bind_lvalue())
    .as_ptr() as *mut u64)) = (k as u64);
    object!(v3, (CxxVector<u64>), |v3| Constructor::construct(
        (v3),
        (
            (&mut (CxxInitializerList::new((&mut ([(k as u64), (k as u64),]) as *const u64), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_12: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v3).bind_lvalue(),
            (temporary!(
                __tmp_12,
                Constructor::construct(
                    (&raw mut __tmp_12),
                    ((&mut (CxxVector::begin((&mut v3).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (k as u64)).bind_lvalue_const(),
        )
    };
    CxxVector::resize_value(
        (&mut v3).bind_lvalue(),
        (5_usize),
        (&mut (k as u64)).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_14: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_13, {
                    let __it = (temporary!(__tmp_14 = CxxVector::begin((&mut v3).bind_lvalue())))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_15 = CxxVector::end((&mut v3).bind_lvalue())))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(k as u64)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_13), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const(),
                (&mut (CxxVector::end((&mut v3).bind_lvalue()))).bind_lvalue_const()
            ))
        )
    };
    assert!(
        ((((CxxVector::size((&mut v3).bind_lvalue_const())) == (5_usize)) && ((big) >= (k)))
            && (((*(((&raw const (*(&mut pk as *const (u64, u64))).1).bind_lvalue_const()).as_ptr()
                as *mut u64)) as usize)
                == (k)))
    );
    object!(
        ci,
        (RandomAccessIterator<u64>),
        |ci| Constructor::construct(
            (ci),
            ((&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const(),)
        )
    );
    assert!(((Indirection::indirection((&mut ci).bind_lvalue_const()).read()) == (9_u64)));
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
    assert!((!((sz) == (ul as usize))));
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
        temporary!(__tmp_16: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_17: u64 = ZeroInitialization::zero_init());
        (*{
            temporary!(__tmp_16 = (sz as u64));
            temporary!(__tmp_17 = (::std::mem::size_of::<i64>() as u64).wrapping_add(ul));
            (({
                let __a: *const _ = (&mut __tmp_16);
                let __b: *const _ = (&mut __tmp_17);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const u64)
        })
    }) as usize);
    let mut hi: usize = (({
        temporary!(__tmp_18: u64 = ZeroInitialization::zero_init());
        (*{
            temporary!(__tmp_18 = (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)));
            (({
                let __a: *const _ = (&mut __tmp_18);
                let __b: *const _ = (&mut ul);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const u64)
        })
    }) as usize);
    assert!(((lo) == ((::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize))));
    assert!(((hi) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize))));
    let mut bound: usize = (({
        temporary!(__tmp_19: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_20: u64 = ZeroInitialization::zero_init());
        (*{
            temporary!(__tmp_19 = (sz as u64));
            temporary!(__tmp_20 = (4_usize as u64));
            (({
                let __a: *const _ = (&mut __tmp_19);
                let __b: *const _ = (&mut __tmp_20);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const u64)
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
    let mut smin: isize = {
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        ((*{
            temporary!(__tmp_21 = (sd as i64));
            temporary!(__tmp_22 = (sm as i64));
            (({
                let __a: *const _ = (&mut __tmp_21);
                let __b: *const _ = (&mut __tmp_22);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const i64)
        }) as isize)
    };
    let mut smax: isize = {
        temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_24: i64 = ZeroInitialization::zero_init());
        ((*{
            temporary!(__tmp_23 = (sd as i64));
            temporary!(__tmp_24 = (sm as i64));
            (({
                let __a: *const _ = (&mut __tmp_23);
                let __b: *const _ = (&mut __tmp_24);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const i64)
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
        temporary!(__tmp_25: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_26: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_28: u64 = ZeroInitialization::zero_init());
        [
            0_usize,
            ((*{
                temporary!(__tmp_25 = 1_u64);
                temporary!(__tmp_26 = (mx as u64));
                (({
                    let __a: *const _ = (&mut __tmp_25);
                    let __b: *const _ = (&mut __tmp_26);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const u64)
            }) as usize),
            ((*{
                temporary!(__tmp_27 = (mx as u64));
                temporary!(__tmp_28 = ((mx).wrapping_sub(3_usize) as u64));
                (({
                    let __a: *const _ = (&mut __tmp_27);
                    let __b: *const _ = (&mut __tmp_28);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const u64)
            }) as usize),
            mx,
        ]
    };
    assert!(((mins[(1) as usize]) == (1_usize)));
    assert!(((mins[(2) as usize]) == (2_usize)));
    let mut pr: (u64, i32) = ((sz as u64), (1));
    assert!(
        ((*(((&raw const (*(&mut pr as *const (u64, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut u64))
            == (21_u64))
    );
    let sizes: [usize; 4] = [1_usize, 2_usize, 3_usize, 4_usize];
    let mut sizes_end: *const usize =
        ((sizes).as_ptr().add((sizes).len()) as *const u64).cast::<usize>();
    assert!(
        ((((sizes_end as usize)
            .wrapping_sub(sizes.as_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<usize>().cast_signed()) as i64)
            == (4_i64))
    );
    assert!(((*(sizes_end.offset(-((1) as isize)))) == (4_usize)));
    let mut set: ::libc::fd_set = std::mem::zeroed::<::libc::fd_set>();
    libc::FD_ZERO((&mut set as *mut ::libc::fd_set));
    libc::FD_SET((3), (&mut set as *mut ::libc::fd_set));
    assert!((libc::FD_ISSET((3), ((&mut set as *mut ::libc::fd_set).cast_const())) as i32 != 0));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 42;
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (42)));
    assert!(((u32::from_be((u32::to_be((7_u32))))) == (7_u32)));
    size_t_in_rules_3();
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(u64, u64)>,
        (LvalueRef<u64>, LvalueRef<u64>),
        OrphanRuleMarker,
    > for (u64, u64)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(u64, u64)>>,
        p: *mut (u64, u64),
        __args: (LvalueRef<u64>, LvalueRef<u64>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(u64, u64)>);
        let args_2 = (args_2.as_ptr() as *mut u64);
        let args_3 = (args_3.as_ptr() as *mut u64);
        &({
            let __p: *mut (u64, u64) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
