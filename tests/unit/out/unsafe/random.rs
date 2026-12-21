#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub x: i32,
    pub y: i32,
    pub a: [i32; 5],
    pub r: *mut i32,
    pub p: *mut i32,
    pub pair: *mut Pair,
    pub ap: [*mut i32; 2],
}
impl Pair {
    pub unsafe fn method(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Pair);
        (*this).x.postfix_inc();
        (*this).y.prefix_inc();
        (*this).a[(4) as usize] = 1;
        (*(*this).r) = 1;
        (*this).p = std::ptr::null_mut();
        (*this).pair = std::ptr::null_mut();
        (*this).ap[(0) as usize] = std::ptr::null_mut();
    }
    pub unsafe fn as_val(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut Pair);
        return (*this).x;
    }
    pub unsafe fn as_ref(self: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (self.as_ptr() as *mut Pair);
        return LvalueRef::bind(&mut (*this).x);
    }
    pub unsafe fn as_ptr_(self: LvalueRef<Self>) -> *mut i32 {
        let this = (self.as_ptr() as *mut Pair);
        return (&mut (*this).x as *mut i32);
    }
}
pub unsafe fn zero_0() -> i32 {
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X1 {}
pub unsafe fn foo_1(
    mut x1: i32,
    x2: LvalueRef<i32>,
    mut x3: *mut i32,
    p2: LvalueRef<Pair>,
    mut p3: *mut Pair,
) {
    let x2 = (x2.as_ptr() as *mut i32);
    let p2 = (p2.as_ptr() as *mut Pair);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 1;
    let mut c1: i32 = x1;
    let rx1: *mut i32 = &mut x1;
    let mut px1: *mut i32 = (&mut x1 as *mut i32);
    let mut x2: i32 = (*rx1);
    let rx2: *mut i32 = rx1;
    let mut px2: *mut i32 = (rx1);
    let mut x3: i32 = (*px1);
    let rx3: *mut i32 = &mut (*px1);
    let mut px3: *mut i32 = px1;
    let mut res: i32 = ((x1) + (x2));
    res = ((x1) + (x2));
    let mut y1: Pair = Pair {
        x: 1,
        y: 2,
        a: [1, 2, 3, 4, 5],
        r: &mut x1,
        p: std::ptr::null_mut(),
        pair: std::ptr::null_mut(),
        ap: [std::ptr::null_mut(), std::ptr::null_mut()],
    };
    let mut y4: Pair = Pair {
        x: y1.x,
        y: y1.y,
        a: [
            y1.a[(0) as usize],
            y1.a[(1) as usize],
            y1.a[(2) as usize],
            y1.a[(3) as usize],
            y1.a[(4) as usize],
        ],
        r: y1.r,
        p: y1.p,
        pair: y1.pair,
        ap: [y1.ap[(0) as usize], y1.ap[(1) as usize]],
    };
    let ry1: *mut Pair = &mut y1;
    let mut py1: *mut Pair = (&mut y1 as *mut Pair);
    let mut y2: Pair = Pair {
        x: (*ry1).x,
        y: (*ry1).y,
        a: [
            (*ry1).a[(0) as usize],
            (*ry1).a[(1) as usize],
            (*ry1).a[(2) as usize],
            (*ry1).a[(3) as usize],
            (*ry1).a[(4) as usize],
        ],
        r: (*ry1).r,
        p: (*ry1).p,
        pair: (*ry1).pair,
        ap: [(*ry1).ap[(0) as usize], (*ry1).ap[(1) as usize]],
    };
    let ry2: *mut Pair = ry1;
    let mut py2: *mut Pair = (ry1);
    let mut y3: Pair = Pair {
        x: (*py1).x,
        y: (*py1).y,
        a: [
            (*py1).a[(0) as usize],
            (*py1).a[(1) as usize],
            (*py1).a[(2) as usize],
            (*py1).a[(3) as usize],
            (*py1).a[(4) as usize],
        ],
        r: (*py1).r,
        p: (*py1).p,
        pair: (*py1).pair,
        ap: [(*py1).ap[(0) as usize], (*py1).ap[(1) as usize]],
    };
    let ry3: *mut Pair = &mut (*py1);
    let mut py3: *mut Pair = py1;
    py3 = std::ptr::null_mut();
    let mut ptr2pair: *mut Pair = py3;
    ({
        let _x1: i32 = x1;
        let _x2: *mut i32 = &mut x1;
        let _x3: *mut i32 = (&mut x1 as *mut i32);
        let _p2: *mut Pair = &mut y1;
        let _p3: *mut Pair = (&mut y1 as *mut Pair);
        foo_1(_x1, LvalueRef::bind(_x2), _x3, LvalueRef::bind(_p2), _p3)
    });
    ({
        let _x1: i32 = (*rx1);
        let _x2: *mut i32 = rx1;
        let _x3: *mut i32 = (rx1);
        let _p2: *mut Pair = ry1;
        let _p3: *mut Pair = (ry1);
        foo_1(_x1, LvalueRef::bind(_x2), _x3, LvalueRef::bind(_p2), _p3)
    });
    ({
        let _x1: i32 = (*px1);
        let _x2: *mut i32 = &mut (*px1);
        let _x3: *mut i32 = px1;
        let _p2: *mut Pair = &mut (*py1);
        let _p3: *mut Pair = py1;
        foo_1(_x1, LvalueRef::bind(_x2), _x3, LvalueRef::bind(_p2), _p3)
    });
    let cr1: *mut i32 = &mut c1;
    let mut cp1: *mut i32 = (&mut c1 as *mut i32);
    x1 = c1;
    x1 = 1;
    x1 = (*cr1);
    x1 = (*cp1);
    (*rx1) = c1;
    (*rx2) = (*cr1);
    (*rx3) = (*cp1);
    (*px1) = c1;
    (*px2) = (*cr1);
    (*px3) = (*cp1);
    px1 = (&mut c1 as *mut i32);
    px2 = (cr1);
    px3 = cp1;
    y1.x = 2;
    y1.y = 3;
    y1.a[(0) as usize] = 100;
    (*y1.r) = 10;
    y1.p = px3;
    px3 = px2;
    y1.pair = (&mut y3 as *mut Pair);
    (*y1.pair).x = 100;
    (*y1.pair).pair = (&mut y2 as *mut Pair);
    (*(*y1.pair).pair).x = 100;
    y1.ap[(0) as usize] = (&mut x1 as *mut i32);
    y1.ap[(1) as usize] = (&mut x2 as *mut i32);
    (*y1.ap[(0) as usize]) = 0;
    c1 = ((x1) + (1));
    let mut j: i32 = 0;
    let mut new_y: Pair = Pair {
        x: 1,
        y: 2,
        a: [1, 2, 3, 4, 5],
        r: &mut j,
        p: std::ptr::null_mut(),
        pair: std::ptr::null_mut(),
        ap: [std::ptr::null_mut(), std::ptr::null_mut()],
    };
    y1.x = new_y.x;
    let mut i: u32 = 1_u32;
    y1.a[(i) as usize] = -1_i32;
    x1.postfix_inc();
    x1.prefix_inc();
    y1.x.postfix_inc();
    (*y1.pair).pair = (&mut y2 as *mut Pair);
    (*(*y1.pair).pair).x = 10;
    (&raw mut y1).bind_lvalue().method();
    y1.pair = (&mut y2 as *mut Pair);
    y2.pair = (&mut y3 as *mut Pair);
    (&raw mut (*(*y1.pair).pair)).bind_lvalue().method();
    let mut x: X1 = <X1>::default();
    let mut y: X1 = <X1>::default();
    x1 = ((zero_0()) + (y1.x));
    y1.x = ((zero_0()) + (5));
    let mut ptr2ptr_1: *mut *mut i32 = (&mut px1 as *mut *mut i32);
    let mut ptr2ptr_2: *mut *mut Pair = (&mut py1 as *mut *mut Pair);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
