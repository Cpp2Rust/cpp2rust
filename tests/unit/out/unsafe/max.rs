extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Bag >>)]
pub struct Bag {
    pub n: i32,
}
impl Bag {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Bag>>) {
        let o = (o.as_ptr() as *const Bag);
        (&raw mut (*this).n).write((*o).n);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    }
}
impl LessThanComparableUnsafe for Bag {
    type Result = bool;
    unsafe fn less(
        __lhs: LvalueRefUnsafe<Const<Bag>>,
        __rhs: LvalueRefUnsafe<Const<Bag>>,
    ) -> Self::Result {
        let __lhs = (__lhs.as_ptr() as *const Bag);
        let __rhs = (__rhs.as_ptr() as *const Bag);
        return (unsafe {
            let _a: *const Bag = __lhs;
            operator_lt_4(_a, __rhs)
        });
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
        if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<i32>>::bind(__a),
            LvalueRefUnsafe::<Const<i32>>::bind(__b),
        )) {
            __b
        } else {
            __a
        }
    });
    let mut r2: i32 = (*{
        let __a: *const _ = &mut x3;
        let __b: *const _ = &mut x4;
        if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<i32>>::bind(__b),
            LvalueRefUnsafe::<Const<i32>>::bind(__a),
        )) {
            __b
        } else {
            __a
        }
    });
    let mut r3: i32 = (*{
        let __a: *const _ = p1;
        let __b: *const _ = &mut x2;
        if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<i32>>::bind(__a),
            LvalueRefUnsafe::<Const<i32>>::bind(__b),
        )) {
            __b
        } else {
            __a
        }
    });
    let mut r4: i32 = (*{
        let __a: *const _ = p2;
        let __b: *const _ = &mut x3;
        if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<i32>>::bind(__b),
            LvalueRefUnsafe::<Const<i32>>::bind(__a),
        )) {
            __b
        } else {
            __a
        }
    });
    let mut r5: i32 = {
        let mut __tmp_0: i32 = 30;
        let mut __tmp_1: i32 = 40;
        (*{
            let __a: *const _ = &mut __tmp_0;
            let __b: *const _ = &mut __tmp_1;
            if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i32>>::bind(__a),
                LvalueRefUnsafe::<Const<i32>>::bind(__b),
            )) {
                __b
            } else {
                __a
            }
        })
    };
    assert!(((((((r1) + (r2)) + (r3)) + (r4)) + (r5)) == (56)));
    let mut values: [i32; 4] = [1, 7, 7, 3];
    let mut max: *mut i32 = {
        let mut __tmp_2 = { values.as_mut_ptr() };
        let mut __tmp_3 = { values.as_mut_ptr().offset((4) as isize) };
        let mut __best = __tmp_2.clone();
        if ConvertibleToUnsafe::<bool>::convert_value(
            <*mut i32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*mut i32>>::bind(&__tmp_2),
                LvalueRefUnsafe::<Const<*mut i32>>::bind(&__tmp_3),
            ),
        ) {
            let mut __it = __tmp_2;
            __it.iter_inc();
            while ConvertibleToUnsafe::<bool>::convert_value(
                <*mut i32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(&__it),
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(&__tmp_3),
                ),
            ) {
                if ConvertibleToUnsafe::<bool>::convert_value(
                    <i32 as LessThanComparableUnsafe>::less(
                        LvalueRefUnsafe::<Const<i32>>::bind(__best.iter_deref()),
                        LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),
                    ),
                ) {
                    __best = __it.clone();
                }
                __it.iter_inc();
            }
        }
        __best
    };
    assert!(((max) == (values.as_mut_ptr().offset((1) as isize))));
    assert!(
        ((*{
            let __a: *const _ = (unsafe { pick_3(0) });
            let __b: *const _ = (unsafe { pick_3(1) });
            if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i32>>::bind(__a),
                LvalueRefUnsafe::<Const<i32>>::bind(__b),
            )) {
                __b
            } else {
                __a
            }
        }) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (2))
    );
    assert!(
        ((*{
            let __a: *const _ = (unsafe { pick_3(1) });
            let __b: *const _ = (unsafe { pick_3(0) });
            if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i32>>::bind(__b),
                LvalueRefUnsafe::<Const<i32>>::bind(__a),
            )) {
                __b
            } else {
                __a
            }
        }) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (4))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) = 0;
    assert!(
        ({
            let mut __tmp_5: Bag = ZeroInitializationUnsafe::zero_init();
            let mut __tmp_7: Bag = ZeroInitializationUnsafe::zero_init();
            (((*match (
                ({
                    (unsafe { make_5(&raw mut __tmp_5, 1) });
                    &mut __tmp_5
                } as *const Bag),
                ({
                    (unsafe { make_5(&raw mut __tmp_7, 2) });
                    &mut __tmp_7
                } as *const Bag),
            ) {
                (__tmp_4, __tmp_6) => {
                    let __a: *const _ = __tmp_4;
                    let __b: *const _ = __tmp_6;
                    if ConvertibleToUnsafe::<bool>::convert_value(
                        <Bag as LessThanComparableUnsafe>::less(
                            LvalueRefUnsafe::<Const<Bag>>::bind(__a),
                            LvalueRefUnsafe::<Const<Bag>>::bind(__b),
                        ),
                    ) {
                        __b
                    } else {
                        __a
                    }
                }
            })
            .n) == (2))
        }) && ({
            let mut __tmp_9: Bag = ZeroInitializationUnsafe::zero_init();
            let mut __tmp_11: Bag = ZeroInitializationUnsafe::zero_init();
            (((*match (
                ({
                    (unsafe { make_5(&raw mut __tmp_9, 1) });
                    &mut __tmp_9
                } as *const Bag),
                ({
                    (unsafe { make_5(&raw mut __tmp_11, 2) });
                    &mut __tmp_11
                } as *const Bag),
            ) {
                (__tmp_8, __tmp_10) => {
                    let __a: *const _ = __tmp_8;
                    let __b: *const _ = __tmp_10;
                    if ConvertibleToUnsafe::<bool>::convert_value(
                        <Bag as LessThanComparableUnsafe>::less(
                            LvalueRefUnsafe::<Const<Bag>>::bind(__b),
                            LvalueRefUnsafe::<Const<Bag>>::bind(__a),
                        ),
                    ) {
                        __b
                    } else {
                        __a
                    }
                }
            })
            .n) == (1))
        })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (0)));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                largest = (({
                    let mut __tmp_13: u64 = (largest as u64);
                    (*match ((&mut ((unsafe { size_of_2(i) }) as u64) as *const u64),) {
                        (__tmp_12,) => {
                            let __a: *const _ = &mut __tmp_13;
                            let __b: *const _ = __tmp_12;
                            if ConvertibleToUnsafe::<bool>::convert_value(
                                <u64 as LessThanComparableUnsafe>::less(
                                    LvalueRefUnsafe::<Const<u64>>::bind(__a),
                                    LvalueRefUnsafe::<Const<u64>>::bind(__b),
                                ),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        }
                    })
                }) as usize);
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_0);
    std::cell::LazyCell::force(&*&raw const xs_1);
}
