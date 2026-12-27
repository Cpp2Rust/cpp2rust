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
pub unsafe fn pick_3(mut i: i32) -> LvalueRef<i32> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return LvalueRef::bind(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut xs_1))[(i) as usize],
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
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
pub unsafe fn operator_lt_4(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = (a.as_ptr() as *const Bag);
    let b = (b.as_ptr() as *const Bag);
    return (((*a).n) < ((*b).n));
}
pub unsafe fn make_5(__return: *mut Bag, mut n: i32) {
    Bag::constructor_1(__return, n);
    return;
}
pub unsafe fn clamp_6(mut x: i32, mut lo: i32, mut hi: i32) -> i32 {
    return (*{
        let __a: *const _ = ({
            let __a: *const _ = (&mut x);
            let __b: *const _ = (&mut lo);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        });
        let __b: *const _ = (&mut hi);
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
}
pub unsafe fn larger_7(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    return LvalueRef::bind({
        let __a: *const _ = (a);
        let __b: *const _ = (b);
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
}
pub unsafe fn max_references_8() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let r: *const i32 = {
        let __a: *const _ = (&mut a);
        let __b: *const _ = (&mut b);
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    };
    b = 9;
    assert!(((*r) == (9)));
    let mut p: *const i32 = ({
        let __a: *const _ = (&mut a);
        let __b: *const _ = (&mut b);
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    a = -4_i32;
    assert!(
        (((*p) == (-4_i32))
            && (((larger_7(LvalueRef::bind(&a), LvalueRef::bind(&b),)).as_ptr() as *const i32)
                == ((&mut b as *mut i32).cast_const())))
    );
    let mut i: i32 = 0;
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_1 = 5);
                (*match ((&mut (i.postfix_inc()) as *const i32),) {
                    (__tmp_0,) => {
                        let __a: *const _ = (__tmp_0);
                        let __b: *const _ = (&mut __tmp_1);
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
            }) == (5))
                && ((i) == (1)))
        )
    };
}
pub static mut less_calls_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Reversed {
    pub n: i32,
}
impl Reversed {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = (this.as_ptr() as *const Reversed);
        let o = (o.as_ptr() as *const Reversed);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_9)).prefix_inc();
        return (((*this).n) > ((*o).n));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = (this.as_ptr() as *const Reversed);
        let o = (o.as_ptr() as *const Reversed);
        return (((*this).n) == ((*o).n));
    }
}
pub type Level = i32;
pub const Level_kLow: Level = 0;
pub const Level_kHigh: Level = 1;
pub unsafe fn max_arrays_10() {
    let mut a: [Reversed; 2] = ([Reversed { n: 1 }, Reversed { n: 2 }]);
    let mut b: [Reversed; 2] = ([Reversed { n: 1 }, Reversed { n: 3 }]);
    object!(largest, ([Reversed; 2]), |largest| Constructor::construct(
        (largest),
        ((&raw const *({
            let __a: *const _ = (&mut a);
            let __b: *const _ = (&mut b);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }))
            .bind_lvalue_const(),)
    ));
    assert!(
        (((largest[(1_usize)].n) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_9)) == (4)))
    );
    assert!(
        (((&(*{
            let __a: *const _ = (&mut a);
            let __b: *const _ = (&mut b);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }))[(1_usize)]
            .n)
            == (3))
    );
    let mut c: [i32; 2] = ([1, 5]);
    let mut d: [i32; 2] = ([1, 7]);
    assert!(
        ((((&(*{
            let __a: *const _ = (&mut c);
            let __b: *const _ = (&mut d);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }))[(1_usize)])
            == (7))
            && (((&(*{
                let __a: *const _ = (&mut c);
                let __b: *const _ = (&mut d);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }))[(1_usize)])
                == (5)))
    );
    assert!(
        ((((((LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        ))) && (!LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!(Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))))
    );
    let mut e: (Reversed, i32) = ((Reversed { n: 1 }), (1));
    let mut f: (Reversed, i32) = ((Reversed { n: 2 }), (0));
    assert!(
        (((((*{
            let __a: *const _ = (&mut e);
            let __b: *const _ = (&mut f);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .0
        .n) == (1))
            && (LessThanComparable::is_less(
                (&mut f).bind_lvalue_const(),
                (&mut e).bind_lvalue_const()
            )))
            && (NotEqualComparable::is_not_equal(
                (&mut e).bind_lvalue_const(),
                (&mut f).bind_lvalue_const()
            )))
    );
    let mut low: Level = Level_kLow;
    let mut high: Level = Level_kHigh;
    assert!(
        ((*{
            let __a: *const _ = (&mut low);
            let __b: *const _ = (&mut high);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == (Level_kHigh))
    );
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
        let __a: *const _ = (&mut x1);
        let __b: *const _ = (&mut x2);
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r2: i32 = (*{
        let __a: *const _ = (&mut x3);
        let __b: *const _ = (&mut x4);
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r3: i32 = (*{
        let __a: *const _ = (p1);
        let __b: *const _ = (&mut x2);
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r4: i32 = (*{
        let __a: *const _ = (p2);
        let __b: *const _ = (&mut x3);
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    let mut r5: i32 = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2 = 30);
            temporary!(__tmp_3 = 40);
            (*{
                let __a: *const _ = (&mut __tmp_2);
                let __b: *const _ = (&mut __tmp_3);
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
        temporary!(__tmp_4: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_4 = values.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_5 = values.as_mut_ptr().offset((4) as isize)))
                .bind_parameter_object()
                .as_ptr();
            Constructor::construct((max), (__it.bind_lvalue_const(),));
            if NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    if LessThanComparable::is_less(
                        Indirection::indirection((max).bind_lvalue_const()),
                        Indirection::indirection(__it.bind_lvalue_const()),
                    ) {
                        CopyAssignable::copy_assign((max).bind_lvalue(), __it.bind_lvalue_const());
                    }
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
            }
        }
    });
    assert!(((max) == (values.as_mut_ptr().offset((1) as isize))));
    assert!(
        (((*{
            let __a: *const _ = ((pick_3(0)).as_ptr() as *mut i32);
            let __b: *const _ = ((pick_3(1)).as_ptr() as *mut i32);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (2)))
    );
    assert!(
        (((*{
            let __a: *const _ = ((pick_3(1)).as_ptr() as *mut i32);
            let __b: *const _ = ((pick_3(0)).as_ptr() as *mut i32);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (4)))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) = 0;
    {
        temporary!(__tmp_7: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_9: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_11: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_13: Bag = ZeroInitialization::zero_init());
        assert!(
            ((((*match (
                (temporary!(__tmp_7, make_5(&raw mut __tmp_7, 1,)) as *const Bag),
                (temporary!(__tmp_9, make_5(&raw mut __tmp_9, 2,)) as *const Bag),
            ) {
                (__tmp_6, __tmp_8) => {
                    {
                        let __a: *const _ = (__tmp_6);
                        let __b: *const _ = (__tmp_8);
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
                    (temporary!(__tmp_11, make_5(&raw mut __tmp_11, 1,)) as *const Bag),
                    (temporary!(__tmp_13, make_5(&raw mut __tmp_13, 2,)) as *const Bag),
                ) {
                    (__tmp_10, __tmp_12) => {
                        {
                            let __a: *const _ = (__tmp_10);
                            let __b: *const _ = (__tmp_12);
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
                .n) == (1)))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (0)));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                {
                    temporary!(__tmp_15: u64 = ZeroInitialization::zero_init());
                    temporary!(__tmp_16: u64 = ZeroInitialization::zero_init());
                    largest = (({
                        temporary!(__tmp_16 = (largest as u64));
                        (*match ((temporary!(__tmp_15 = (size_of_2(i,) as u64)) as *const u64),) {
                            (__tmp_14,) => {
                                let __a: *const _ = (&mut __tmp_16);
                                let __b: *const _ = (__tmp_14);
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
        (((largest) == (6_usize))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (3)))
    );
    assert!((((clamp_6(7, 0, 5,)) == (5)) && ((clamp_6(-3_i32, 0, 5,)) == (0))));
    max_references_8();
    max_arrays_10();
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_lt_4(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Reversed {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Reversed {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_0);
    std::cell::LazyCell::force(&*&raw const xs_1);
    std::cell::LazyCell::force(&*&raw const less_calls_9);
}
