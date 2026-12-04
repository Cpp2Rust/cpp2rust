extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub unsafe fn bar_1(x: *mut u32) {
    (*x) = (*x).wrapping_add(1_u32);
}
pub unsafe fn inc_2(x: *mut i32) {
    (*x).postfix_inc();
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32, i32)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0);
        (&raw mut (*this).y).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Point = ZeroInitializationUnsafe::zero_init();
                Point::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: UnsafeMap<i16, (i16, u32)> = UnsafeMap::new();
    {
        let mut __tmp_0: i16;
        (*{
            __tmp_0 = 0_i16;
            &raw mut (*m.subscript_move(&mut __tmp_0, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = 1_u32
    };
    {
        let mut __tmp_1: i16;
        (*{
            __tmp_1 = 1_i16;
            &raw mut (*m.subscript_move(&mut __tmp_1, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = 2_u32
    };
    {
        let mut __tmp_2: i16;
        (*{
            __tmp_2 = 2_i16;
            &raw mut (*m.subscript_move(&mut __tmp_2, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = 3_u32
    };
    assert!(((m.len()) == (3_usize)));
    {
        let mut __tmp_3: i16;
        assert!(
            ((*{
                __tmp_3 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_3, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (1_u32))
        )
    };
    {
        let mut __tmp_4: i16;
        assert!(
            ((*{
                __tmp_4 = 1_i16;
                &raw mut (*m.subscript_move(&mut __tmp_4, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (2_u32))
        )
    };
    {
        let mut __tmp_5: i16;
        assert!(
            ((*{
                __tmp_5 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_5, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (3_u32))
        )
    };
    let mut x: i32 = 4;
    {
        let mut __tmp_6: i16;
        (*{
            __tmp_6 = 1_i16;
            &raw mut (*m.subscript_move(&mut __tmp_6, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = (x as u32)
    };
    assert!(((m.len()) == (3_usize)));
    {
        let mut __tmp_7: i16;
        assert!(
            ((*{
                __tmp_7 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_7, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (1_u32))
        )
    };
    {
        let mut __tmp_8: i16;
        assert!(
            ((*{
                __tmp_8 = 1_i16;
                &raw mut (*m.subscript_move(&mut __tmp_8, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (4_u32))
        )
    };
    {
        let mut __tmp_9: i16;
        assert!(
            ((*{
                __tmp_9 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_9, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (3_u32))
        )
    };
    {
        let mut __tmp_10: i16;
        (unsafe {
            foo_0(
                (*{
                    __tmp_10 = 0_i16;
                    &raw mut (*m.subscript_move(
                        &mut __tmp_10,
                        |__k| cpp_move_unsafe!(__k),
                        || 0_u32,
                    ))
                }),
            )
        })
    };
    {
        let mut __tmp_11: i16;
        assert!(
            ((*{
                __tmp_11 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_11, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (1_u32))
        )
    };
    {
        let mut __tmp_12: i16;
        (unsafe {
            bar_1(
                &mut (*{
                    __tmp_12 = 2_i16;
                    &raw mut (*m.subscript_move(
                        &mut __tmp_12,
                        |__k| cpp_move_unsafe!(__k),
                        || 0_u32,
                    ))
                }),
            )
        })
    };
    {
        let mut __tmp_13: i16;
        assert!(
            ((*{
                __tmp_13 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_13, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (4_u32))
        )
    };
    {
        let mut __tmp_14: i16;
        let mut __tmp_15: i16;
        let mut __tmp_16: i16;
        (*{
            __tmp_14 = 0_i16;
            &raw mut (*m.subscript_move(&mut __tmp_14, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = (*{
            __tmp_15 = 0_i16;
            &raw mut (*m.subscript_move(&mut __tmp_15, |__k| cpp_move_unsafe!(__k), || 0_u32))
        })
        .wrapping_add(
            (*{
                __tmp_16 = 2_i16;
                &raw mut (*m.subscript_move(&mut __tmp_16, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }),
        )
    };
    {
        let mut __tmp_17: i16;
        assert!(
            ((*{
                __tmp_17 = 0_i16;
                &raw mut (*m.subscript_move(&mut __tmp_17, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (5_u32))
        )
    };
    let mut end: UnsafeBidirectionalIterator<(i16, u32)> = m.end();
    let mut it: UnsafeBidirectionalIterator<(i16, u32)> = m.find(&1_i16);
    let mut const_it: UnsafeBidirectionalIterator<(i16, u32)> =
        <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.find(&10_i16));
    let mut x1: u32 =
        if ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(&raw const it),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(&raw const end),
        )) {
            0_u32
        } else {
            (*it.iter_deref()).1
        };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 =
        if ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const const_it,
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const <UnsafeBidirectionalIterator<(i16, u32)>>::from((end).clone()),
            ),
        )) {
            0_u32
        } else {
            (*const_it.iter_deref()).1
        };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 =
        if ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(&raw const it),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.end(),
            ),
        )) {
            0_u32
        } else {
            (*it.iter_deref()).1
        };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 =
        if ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const const_it,
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.end()),
            ),
        )) {
            0_u32
        } else {
            (*const_it.iter_deref()).1
        };
    assert!(((x4) == (0_u32)));
    {
        let mut __tmp_18: i16;
        (*{
            __tmp_18 = 4_i16;
            &raw mut (*m.subscript_move(&mut __tmp_18, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = 5_u32
    };
    let mut it4: UnsafeBidirectionalIterator<(i16, u32)> = m.find(&4_i16);
    let mut p: *mut u32 = (&mut (*it4.iter_deref()).1 as *mut u32);
    let mut x5: u32 = (*p);
    {
        let mut __tmp_19: i16;
        assert!(
            ((*{
                __tmp_19 = 4_i16;
                &raw mut (*m.subscript_move(&mut __tmp_19, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (5_u32))
        )
    };
    assert!((((*it4.iter_deref()).1) == (5_u32)));
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    {
        let mut __tmp_20: i16;
        assert!(
            ((*{
                __tmp_20 = 4_i16;
                &raw mut (*m.subscript_move(&mut __tmp_20, |__k| cpp_move_unsafe!(__k), || 0_u32))
            }) == (6_u32))
        )
    };
    assert!((((*it4.iter_deref()).1) == (6_u32)));
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    let mut const_it4: UnsafeBidirectionalIterator<(i16, u32)> =
        <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.find(&4_i16));
    assert!((((*const_it4.iter_deref()).1) == (6_u32)));
    let r: *mut UnsafeMap<i16, (i16, u32)> = &mut m;
    assert!((((*r).len()) == (4_usize)));
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::not_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.find(&4_i16)
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.end()
            ),
        )
    ));
    (*r).erase(&(it4).clone());
    assert!((((*r).len()) == (3_usize)));
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.find(&4_i16)
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.end()
            ),
        )
    ));
    {
        let mut __tmp_21: i16;
        (*{
            __tmp_21 = 7_i16;
            &raw mut (*m.subscript_move(&mut __tmp_21, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = 7_u32
    };
    {
        let mut __tmp_22: i16;
        (*{
            __tmp_22 = 8_i16;
            &raw mut (*m.subscript_move(&mut __tmp_22, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = 8_u32
    };
    {
        let mut __tmp_23: i16;
        (*{
            __tmp_23 = 9_i16;
            &raw mut (*m.subscript_move(&mut __tmp_23, |__k| cpp_move_unsafe!(__k), || 0_u32))
        }) = 9_u32
    };
    assert!((((*r).len()) == (6_usize)));
    assert!(((m.erase_key(&10_i16)) == (0_usize)));
    let mut key9: i32 = 9;
    assert!(((m.erase_key(&(key9 as i16))) == (1_usize)));
    assert!((((*r).len()) == (5_usize)));
    let mut cit: UnsafeBidirectionalIterator<(i16, u32)> =
        <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.find(&7_i16));
    let mut next: UnsafeBidirectionalIterator<(i16, u32)> = m.erase(&(cit).clone());
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const next
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.find(&8_i16)
            ),
        )
    ));
    {
        next = m.erase(&(next).clone());
    };
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const next
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.end()
            ),
        )
    ));
    assert!((((*r).len()) == (3_usize)));
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.find(&8_i16)
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i16, u32)>>>::bind(
                &raw const m.end()
            ),
        )
    ));
    let mut other_map: UnsafeMap<(i32, i64), ((i32, i64), f64)> = UnsafeMap::new();
    assert!(((other_map.len()) == (0_usize)));
    let mut key0: (i32, i64) = (1, (1 as i64));
    let mut value: f64 = 2_f64;
    (*other_map.subscript(&key0, || 0_f64)) = value;
    value = (*other_map.subscript(&key0, || 0_f64));
    assert!(((other_map.len()) == (1_usize)));
    assert!(((*other_map.subscript(&key0, || 0_f64)) == (value)));
    assert!(((m.len()) == (3_usize)));
    let mut k: i32 = 0;
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (5_u32)));
    k.prefix_inc();
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    k.prefix_inc();
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    let mut m2: UnsafeMap<i32, (i32, bool)> = UnsafeMap::new();
    assert!(((m2.len()) == (0_usize)));
    let mut indexes: Vec<i32> = Vec::new();
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                {
                    let mut __tmp_24: i32 = (i as i32);
                    indexes.push_moved(&mut __tmp_24)
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                {
                    let mut __tmp_25: i32 = (i as i32);
                    indexes.push_moved(&mut __tmp_25)
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                {
                    let mut __tmp_26: i32 = (i as i32);
                    indexes.push_moved(&mut __tmp_26)
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (indexes.len())) {
            'for_body: {
                (*m2.subscript(&indexes[(i as usize)], || false)) = ((i).wrapping_rem(2_u32) != 0);
            }
            i.prefix_inc();
        }
    }
    assert!(((m2.len()) == (indexes.len())));
    let mut last: i32 = -1_i32;
    'loop_: for pair in IterRange::new(m2.begin(), m2.end()) {
        let pair: *mut (i32, bool) = &mut (*pair.iter_deref());
        assert!((((*pair).0) > (last)));
        assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
        last = (*pair).0;
    }
    let mut m3: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    let mut inserted: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.emplace((1, 2));
    assert!(((inserted.1) as bool));
    assert!((((*inserted.0.iter_deref()).1) == (2)));
    let mut not_inserted: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.emplace((1, 3));
    assert!(!(not_inserted.1));
    assert!((((*not_inserted.0.iter_deref()).1) == (2)));
    m3.emplace(match ((&mut (4, 5) as *mut (i32, i32)),) {
        (__tmp_27,) => {
            object_unsafe!(__first, i32, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_27).0),)
            ));
            object_unsafe!(__second, i32, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_27).1),)
            ));
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    });
    assert!(((m3.len()) == (2_usize)));
    {
        let mut __tmp_28: i32;
        assert!(
            ((*{
                __tmp_28 = 1;
                &raw mut (*m3.subscript_move(&mut __tmp_28, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (2))
        )
    };
    {
        let mut __tmp_29: i32;
        assert!(
            ((*{
                __tmp_29 = 4;
                &raw mut (*m3.subscript_move(&mut __tmp_29, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (5))
        )
    };
    let mut hinted: UnsafeBidirectionalIterator<(i32, i32)> = {
        let _ = <UnsafeBidirectionalIterator<(i32, i32)>>::from(m3.end());
        m3.emplace((6, 7)).0
    };
    assert!((((*hinted.iter_deref()).1) == (7)));
    let mut key1: i32 = 1;
    let mut tried: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.try_emplace(key1, || 9);
    assert!(!(tried.1));
    assert!((((*tried.0.iter_deref()).1) == (2)));
    let mut key8: i32 = 8;
    let mut tried_new: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.try_emplace(key8, || 9);
    assert!(((tried_new.1) as bool));
    {
        let mut __tmp_30: i32;
        assert!(
            ((*{
                __tmp_30 = 8;
                &raw mut (*m3.subscript_move(&mut __tmp_30, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (9))
        )
    };
    assert!(((m3.len()) == (4_usize)));
    let mut points: UnsafeMap<i32, (i32, Point)> = UnsafeMap::new();
    let mut point_new: (UnsafeBidirectionalIterator<(i32, Point)>, bool) =
        points.try_emplace(key1, || {
            let mut __v: Point = ZeroInitializationUnsafe::zero_init();
            Point::constructor_2(&raw mut __v, 3, 4);
            __v
        });
    assert!(((point_new.1) as bool));
    {
        let mut __tmp_31: i32;
        assert!(
            (({
                __tmp_31 = 1;
                (*points.subscript_move(
                    &mut __tmp_31,
                    |__k| cpp_move_unsafe!(__k),
                    || <Point>::default(),
                ))
                .x
            }) == (3))
        )
    };
    {
        let mut __tmp_32: i32;
        assert!(
            (({
                __tmp_32 = 1;
                (*points.subscript_move(
                    &mut __tmp_32,
                    |__k| cpp_move_unsafe!(__k),
                    || <Point>::default(),
                ))
                .y
            }) == (4))
        )
    };
    points.emplace((key8, {
        let mut __v: Point = ZeroInitializationUnsafe::zero_init();
        Point::constructor_2(&raw mut __v, 5, 6);
        __v
    }));
    {
        let mut __tmp_33: i32;
        assert!(
            (({
                __tmp_33 = 8;
                (*points.subscript_move(
                    &mut __tmp_33,
                    |__k| cpp_move_unsafe!(__k),
                    || <Point>::default(),
                ))
                .x
            }) == (5))
        )
    };
    {
        let mut __tmp_34: i32;
        assert!(
            (({
                __tmp_34 = 8;
                (*points.subscript_move(
                    &mut __tmp_34,
                    |__k| cpp_move_unsafe!(__k),
                    || <Point>::default(),
                ))
                .y
            }) == (6))
        )
    };
    assert!(((points.len()) == (2_usize)));
    let mut mi: UnsafeBidirectionalIterator<(i32, i32)> = m3.begin();
    let mr: *mut UnsafeBidirectionalIterator<(i32, i32)> = &mut (*{
        mi.iter_inc();
        &mut mi
    });
    assert!(
        ((mr) == (&mut mi as *mut UnsafeBidirectionalIterator<(i32, i32)>))
            && (((*mi.iter_deref()).0) == (4))
    );
    let md: *mut UnsafeBidirectionalIterator<(i32, i32)> = &mut (*{
        mi.iter_dec();
        &mut mi
    });
    assert!(
        ((md) == (&mut mi as *mut UnsafeBidirectionalIterator<(i32, i32)>))
            && (((*mi.iter_deref()).0) == (1))
    );
    k = 0;
    let value_0: *const u32 = &raw const (*m.get(&(k as i16)).expect("out of range!")).1;
    assert!(
        ((((((((m.len()).wrapping_add((x1 as usize))).wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
        .wrapping_add((x4 as usize)))
        .wrapping_add((x5 as usize)))
        .wrapping_add(((*value_0) as usize)))
            == (21_usize))
    );
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    let mut ptr_counts: UnsafeMap<*mut i32, (*mut i32, i32)> = UnsafeMap::new();
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) = 1;
    ptr_key = (&mut pk2 as *mut i32);
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) = 2;
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) += 3;
    assert!(((ptr_counts.len()) == (2_usize)));
    assert!(((*ptr_counts.subscript(&ptr_key, || 0_i32)) == (5)));
    ptr_key = (&mut pk1 as *mut i32);
    assert!(((*ptr_counts.subscript(&ptr_key, || 0_i32)) == (1)));
    {
        let mut __tmp_35: *mut i32;
        (*{
            __tmp_35 = (&mut pk2 as *mut i32);
            &raw mut (*ptr_counts.subscript_move(
                &mut __tmp_35,
                |__k| cpp_move_unsafe!(__k),
                || 0_i32,
            ))
        }) += 1
    };
    {
        let mut __tmp_36: *mut i32;
        assert!(
            ((*{
                __tmp_36 = (&mut pk2 as *mut i32);
                &raw mut (*ptr_counts.subscript_move(
                    &mut __tmp_36,
                    |__k| cpp_move_unsafe!(__k),
                    || 0_i32,
                ))
            }) == (6))
        )
    };
    assert!(((pk1) == (0)) && ((pk2) == (0)));
    {
        let mut t: UnsafeMap<i64, (i64, i32)> = UnsafeMap::new();
        {
            let mut __tmp_37: i64;
            (*{
                __tmp_37 = 1_i64;
                &raw mut (*t.subscript_move(&mut __tmp_37, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) = 5
        };
        {
            let mut __tmp_38: i64;
            (*{
                __tmp_38 = 2_i64;
                &raw mut (*t.subscript_move(&mut __tmp_38, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) += 3
        };
        {
            let mut __tmp_39: i64;
            (*{
                __tmp_39 = 3_i64;
                &raw mut (*t.subscript_move(&mut __tmp_39, |__k| cpp_move_unsafe!(__k), || 0_i32))
            })
            .postfix_inc()
        };
        let r: *mut i32 = {
            let mut __tmp_40: i64;
            &mut (*{
                __tmp_40 = 1_i64;
                &raw mut (*t.subscript_move(&mut __tmp_40, |__k| cpp_move_unsafe!(__k), || 0_i32))
            })
        };
        (*r) = 6;
        let mut p: *mut i32 = {
            let mut __tmp_41: i64;
            (&mut (*{
                __tmp_41 = 2_i64;
                &raw mut (*t.subscript_move(&mut __tmp_41, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) as *mut i32)
        };
        (*p) = 4;
        {
            let mut __tmp_42: i64;
            (unsafe {
                inc_2(
                    &mut (*{
                        __tmp_42 = 3_i64;
                        &raw mut (*t.subscript_move(
                            &mut __tmp_42,
                            |__k| cpp_move_unsafe!(__k),
                            || 0_i32,
                        ))
                    }),
                )
            })
        };
        {
            let mut __tmp_43: i64;
            let mut __tmp_44: i64;
            {
                let __a: *mut _ = {
                    __tmp_43 = 1_i64;
                    &mut (*t.subscript_move(&mut __tmp_43, |__k| cpp_move_unsafe!(__k), || 0_i32))
                };
                let __b: *mut _ = {
                    __tmp_44 = 2_i64;
                    &mut (*t.subscript_move(&mut __tmp_44, |__k| cpp_move_unsafe!(__k), || 0_i32))
                };
                SwappableUnsafe::swap(&mut *__a, __b)
            }
        };
        let mut x: i32 = {
            let mut __tmp_45: i64;
            let mut __tmp_46: i64;
            ((*{
                __tmp_45 = 1_i64;
                &raw mut (*t.subscript_move(&mut __tmp_45, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) + (*{
                __tmp_46 = 2_i64;
                &raw mut (*t.subscript_move(&mut __tmp_46, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }))
        };
        assert!(
            ((((x) == (10))
                && ({
                    let mut __tmp_47: i64;
                    ((*{
                        __tmp_47 = 1_i64;
                        &raw mut (*t.subscript_move(
                            &mut __tmp_47,
                            |__k| cpp_move_unsafe!(__k),
                            || 0_i32,
                        ))
                    }) == (4))
                }))
                && ({
                    let mut __tmp_48: i64;
                    ((*{
                        __tmp_48 = 2_i64;
                        &raw mut (*t.subscript_move(
                            &mut __tmp_48,
                            |__k| cpp_move_unsafe!(__k),
                            || 0_i32,
                        ))
                    }) == (6))
                }))
                && ({
                    let mut __tmp_49: i64;
                    ((*{
                        __tmp_49 = 3_i64;
                        &raw mut (*t.subscript_move(
                            &mut __tmp_49,
                            |__k| cpp_move_unsafe!(__k),
                            || 0_i32,
                        ))
                    }) == (2))
                })
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
