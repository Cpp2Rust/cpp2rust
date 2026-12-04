extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 10;
    let mut b: i32 = 20;
    let mut pa: *mut i32 = (&mut a as *mut i32);
    let mut pb: *mut i32 = (&mut b as *mut i32);
    let mut ppa: *mut *mut i32 = (&mut pa as *mut *mut i32);
    let mut ppb: *mut *mut i32 = (&mut pb as *mut *mut i32);
    let mut r1: i32 = (*{
        let __a: *const _ = (*ppa);
        let __b: *const _ = (*ppb);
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
        let __a: *const _ = (*ppa);
        let __b: *const _ = (*ppb);
        if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<i32>>::bind(__b),
            LvalueRefUnsafe::<Const<i32>>::bind(__a),
        )) {
            __b
        } else {
            __a
        }
    });
    assert!((((r1) + (r2)) == (30)));
    let mut values: [i32; 2] = [2, 1];
    let mut low: *mut i32 = (&mut values[(0) as usize] as *mut i32);
    let mut high: *mut i32 = (&mut values[(1) as usize] as *mut i32);
    assert!(
        ((*{
            let __a: *const _ = &mut low;
            let __b: *const _ = &mut high;
            if ConvertibleToUnsafe::<bool>::convert_value(
                <*mut i32 as LessThanComparableUnsafe>::less(
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__b),
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__a),
                ),
            ) {
                __b
            } else {
                __a
            }
        }) == (low))
    );
    assert!(
        ((*{
            let __a: *const _ = &mut high;
            let __b: *const _ = &mut low;
            if ConvertibleToUnsafe::<bool>::convert_value(
                <*mut i32 as LessThanComparableUnsafe>::less(
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__b),
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__a),
                ),
            ) {
                __b
            } else {
                __a
            }
        }) == (low))
    );
    assert!(
        ((*{
            let __a: *const _ = &mut low;
            let __b: *const _ = &mut high;
            if ConvertibleToUnsafe::<bool>::convert_value(
                <*mut i32 as LessThanComparableUnsafe>::less(
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__a),
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__b),
                ),
            ) {
                __b
            } else {
                __a
            }
        }) == (high))
    );
    assert!(
        ((*{
            let __a: *const _ = &mut high;
            let __b: *const _ = &mut low;
            if ConvertibleToUnsafe::<bool>::convert_value(
                <*mut i32 as LessThanComparableUnsafe>::less(
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__a),
                    LvalueRefUnsafe::<Const<*mut i32>>::bind(__b),
                ),
            ) {
                __b
            } else {
                __a
            }
        }) == (high))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
