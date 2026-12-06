extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn sum(this: *const Self) -> i32 {
        return (((*this).x) + ((*this).y));
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Holder {
    pub values: Vec<i32>,
    pub points: Vec<Point>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        unsafe {
            Holder {
                values: Vec::new(),
                points: Vec::new(),
            }
        }
    }
}
pub unsafe fn push_and_index_0(v: *mut Vec<i32>) -> i32 {
    {
        let mut __tmp_0: i32 = 42;
        (*v).push_moved(&mut __tmp_0)
    };
    return ((((*v).len()) as i32) - (1));
}
pub unsafe fn sum_ref_1(v: *const Vec<i32>) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*v).len())) {
            'for_body: {
                s += (&(*v))[(i)];
            }
            i.prefix_inc();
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
    let mut v: Vec<i32> = Vec::from([1, 2, 3]);
    v[(0_usize)] = 10;
    assert!(((v[(0_usize)]) == (10)));
    v[(1_usize)] += 5;
    v[(2_usize)].postfix_inc();
    assert!(((v[(1_usize)]) == (7)) && ((v[(2_usize)]) == (4)));
    v[(0_usize)] = v[(1_usize)];
    assert!(((v[(0_usize)]) == (7)));
    v[(1_usize)] = 0;
    assert!(
        ((*{
            let __idx = (v[(1_usize)] as usize);
            &mut v[__idx]
        }) == (7))
    );
    let mut i: i32 = 0;
    v[(i.postfix_inc() as usize)] = 3;
    assert!(((i) == (1)) && ((v[(0_usize)]) == (3)));
    assert!(
        ((*{
            let __idx = ((unsafe { push_and_index_0(&mut v) }) as usize);
            &mut v[__idx]
        }) == (42))
    );
    (*{
        let __idx = ((unsafe { push_and_index_0(&mut v) }) as usize);
        &mut v[__idx]
    }) = 5;
    assert!(((v.len()) == (5_usize)) && ((v[(4_usize)]) == (5)));
    let mut p: *mut i32 = (&mut v[(2_usize)] as *mut i32);
    (*p) = 9;
    assert!(((v[(2_usize)]) == (9)));
    assert!(((unsafe { sum_ref_1(&v,) }) == (((((3) + (0)) + (9)) + (42)) + (5))));
    let mut h: Holder = <Holder>::default();
    h.values.resize_with(2_usize, || 0_i32);
    h.values[(1_usize)] = 6;
    {
        let mut __tmp_1: Point = Point { x: 1, y: 2 };
        h.points.push_moved((&mut __tmp_1))
    };
    h.points[(0_usize)].y = 5;
    assert!(((h.values[(1_usize)]) == (6)));
    assert!(((unsafe { Point::sum(&raw const h.points[(0_usize)],) }) == (6)));
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    (&mut (*hp)).values[(0_usize)] = (((&mut (*hp)).values[(1_usize)]) + (1));
    (&mut (*hp)).points[(0_usize)].x = (&mut (*hp)).values[(0_usize)];
    assert!(((h.values[(0_usize)]) == (7)) && ((h.points[(0_usize)].x) == (7)));
    let mut q: Point = h.points[(0_usize)];
    q.x = 0;
    assert!(((h.points[(0_usize)].x) == (7)));
    let mut grid: Vec<Vec<i32>> = Vec::new();
    match ((&mut Vec::from_fn(3_usize, |_| copy_constructed_unsafe(&mut 0)) as *mut Vec<i32>),) {
        (__tmp_2,) => grid.push_moved(__tmp_2),
    };
    match ((&mut Vec::from_fn(3_usize, |_| copy_constructed_unsafe(&mut 0)) as *mut Vec<i32>),) {
        (__tmp_3,) => grid.push_moved(__tmp_3),
    };
    grid[(1_usize)][(2_usize)] = 8;
    assert!(((grid[(1_usize)][(2_usize)]) == (8)) && ((grid[(0_usize)][(2_usize)]) == (0)));
    grid[(0_usize)][(1_usize)] = grid[(1_usize)][(2_usize)];
    grid[(1_usize)][(0_usize)] += grid[(0_usize)][(1_usize)];
    assert!(((grid[(0_usize)][(1_usize)]) == (8)) && ((grid[(1_usize)][(0_usize)]) == (8)));
    let mut a: [i32; 3] = [4, 5, 6];
    a[(1_usize)] = ((a[(0_usize)]) + (a[(2_usize)]));
    assert!(((a[(1_usize)]) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
