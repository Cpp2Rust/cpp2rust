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
pub struct Bag {
    pub n: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Bag {
    unsafe fn constructor(this: *mut Self, (mut n,): (i32,)) {
        (&raw mut (*this).n).write(n);
    }
}
impl ConvertibleToUnsafe<Bag> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Bag {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Bag as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Bag> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Bag {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Bag as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Bag> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Bag {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Bag>>,)) {
        let o = (o.as_ptr() as *const Bag);
        (&raw mut (*this).n).write((*o).n);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Bag {}
impl ConvertibleToUnsafe<Bag> for LvalueRefUnsafe<Const<Bag>> {}
impl std::cmp::Ord for Bag {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if operator_lt_4((self as *const Self), (other as *const Self)) {
                std::cmp::Ordering::Less
            } else if operator_lt_4((other as *const Self), (self as *const Self)) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for Bag {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Bag {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            !(operator_lt_4((self as *const Self), (other as *const Self)))
                && !(operator_lt_4((other as *const Self), (self as *const Self)))
        }
    }
}
impl std::cmp::Eq for Bag {}
pub unsafe fn operator_lt_4(a: *const Bag, b: *const Bag) -> bool {
    return (((*a).n) < ((*b).n));
}
pub unsafe fn make_5(__return: *mut Bag, mut n: i32) {
    <Bag as ConstructibleFromUnsafe<(i32,)>>::constructor(__return, (n,));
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
        if *__a < *__b { __b } else { __a }
    });
    let mut r2: i32 = (*{
        let __a: *const _ = &mut x3;
        let __b: *const _ = &mut x4;
        if *__b < *__a { __b } else { __a }
    });
    let mut r3: i32 = (*{
        let __a: *const _ = p1;
        let __b: *const _ = &mut x2;
        if *__a < *__b { __b } else { __a }
    });
    let mut r4: i32 = (*{
        let __a: *const _ = p2;
        let __b: *const _ = &mut x3;
        if *__b < *__a { __b } else { __a }
    });
    let mut r5: i32 = {
        let mut __tmp_0: i32 = 30;
        let mut __tmp_1: i32 = 40;
        (*{
            let __a: *const _ = &mut __tmp_0;
            let __b: *const _ = &mut __tmp_1;
            if *__a < *__b { __b } else { __a }
        })
    };
    assert!(((((((r1) + (r2)) + (r3)) + (r4)) + (r5)) == (56)));
    let mut values: [i32; 4] = [1, 7, 7, 3];
    let mut max: *mut i32 = {
        let mut __tmp_2 = { values.as_mut_ptr() };
        let mut __tmp_3 = { values.as_mut_ptr().offset((4) as isize) };
        let mut __best = __tmp_2.clone();
        if WeaklyEqualityComparableWithUnsafe::not_equal(&__tmp_2, &__tmp_3) {
            let mut __it = __tmp_2;
            __it.iter_inc();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_3) {
                if *__best.iter_deref() < *__it.iter_deref() {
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
            if *__a < *__b { __b } else { __a }
        }) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (2))
    );
    assert!(
        ((*{
            let __a: *const _ = (unsafe { pick_3(1) });
            let __b: *const _ = (unsafe { pick_3(0) });
            if *__b < *__a { __b } else { __a }
        }) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (4))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) = 0;
    assert!(
        ({
            let mut __tmp_5: Bag = <Bag>::zero_init();
            let mut __tmp_7: Bag = <Bag>::zero_init();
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
                    if *__a < *__b { __b } else { __a }
                }
            })
            .n) == (2))
        }) && ({
            let mut __tmp_9: Bag = <Bag>::zero_init();
            let mut __tmp_11: Bag = <Bag>::zero_init();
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
                    if *__b < *__a { __b } else { __a }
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
                            if *__a < *__b { __b } else { __a }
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
