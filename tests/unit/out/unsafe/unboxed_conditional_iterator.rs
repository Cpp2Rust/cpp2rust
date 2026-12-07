#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn median_0(mut w: i32, mut n: i32, mut nw: i32) -> i32 {
    let mx: i32 = if ((w) > (n)) { w } else { n };
    let mn: i32 = (((w) + (n)) - (mx));
    if ((nw) > (mx)) {
        return mn;
    } else if ((nw) < (mn)) {
        return mx;
    }
    return (((n) + (w)) - (nw));
}
pub unsafe fn at_least_1(mut w: i32, mut lo: i32) -> i32 {
    let bound: i32 = lo;
    return if ((w) > (bound)) { w } else { bound };
}
pub unsafe fn assign_2(mut c: bool, mut v: i32) -> i32 {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    (*if c {
        (&mut a as *mut i32)
    } else {
        (&mut b as *mut i32)
    }) = v;
    PrefixIncrement::prefix_increment(
        (if c {
            (&mut a as *mut i32)
        } else {
            (&mut b as *mut i32)
        })
        .bind_lvalue(),
    );
    return (((a) * (10)) + (b));
}
pub unsafe fn lehmer_3(mut sigma: *const u32, mut len: u32, mut code: *mut u32) {
    let mut items: UnsafeCxxVector<u32> = {
        let mut __v: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ((len as usize),));
        __v
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (len)) {
            'for_body: {
                (*UnsafeCxxVector::element((&mut items).bind_lvalue(), (i as usize))) = i;
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (len)) {
            'for_body: {
                let mut it: UnsafeRandomAccessIterator<u32> = {
                    let mut __tmp_0 = { UnsafeCxxVector::begin((&mut items).bind_lvalue()) };
                    let mut __tmp_1 = { UnsafeCxxVector::end((&mut items).bind_lvalue()) };
                    let mut __it = (__tmp_0).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_1).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&(*sigma.offset((i) as isize))).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                };
                assert!(NotEqualComparable::is_not_equal(
                    (&mut it).bind_lvalue_const(),
                    (&mut { UnsafeCxxVector::end((&mut items).bind_lvalue()) }).bind_lvalue_const()
                ));
                (*code.offset((i) as isize)) =
                    ((match ((&mut { UnsafeCxxVector::begin((&mut items).bind_lvalue()) }
                        as *const UnsafeRandomAccessIterator<u32>),)
                    {
                        (__tmp_3,) => {
                            object!(__r, isize, |__this| Subtraction::subtraction(
                                __this,
                                (&mut it).bind_lvalue_const(),
                                (__tmp_3).bind_lvalue_const()
                            ));
                            move_constructed(&raw mut __r)
                        }
                    }) as u32);
                UnsafeCxxVector::erase(
                    (&mut items).bind_lvalue(),
                    <UnsafeRandomAccessIterator<u32>>::from((it).clone()),
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
}
pub unsafe fn sum_4(v: *mut UnsafeCxxVector<i32>) -> i32 {
    let mut s: i32 = 0;
    {
        let mut it: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin((v).bind_lvalue());
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (&mut { UnsafeCxxVector::end((v).bind_lvalue()) }).bind_lvalue_const(),
        ) {
            'for_body: {
                s += (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr());
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((median_0(1, 5, 7,)) == (1)));
    assert!(((median_0(1, 5, 0,)) == (5)));
    assert!(((median_0(1, 5, 3,)) == (3)));
    assert!(((at_least_1(1, 3,)) == (3)));
    assert!(((at_least_1(4, 3,)) == (4)));
    assert!(((assign_2(true, 5,)) == (62)));
    assert!(((assign_2(false, 5,)) == (16)));
    let mut sigma: [u32; 4] = [2_u32, 0_u32, 3_u32, 1_u32];
    let mut code: [u32; 4] = [0_u32; 4];
    lehmer_3((sigma.as_mut_ptr()).cast_const(), 4_u32, code.as_mut_ptr());
    assert!(
        ((((code[(0) as usize]) == (2_u32)) && ((code[(1) as usize]) == (0_u32)))
            && ((code[(2) as usize]) == (1_u32)))
            && ((code[(3) as usize]) == (0_u32))
    );
    let mut v: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1, 2, 3]) }).bind_parameter_object(),),
        );
        __v
    };
    assert!(((sum_4(&mut v,)) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
