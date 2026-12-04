extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_eq(this: *const Self, o: *const P) -> bool {
        return (((*this).x) == ((*o).x));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec<i32> = Vec::new();
    {
        let mut __tmp_0: i32 = 1;
        v.push_moved(&mut __tmp_0)
    };
    {
        let mut __tmp_1: i32 = 2;
        v.push_moved(&mut __tmp_1)
    };
    {
        let mut __tmp_2: i32 = 3;
        v.push_moved(&mut __tmp_2)
    };
    let mut v_begin: UnsafeRandomAccessIterator<i32> = v.begin();
    let mut v_end: UnsafeRandomAccessIterator<i32> = v.end();
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_3 = { (v_end).clone() };
        let mut __it = (v_begin).clone();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <UnsafeRandomAccessIterator<i32>>::not_equal(
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const __it),
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const __tmp_3),
            ),
        ) && !ConvertibleToUnsafe::<bool>::convert_value(<i32>::equal(
            LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),
            LvalueRefUnsafe::<Const<i32>>::bind(&raw const 2),
        )) {
            __it.iter_inc();
        }
        __it
    };
    let mut v_result_true: bool =
        ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::not_equal(
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const it),
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const v.end()),
        ));
    let mut m: UnsafeMap<i32, (i32, f64)> = UnsafeMap::new();
    {
        let mut __tmp_4: i32;
        (*{
            __tmp_4 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_4, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_5: i32;
        (*{
            __tmp_5 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_5, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_6, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 3_f64
    };
    let mut m_begin: UnsafeBidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: UnsafeBidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool =
        ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::not_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i32, f64)>>>::bind(
                &raw const m_begin,
            ),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i32, f64)>>>::bind(
                &raw const m_end,
            ),
        ));
    assert!(
        ((v_result_true) && (m_result_true))
            && (ConvertibleToUnsafe::<bool>::convert_value(
                WeaklyEqualityComparableWithUnsafe::equal(
                    LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const {
                        let mut __tmp_7 = { v.begin() };
                        let mut __tmp_8 = { v.begin() };
                        let mut __it = (__tmp_7).clone();
                        while ConvertibleToUnsafe::<bool>::convert_value(
                            <UnsafeRandomAccessIterator<i32>>::not_equal(
                                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                                    &raw const __it,
                                ),
                                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                                    &raw const __tmp_8,
                                ),
                            ),
                        ) && !ConvertibleToUnsafe::<bool>::convert_value(<i32>::equal(
                            LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),
                            LvalueRefUnsafe::<Const<i32>>::bind(&raw const 2),
                        )) {
                            __it.iter_inc();
                        }
                        __it
                    }),
                    LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                        &raw const v.begin()
                    ),
                )
            ))
    );
    let mut w: Vec<i32> = Vec::from([1, 2, 3, 4, 5]);
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const {
                let mut __tmp_9 = { w.begin().iter_add(2_isize) };
                let mut __tmp_10 = { w.end() };
                let mut __it = (__tmp_9).clone();
                while ConvertibleToUnsafe::<bool>::convert_value(
                    <UnsafeRandomAccessIterator<i32>>::not_equal(
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                            &raw const __it,
                        ),
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                            &raw const __tmp_10,
                        ),
                    ),
                ) && !ConvertibleToUnsafe::<bool>::convert_value(<i32>::equal(
                    LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),
                    LvalueRefUnsafe::<Const<i32>>::bind(&raw const 4),
                )) {
                    __it.iter_inc();
                }
                __it
            }),
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                &raw const w.begin().iter_add(3_isize)
            ),
        )
    ));
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const {
                let mut __tmp_11 = { w.begin().iter_add(2_isize) };
                let mut __tmp_12 = { w.end() };
                let mut __it = (__tmp_11).clone();
                while ConvertibleToUnsafe::<bool>::convert_value(
                    <UnsafeRandomAccessIterator<i32>>::not_equal(
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                            &raw const __it,
                        ),
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                            &raw const __tmp_12,
                        ),
                    ),
                ) && !ConvertibleToUnsafe::<bool>::convert_value(<i32>::equal(
                    LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),
                    LvalueRefUnsafe::<Const<i32>>::bind(&raw const 1),
                )) {
                    __it.iter_inc();
                }
                __it
            }),
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const w.end()),
        )
    ));
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&raw const {
                let mut __tmp_13 = { w.begin().iter_add(2_isize) };
                let mut __tmp_14 = { w.begin().iter_add(4_isize) };
                let mut __it = (__tmp_13).clone();
                while ConvertibleToUnsafe::<bool>::convert_value(
                    <UnsafeRandomAccessIterator<i32>>::not_equal(
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                            &raw const __it,
                        ),
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                            &raw const __tmp_14,
                        ),
                    ),
                ) && !ConvertibleToUnsafe::<bool>::convert_value(<i32>::equal(
                    LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),
                    LvalueRefUnsafe::<Const<i32>>::bind(&raw const 5),
                )) {
                    __it.iter_inc();
                }
                __it
            }),
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(
                &raw const w.begin().iter_add(4_isize)
            ),
        )
    ));
    let mut p: Vec<P> = Vec::from([P { x: 0 }, P { x: 1 }, P { x: 2 }]);
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::equal(
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<P>>>::bind(&raw const {
                let mut __tmp_15 = { p.begin() };
                let mut __tmp_16 = { p.end() };
                let mut __it = (__tmp_15).clone();
                while ConvertibleToUnsafe::<bool>::convert_value(
                    <UnsafeRandomAccessIterator<P>>::not_equal(
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<P>>>::bind(
                            &raw const __it,
                        ),
                        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<P>>>::bind(
                            &raw const __tmp_16,
                        ),
                    ),
                ) && !ConvertibleToUnsafe::<bool>::convert_value(<P>::equal(
                    LvalueRefUnsafe::<Const<P>>::bind(__it.iter_deref()),
                    LvalueRefUnsafe::<Const<P>>::bind(&raw const (P { x: 1 })),
                )) {
                    __it.iter_inc();
                }
                __it
            }),
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<P>>>::bind(
                &raw const p.begin().iter_add(1_isize)
            ),
        )
    ));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
