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
    (*if c {
        (&mut a as *mut i32)
    } else {
        (&mut b as *mut i32)
    })
    .prefix_inc();
    return (((a) * (10)) + (b));
}
pub unsafe fn lehmer_3(mut sigma: *const u32, mut len: u32, mut code: *mut u32) {
    object!(items, (CxxVector<u32>), |items| Constructor::constructor(
        (items),
        ((len as usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (len)) {
            'for_body: {
                (*CxxVector::element((&mut items).bind_lvalue(), (i as usize))) = i;
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (len)) {
            'for_body: {
                object!(it, (RandomAccessIterator<u32>), |it| {
                    temporary!(__tmp_0: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_1: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    {
                        let __it = (temporary!(
                            __tmp_0,
                            (&raw mut __tmp_0).write(CxxVector::begin((&mut items).bind_lvalue()))
                        ))
                        .bind_parameter_object()
                        .as_ptr();
                        let __last = (temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(CxxVector::end((&mut items).bind_lvalue()))
                        ))
                        .bind_parameter_object()
                        .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !<u32 as Cpp17EqualityComparable<_, _>>::is_equal(
                            {
                                let mut __r: <RandomAccessIterator<u32>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
                                Indirection::indirection(&raw mut __r, __it.bind_lvalue_const());
                                __r
                            },
                            (&(*sigma.offset((i) as isize))).bind_lvalue_const(),
                        ) {
                            let mut __r: <RandomAccessIterator<u32>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                            PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue());
                        }
                        MoveConstructible::move_constructor((it), __it.bind_rvalue());
                    }
                });
                {
                    temporary!(__tmp_2: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    assert!(NotEqualComparable::is_not_equal(
                        (&mut it).bind_lvalue_const(),
                        (temporary!(
                            __tmp_2,
                            (&raw mut __tmp_2).write(CxxVector::end((&mut items).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    ))
                };
                {
                    temporary!(__tmp_4: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    (*code.offset((i) as isize)) = ((match ((temporary!(
                        __tmp_4,
                        (&raw mut __tmp_4).write(CxxVector::begin((&mut items).bind_lvalue()))
                    )
                        as *const RandomAccessIterator<u32>),)
                    {
                        (__tmp_3,) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut it).bind_lvalue_const(),
                                (__tmp_3).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as u32)
                };
                {
                    temporary!(__tmp_5: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    {
                        let mut __v: RandomAccessIterator<u32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::erase(
                            (&mut items).bind_lvalue(),
                            (temporary!(
                                __tmp_5,
                                CopyConstructible::copy_constructor(
                                    (&raw mut __tmp_5),
                                    (&mut it).bind_lvalue_const()
                                )
                            ))
                            .bind_parameter_object(),
                        ));
                    }
                };
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn sum_4(v: *mut CxxVector<i32>) -> i32 {
    let mut s: i32 = 0;
    {
        object!(it, (RandomAccessIterator<i32>), |it| (it)
            .write(CxxVector::begin((v).bind_lvalue())));
        'loop_: while {
            temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            NotEqualComparable::is_not_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_6,
                    (&raw mut __tmp_6).write(CxxVector::end((v).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                s += (*(({
                    let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                        ZeroInitialization::zero_init();
                    Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
                    __r
                })
                .as_ptr() as *mut i32));
            }
            {
                let mut __r: <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult =
                    ZeroInitialization::zero_init();
                PrefixIncrement::prefix_increment(&raw mut __r, (&mut it).bind_lvalue());
                __r.as_ptr()
            };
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
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    assert!(((sum_4(&mut v,)) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
