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
    let mut v: Vec<i32> = Vec::new();
    {
        let mut __tmp_0: i32 = 10;
        v.push_moved(&mut __tmp_0)
    };
    {
        let mut __tmp_1: i32 = 1;
        v.push_moved(&mut __tmp_1)
    };
    {
        let mut __tmp_2: i32 = 9;
        v.push_moved(&mut __tmp_2)
    };
    {
        let mut __tmp_3: i32 = 2;
        v.push_moved(&mut __tmp_3)
    };
    {
        let mut __tmp_4: i32 = 8;
        v.push_moved(&mut __tmp_4)
    };
    {
        let mut __tmp_5: i32 = 3;
        v.push_moved(&mut __tmp_5)
    };
    {
        let mut __tmp_6: i32 = 7;
        v.push_moved(&mut __tmp_6)
    };
    {
        let mut __tmp_7: i32 = 4;
        v.push_moved(&mut __tmp_7)
    };
    {
        let mut __tmp_8: i32 = 5;
        v.push_moved(&mut __tmp_8)
    };
    {
        let mut __tmp_9: i32 = 6;
        v.push_moved(&mut __tmp_9)
    };
    {
        let mut __tmp_10 = { v.begin() };
        let __n = v.end().iter_distance(&__tmp_10);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_10.iter_at(__x) as *const i32;
            let __b = __tmp_10.iter_at(__y) as *const i32;
            if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i32>>::bind(__a),
                LvalueRefUnsafe::<Const<i32>>::bind(__b),
            )) {
                std::cmp::Ordering::Less
            } else if ConvertibleToUnsafe::<bool>::convert_value(
                <i32 as LessThanComparableUnsafe>::less(
                    LvalueRefUnsafe::<Const<i32>>::bind(__b),
                    LvalueRefUnsafe::<Const<i32>>::bind(__a),
                ),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_10.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_10.iter_at(__i), __v);
        }
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((v.len()).wrapping_sub(1_usize))) {
            'for_body: {
                assert!(((v[(i as usize)]) < (v[(((i).wrapping_add(1_u32)) as usize)])));
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
