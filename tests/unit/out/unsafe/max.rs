#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut calls_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut xs_1: std::cell::LazyCell<[i32; 2]> = std::cell::LazyCell::new(|| unsafe { [1, 2] });
pub unsafe fn size_of_2(mut i: i32) -> usize {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return (((i) * (3)) as usize);
}
pub unsafe fn pick_3(mut i: i32) -> *mut i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut xs_1))[(i) as usize];
}
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Bag >>)]
pub struct Bag {
    pub n: i32,
}
impl Bag {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Bag>>) {
        let o = (o.as_ptr() as *const Bag);
        (&raw mut (*this).n).write((*o).n);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    }
}
pub unsafe fn operator_lt_4(a: *const Bag, b: *const Bag) -> bool {
    return (((*a).n) < ((*b).n));
}
pub unsafe fn make_5(__return: *mut Bag, mut n: i32) {
    Bag::constructor_1(__return, n);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 1;
    let mut x2: i32 = 2;
    let mut x3: i32 = 10;
    let mut x4: i32 = 20;
    let mut p1: *mut i32 = (&mut x1 as *mut i32);
    let mut p2: *mut i32 = (&mut x2 as *mut i32);
    let mut r1: i32 = (*{
        let __a: *const _ = &mut x1;
        let __b: *const _ = &mut x2;
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r2: i32 = (*{
        let __a: *const _ = &mut x3;
        let __b: *const _ = &mut x4;
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r3: i32 = (*{
        let __a: *const _ = p1;
        let __b: *const _ = &mut x2;
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r4: i32 = (*{
        let __a: *const _ = p2;
        let __b: *const _ = &mut x3;
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r5: i32 = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = 30);
            temporary!(__tmp_1 = 40);
            (*{
                let __a: *const _ = &mut __tmp_0;
                let __b: *const _ = &mut __tmp_1;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    };
    assert!(((((((r1) + (r2)) + (r3)) + (r4)) + (r5)) == (56)));
    let mut values: [i32; 4] = [1, 7, 7, 3];
    object!(max, (*mut i32), |max| {
        temporary!(__tmp_2: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut i32 = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_2 = values.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_3 = values.as_mut_ptr().offset((4) as isize)))
                .bind_parameter_object()
                .as_ptr();
            CopyConstructible::copy_constructor((max), __it.bind_lvalue_const());
            if NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                let mut __r: <*mut i32 as PrefixIncrement>::PrefixIncrementResult =
                    ZeroInitialization::zero_init();
                PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    if <i32 as LessThanComparable<_, _, _>>::is_less(
                        {
                            let mut __r: <*mut i32 as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, (max).bind_lvalue_const());
                            __r
                        },
                        {
                            let mut __r: <*mut i32 as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __it.bind_lvalue_const());
                            __r
                        },
                    ) {
                        CopyAssignable::copy_assign((max), __it.bind_lvalue_const());
                    }
                    let mut __r: <*mut i32 as PrefixIncrement>::PrefixIncrementResult =
                        ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue());
                }
            }
        }
    });
    assert!(((max) == (values.as_mut_ptr().offset((1) as isize))));
    assert!(
        ((*{
            let __a: *const _ = pick_3(0);
            let __b: *const _ = pick_3(1);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (2))
    );
    assert!(
        ((*{
            let __a: *const _ = pick_3(1);
            let __b: *const _ = pick_3(0);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (4))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) = 0;
    {
        temporary!(__tmp_5: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_7: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_9: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_11: Bag = ZeroInitialization::zero_init());
        assert!(
            (((*match (
                (temporary!(__tmp_5, make_5(&raw mut __tmp_5, 1,)) as *const Bag),
                (temporary!(__tmp_7, make_5(&raw mut __tmp_7, 2,)) as *const Bag),
            ) {
                (__tmp_4, __tmp_6) => {
                    {
                        let __a: *const _ = __tmp_4;
                        let __b: *const _ = __tmp_6;
                        if LessThanComparable::is_less(
                            __a.bind_lvalue_const(),
                            __b.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                }
            })
            .n) == (2))
                && (((*match (
                    (temporary!(__tmp_9, make_5(&raw mut __tmp_9, 1,)) as *const Bag),
                    (temporary!(__tmp_11, make_5(&raw mut __tmp_11, 2,)) as *const Bag),
                ) {
                    (__tmp_8, __tmp_10) => {
                        {
                            let __a: *const _ = __tmp_8;
                            let __b: *const _ = __tmp_10;
                            if LessThanComparable::is_less(
                                __b.bind_lvalue_const(),
                                __a.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        }
                    }
                })
                .n) == (1))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (0)));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                {
                    temporary!(__tmp_13: u64 = ZeroInitialization::zero_init());
                    temporary!(__tmp_14: u64 = ZeroInitialization::zero_init());
                    largest = (({
                        temporary!(__tmp_14 = (largest as u64));
                        (*match ((temporary!(__tmp_13 = (size_of_2(i,) as u64)) as *const u64),) {
                            (__tmp_12,) => {
                                let __a: *const _ = &mut __tmp_14;
                                let __b: *const _ = __tmp_12;
                                if LessThanComparable::is_less(
                                    __a.bind_lvalue_const(),
                                    __b.bind_lvalue_const(),
                                ) {
                                    __b
                                } else {
                                    __a
                                }
                            }
                        })
                    }) as usize)
                };
            }
            i.prefix_inc();
        }
    }
    assert!(
        ((largest) == (6_usize))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (3))
    );
    return 0;
}
impl LessThanComparable<Bag, LvalueRef<Const<Bag>>, LvalueRef<Const<Bag>>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) {
        let a = (a.as_ptr() as *const Bag);
        let b = (b.as_ptr() as *const Bag);
        __return.write(
            ({
                let _a: *const Bag = a;
                operator_lt_4(_a, b)
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
        let a = (a.as_ptr() as *const Bag);
        let b = (b.as_ptr() as *const Bag);
        {
            temporary!(__tmp_15: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_15 = ({
                            let _a: *const Bag = a;
                            operator_lt_4(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_15),
                    )
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_0);
    std::cell::LazyCell::force(&*&raw const xs_1);
}
