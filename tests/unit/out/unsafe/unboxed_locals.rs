#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn set_0(mut p: *mut i32, mut v: i32) {
    (*p) = v;
}
pub unsafe fn inc_1(r: *mut i32) {
    (*r).prefix_inc();
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn total_2(v: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>) -> i32 {
    let mut s: i32 = 0;
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin_const(
            (v).bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>(),
        ),
        UnsafeCxxVector::end_const(
            (v).bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>(),
        ),
    ) {
        let mut x: i32 = (*x.iter_deref());
        s += x;
    }
    return s;
}
pub unsafe fn sum_3(mut arr: *const i32, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                s += (*arr.offset((i) as isize));
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub unsafe fn countdown_4(mut n: i32, mut step: i32) -> i32 {
    let mut steps: i32 = 0;
    'loop_: while ((n) > (0)) {
        n -= step;
        steps.postfix_inc();
    }
    return steps;
}
pub unsafe trait Shape {
    unsafe fn scale(&mut self, factor: i32) -> i32;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, Copyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Square {
    pub side: i32,
}
impl Square {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).side).write(2);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut plain: i32 = 1;
    plain += 2;
    plain.postfix_inc();
    assert!(((plain) == (4)));
    let mut typed: i32 = ((plain) + (1));
    assert!(((typed) == (5)));
    let mut addr: i32 = 0;
    set_0((&mut addr as *mut i32), 5);
    assert!(((addr) == (5)));
    let mut ref_: i32 = 1;
    inc_1(&mut ref_);
    let alias: *mut i32 = &mut ref_;
    (*alias).postfix_inc();
    assert!(((ref_) == (3)));
    let mut captured: i32 = 7;
    let mut get: FnPtr<fn() -> i32> = lambda!(
        {
            let captured: *mut i32 = &mut captured;
        },
        || -> i32 {
            return (*captured);
        }
    );
    captured = 8;
    assert!(((get.call()) == (8)));
    let mut arr: [i32; 4] = [1, 2, 3, 4];
    arr[(0) as usize] = ((arr[(3) as usize]) * (2));
    arr[(1) as usize].postfix_inc();
    assert!((((arr[(0) as usize]) + (arr[(1) as usize])) == (11)));
    let mut elem: [i32; 2] = [0, 0];
    set_0((&mut elem[(1) as usize] as *mut i32), 6);
    assert!(((elem[(1) as usize]) == (6)));
    let mut decayed: [i32; 3] = [1, 2, 3];
    assert!(((sum_3((decayed.as_mut_ptr()).cast_const(), 3,)) == (6)));
    let mut elem_ref: [i32; 2] = [1, 1];
    inc_1(&mut elem_ref[(0) as usize]);
    assert!(((elem_ref[(0) as usize]) == (2)));
    let mut p: *mut i32 = (&mut addr as *mut i32);
    p = (&mut elem[(0) as usize] as *mut i32);
    (*p) = 9;
    assert!(((elem[(0) as usize]) == (9)));
    let mut str: [libc::c_char; 8] = std::mem::transmute(*b"abc\0\0\0\0\0");
    str[(0) as usize] = ('x' as libc::c_char);
    assert!(
        ((str[(0) as usize] as i32) == (('x' as libc::c_char) as i32))
            && ((str[(3) as usize] as i32) == (('\0' as libc::c_char) as i32))
    );
    let mut zeros: [f64; 16] = [0_f64; 16];
    zeros[(15) as usize] = 1.5_f64;
    assert!(((zeros[(0) as usize]) == (0_f64)) && ((zeros[(15) as usize]) == (1.5_f64)));
    assert!(((countdown_4(10, 1,)) == (10)));
    assert!(((countdown_4(10, 3,)) == (4)));
    let mut init: i32 = 3;
    let mut pair: Pair = Pair {
        first: init,
        second: ((init) + (1)),
    };
    let mut heap: *mut Pair = (Box::leak(Box::new(Pair {
        first: init,
        second: init,
    })) as *mut Pair);
    assert!(((pair.second) == (4)) && (((*heap).first) == (3)));
    {
        let __p = heap;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut vec_: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (3_usize, (&mut 1).bind::<LvalueRef<Const<i32>>>()),
        );
        __v
    };
    let mut four: i32 = 4;
    UnsafeCxxVector::push_back(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut four).bind::<LvalueRef<Const<i32>>>(),
    );
    (*UnsafeCxxVector::element(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        0_usize,
    )) = ((*UnsafeCxxVector::element(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        3_usize,
    )) + (1));
    (*UnsafeCxxVector::element(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        1_usize,
    ))
    .postfix_inc();
    assert!(
        (((UnsafeCxxVector::size(
            (&mut vec_)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (4_usize))
            && ((*UnsafeCxxVector::element(
                (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                0_usize
            )) == (5)))
            && ((*UnsafeCxxVector::element(
                (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                1_usize
            )) == (2))
    );
    let mut high: i32 = 3;
    let mut low: i32 = {
        let mut __tmp_0: i32 = 2;
        (*{
            let __a: *const _ = &mut high;
            let __b: *const _ = &mut __tmp_0;
            if <i32 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
                __b
            } else {
                __a
            }
        })
    };
    assert!(((low) == (2)));
    let mut by_ref: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (2_usize, (&mut 3).bind::<LvalueRef<Const<i32>>>()),
        );
        __v
    };
    assert!(((total_2(&by_ref,)) == (6)));
    let mut elem_ptr: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (2_usize, (&mut 0).bind::<LvalueRef<Const<i32>>>()),
        );
        __v
    };
    set_0(
        (&mut (*UnsafeCxxVector::element(
            (&mut elem_ptr).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            1_usize,
        )) as *mut i32),
        7,
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut elem_ptr).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            1_usize
        )) == (7))
    );
    let mut data: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (2_usize, (&mut 0).bind::<LvalueRef<Const<i32>>>()),
        );
        __v
    };
    set_0(
        UnsafeCxxVector::data(
            (&mut data).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
        8,
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut data).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize
        )) == (8))
    );
    object!(square, Square::constructor_1());
    let mut shape: *mut dyn Shape = (&mut square as *mut Square);
    assert!((((*shape).scale(3,)) == (6)));
    return 0;
}
unsafe impl Shape for Square {
    unsafe fn scale(&mut self, factor: i32) -> i32 {
        return ((factor) * (self.side));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
