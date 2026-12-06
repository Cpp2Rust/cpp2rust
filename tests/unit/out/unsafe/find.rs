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
comparisons_unsafe!(
    P,
    is_equal = |__lhs, __rhs| { (unsafe { P::operator_eq(&raw const (*__lhs), __rhs,) }) },
);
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
        while <UnsafeRandomAccessIterator<i32> as NotEqualComparableUnsafe>::is_not_equal(
            (&__it).bind(),
            (&__tmp_3).bind(),
        ) && !<i32 as Cpp17EqualityComparableUnsafe<i32>>::is_equal(
            __it.iter_deref().bind(),
            (&2).bind(),
        ) {
            __it.iter_inc();
        }
        __it
    };
    let mut v_result_true: bool = match ((&mut v.end() as *const UnsafeRandomAccessIterator<i32>),)
    {
        (__tmp_4,) => NotEqualComparableUnsafe::is_not_equal((&mut it).bind(), (__tmp_4).bind()),
    };
    let mut m: UnsafeMap<i32, (i32, f64)> = UnsafeMap::new();
    {
        let mut __tmp_5: i32;
        (*{
            __tmp_5 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_5, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_6, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_7: i32;
        (*{
            __tmp_7 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_7, |__k| cpp_move_unsafe!(__k), || 0_f64))
        }) = 3_f64
    };
    let mut m_begin: UnsafeBidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: UnsafeBidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool =
        NotEqualComparableUnsafe::is_not_equal((&mut m_begin).bind(), (&mut m_end).bind());
    assert!(
        ((v_result_true) && (m_result_true))
            && (match (
                (&mut {
                    let mut __tmp_9 = { v.begin() };
                    let mut __tmp_10 = { v.begin() };
                    let mut __it = (__tmp_9).clone();
                    while
                        <UnsafeRandomAccessIterator<i32> as NotEqualComparableUnsafe>::is_not_equal(
                            (&__it).bind(),
                            (&__tmp_10).bind(),
                        ) && !<i32 as Cpp17EqualityComparableUnsafe<i32>>::is_equal(
                            __it.iter_deref().bind(),
                            (&2).bind(),
                        )
                    {
                        __it.iter_inc();
                    }
                    __it
                } as *const UnsafeRandomAccessIterator<i32>),
                (&mut v.begin() as *const UnsafeRandomAccessIterator<i32>),
            ) {
                (__tmp_8, __tmp_11) => {
                    Cpp17EqualityComparableUnsafe::is_equal((__tmp_8).bind(), (__tmp_11).bind())
                }
            })
    );
    let mut w: Vec<i32> = Vec::from([1, 2, 3, 4, 5]);
    assert!(match (
        (&mut {
            let mut __tmp_13 = { w.begin().iter_add(2_isize) };
            let mut __tmp_14 = { w.end() };
            let mut __it = (__tmp_13).clone();
            while <UnsafeRandomAccessIterator<i32> as NotEqualComparableUnsafe>::is_not_equal(
                (&__it).bind(),
                (&__tmp_14).bind(),
            ) && !<i32 as Cpp17EqualityComparableUnsafe<i32>>::is_equal(
                __it.iter_deref().bind(),
                (&4).bind(),
            ) {
                __it.iter_inc();
            }
            __it
        } as *const UnsafeRandomAccessIterator<i32>),
        (&mut w.begin().iter_add(3_isize) as *const UnsafeRandomAccessIterator<i32>),
    ) {
        (__tmp_12, __tmp_15) => {
            Cpp17EqualityComparableUnsafe::is_equal((__tmp_12).bind(), (__tmp_15).bind())
        }
    });
    assert!(match (
        (&mut {
            let mut __tmp_17 = { w.begin().iter_add(2_isize) };
            let mut __tmp_18 = { w.end() };
            let mut __it = (__tmp_17).clone();
            while <UnsafeRandomAccessIterator<i32> as NotEqualComparableUnsafe>::is_not_equal(
                (&__it).bind(),
                (&__tmp_18).bind(),
            ) && !<i32 as Cpp17EqualityComparableUnsafe<i32>>::is_equal(
                __it.iter_deref().bind(),
                (&1).bind(),
            ) {
                __it.iter_inc();
            }
            __it
        } as *const UnsafeRandomAccessIterator<i32>),
        (&mut w.end() as *const UnsafeRandomAccessIterator<i32>),
    ) {
        (__tmp_16, __tmp_19) => {
            Cpp17EqualityComparableUnsafe::is_equal((__tmp_16).bind(), (__tmp_19).bind())
        }
    });
    assert!(match (
        (&mut {
            let mut __tmp_21 = { w.begin().iter_add(2_isize) };
            let mut __tmp_22 = { w.begin().iter_add(4_isize) };
            let mut __it = (__tmp_21).clone();
            while <UnsafeRandomAccessIterator<i32> as NotEqualComparableUnsafe>::is_not_equal(
                (&__it).bind(),
                (&__tmp_22).bind(),
            ) && !<i32 as Cpp17EqualityComparableUnsafe<i32>>::is_equal(
                __it.iter_deref().bind(),
                (&5).bind(),
            ) {
                __it.iter_inc();
            }
            __it
        } as *const UnsafeRandomAccessIterator<i32>),
        (&mut w.begin().iter_add(4_isize) as *const UnsafeRandomAccessIterator<i32>),
    ) {
        (__tmp_20, __tmp_23) => {
            Cpp17EqualityComparableUnsafe::is_equal((__tmp_20).bind(), (__tmp_23).bind())
        }
    });
    let mut p: Vec<P> = Vec::from([P { x: 0 }, P { x: 1 }, P { x: 2 }]);
    assert!(match (
        (&mut {
            let mut __tmp_25 = { p.begin() };
            let mut __tmp_26 = { p.end() };
            let mut __it = (__tmp_25).clone();
            while <UnsafeRandomAccessIterator<P> as NotEqualComparableUnsafe>::is_not_equal(
                (&__it).bind(),
                (&__tmp_26).bind(),
            ) && !<P as Cpp17EqualityComparableUnsafe<P>>::is_equal(
                __it.iter_deref().bind(),
                (&(P { x: 1 })).bind(),
            ) {
                __it.iter_inc();
            }
            __it
        } as *const UnsafeRandomAccessIterator<P>),
        (&mut p.begin().iter_add(1_isize) as *const UnsafeRandomAccessIterator<P>),
    ) {
        (__tmp_24, __tmp_27) => {
            Cpp17EqualityComparableUnsafe::is_equal((__tmp_24).bind(), (__tmp_27).bind())
        }
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
