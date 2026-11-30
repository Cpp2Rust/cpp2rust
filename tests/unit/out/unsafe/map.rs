extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub unsafe fn bar_1(x: *mut u32) {
    (*x) = (*x).wrapping_add(1_u32);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.x).write(0);
        (&raw mut self.y).write(0);
    }
    pub unsafe fn construct_2(&mut self, mut x: i32, mut y: i32) {
        (&raw mut self.x).write(x);
        (&raw mut self.y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Point = <Point>::zero_init();
                Point::construct_1(&mut __v);
                __v
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: UnsafeMap<i16, (i16, u32)> = UnsafeMap::new();
    (*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = 1_u32;
    (*m.subscript_move(&mut 1_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = 2_u32;
    (*m.subscript_move(&mut 2_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = 3_u32;
    assert!(((m.len()) == (3_usize)));
    assert!(((*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (1_u32)));
    assert!(((*m.subscript_move(&mut 1_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (2_u32)));
    assert!(((*m.subscript_move(&mut 2_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (3_u32)));
    let mut x: i32 = 4;
    (*m.subscript_move(&mut 1_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = (x as u32);
    assert!(((m.len()) == (3_usize)));
    assert!(((*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (1_u32)));
    assert!(((*m.subscript_move(&mut 1_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (4_u32)));
    assert!(((*m.subscript_move(&mut 2_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (3_u32)));
    (unsafe { foo_0((*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32))) });
    assert!(((*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (1_u32)));
    (unsafe { bar_1(&mut (*m.subscript_move(&mut 2_i16, |__k| cpp_move_unsafe!(__k), || 0_u32))) });
    assert!(((*m.subscript_move(&mut 2_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (4_u32)));
    (*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) =
        (*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32))
            .wrapping_add((*m.subscript_move(&mut 2_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)));
    assert!(((*m.subscript_move(&mut 0_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (5_u32)));
    let mut end: UnsafeBidirectionalIterator<(i16, u32)> = m.end();
    let mut it: UnsafeBidirectionalIterator<(i16, u32)> = m.find(&1_i16);
    let mut const_it: UnsafeBidirectionalIterator<(i16, u32)> =
        <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.find(&10_i16));
    let mut x1: u32 = if it == end {
        0_u32
    } else {
        (*it.iter_deref()).1
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = if const_it == <UnsafeBidirectionalIterator<(i16, u32)>>::from((end).clone())
    {
        0_u32
    } else {
        (*const_it.iter_deref()).1
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = if it == m.end() {
        0_u32
    } else {
        (*it.iter_deref()).1
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = if const_it == <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.end()) {
        0_u32
    } else {
        (*const_it.iter_deref()).1
    };
    assert!(((x4) == (0_u32)));
    (*m.subscript_move(&mut 4_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = 5_u32;
    let mut it4: UnsafeBidirectionalIterator<(i16, u32)> = m.find(&4_i16);
    let mut p: *mut u32 = (&mut (*it4.iter_deref()).1 as *mut u32);
    let mut x5: u32 = (*p);
    assert!(((*m.subscript_move(&mut 4_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (5_u32)));
    assert!((((*it4.iter_deref()).1) == (5_u32)));
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    assert!(((*m.subscript_move(&mut 4_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) == (6_u32)));
    assert!((((*it4.iter_deref()).1) == (6_u32)));
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    let mut const_it4: UnsafeBidirectionalIterator<(i16, u32)> =
        <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.find(&4_i16));
    assert!((((*const_it4.iter_deref()).1) == (6_u32)));
    let r: *mut UnsafeMap<i16, (i16, u32)> = &mut m;
    assert!((((*r).len()) == (4_usize)));
    assert!(m.find(&4_i16) != m.end());
    (*r).erase(&(it4).clone());
    assert!((((*r).len()) == (3_usize)));
    assert!(m.find(&4_i16) == m.end());
    (*m.subscript_move(&mut 7_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = 7_u32;
    (*m.subscript_move(&mut 8_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = 8_u32;
    (*m.subscript_move(&mut 9_i16, |__k| cpp_move_unsafe!(__k), || 0_u32)) = 9_u32;
    assert!((((*r).len()) == (6_usize)));
    assert!(((m.erase_key(&10_i16)) == (0_usize)));
    let mut key9: i32 = 9;
    assert!(((m.erase_key(&(key9 as i16))) == (1_usize)));
    assert!((((*r).len()) == (5_usize)));
    let mut cit: UnsafeBidirectionalIterator<(i16, u32)> =
        <UnsafeBidirectionalIterator<(i16, u32)>>::from(m.find(&7_i16));
    let mut next: UnsafeBidirectionalIterator<(i16, u32)> = m.erase(&(cit).clone());
    assert!(next == m.find(&8_i16));
    {
        next = m.erase(&(next).clone());
    };
    assert!(next == m.end());
    assert!((((*r).len()) == (3_usize)));
    assert!(m.find(&8_i16) == m.end());
    let mut other_map: UnsafeMap<(i32, i64), ((i32, i64), f64)> = UnsafeMap::new();
    assert!(((other_map.len()) == (0_usize)));
    let mut key0: (i32, i64) = (1, (1 as i64));
    let mut value: f64 = 2_f64;
    (*other_map.subscript(&key0, || 0_f64)) = value;
    value = (*other_map.subscript(&key0, || 0_f64));
    assert!(((other_map.len()) == (1_usize)));
    assert!(((*other_map.subscript(&key0, || 0_f64)) == (value)));
    assert!(((m.len()) == (3_usize)));
    let mut k: i32 = 0;
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (5_u32)));
    k.prefix_inc();
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    k.prefix_inc();
    assert!((((*m.get(&(k as i16)).expect("out of range!")).1) == (4_u32)));
    let mut m2: UnsafeMap<i32, (i32, bool)> = UnsafeMap::new();
    assert!(((m2.len()) == (0_usize)));
    let mut indexes: Vec<i32> = Vec::new();
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                {
                    let __a1 = (i as i32);
                    indexes.push(__a1)
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                {
                    let __a1 = (i as i32);
                    indexes.push(__a1)
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                {
                    let __a1 = (i as i32);
                    indexes.push(__a1)
                };
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (indexes.len())) {
            'for_body: {
                (*m2.subscript(&indexes[(i as usize)], || false)) = ((i).wrapping_rem(2_u32) != 0);
            }
            i.prefix_inc();
        }
    }
    assert!(((m2.len()) == (indexes.len())));
    let mut last: i32 = -1_i32;
    'loop_: for pair in IterRange::new(m2.begin(), m2.end()) {
        let pair: *mut (i32, bool) = &mut (*pair.iter_deref());
        assert!((((*pair).0) > (last)));
        assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
        last = (*pair).0;
    }
    let mut m3: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    let mut inserted: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.emplace((1, 2));
    assert!(((inserted.1) as bool));
    assert!((((*inserted.0.iter_deref()).1) == (2)));
    let mut not_inserted: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.emplace((1, 3));
    assert!(!(not_inserted.1));
    assert!((((*not_inserted.0.iter_deref()).1) == (2)));
    m3.emplace(match ((&mut (4, 5) as *mut (i32, i32)),) {
        (__tmp_0,) => ((*&mut (*__tmp_0).0), (*&mut (*__tmp_0).1)),
    });
    assert!(((m3.len()) == (2_usize)));
    assert!(((*m3.subscript_move(&mut 1, |__k| cpp_move_unsafe!(__k), || 0_i32)) == (2)));
    assert!(((*m3.subscript_move(&mut 4, |__k| cpp_move_unsafe!(__k), || 0_i32)) == (5)));
    let mut hinted: UnsafeBidirectionalIterator<(i32, i32)> = {
        let _ = <UnsafeBidirectionalIterator<(i32, i32)>>::from(m3.end());
        m3.emplace((6, 7)).0
    };
    assert!((((*hinted.iter_deref()).1) == (7)));
    let mut key1: i32 = 1;
    let mut tried: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.try_emplace(key1, || 9);
    assert!(!(tried.1));
    assert!((((*tried.0.iter_deref()).1) == (2)));
    let mut key8: i32 = 8;
    let mut tried_new: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = m3.try_emplace(key8, || 9);
    assert!(((tried_new.1) as bool));
    assert!(((*m3.subscript_move(&mut 8, |__k| cpp_move_unsafe!(__k), || 0_i32)) == (9)));
    assert!(((m3.len()) == (4_usize)));
    let mut points: UnsafeMap<i32, (i32, Point)> = UnsafeMap::new();
    let mut point_new: (UnsafeBidirectionalIterator<(i32, Point)>, bool) =
        points.try_emplace(key1, || {
            let mut __v: Point = <Point>::zero_init();
            Point::construct_2(&mut __v, { 3 }, { 4 });
            __v
        });
    assert!(((point_new.1) as bool));
    assert!(
        (((*points.subscript_move(&mut 1, |__k| cpp_move_unsafe!(__k), || <Point>::default())).x)
            == (3))
    );
    assert!(
        (((*points.subscript_move(&mut 1, |__k| cpp_move_unsafe!(__k), || <Point>::default())).y)
            == (4))
    );
    points.emplace((key8, {
        let mut __v: Point = <Point>::zero_init();
        Point::construct_2(&mut __v, { 5 }, { 6 });
        __v
    }));
    assert!(
        (((*points.subscript_move(&mut 8, |__k| cpp_move_unsafe!(__k), || <Point>::default())).x)
            == (5))
    );
    assert!(
        (((*points.subscript_move(&mut 8, |__k| cpp_move_unsafe!(__k), || <Point>::default())).y)
            == (6))
    );
    assert!(((points.len()) == (2_usize)));
    let mut mi: UnsafeBidirectionalIterator<(i32, i32)> = m3.begin();
    let mr: *mut UnsafeBidirectionalIterator<(i32, i32)> = &mut (*{
        mi.iter_inc();
        &mut mi
    });
    assert!(
        ((mr) == (&mut mi as *mut UnsafeBidirectionalIterator<(i32, i32)>))
            && (((*mi.iter_deref()).0) == (4))
    );
    let md: *mut UnsafeBidirectionalIterator<(i32, i32)> = &mut (*{
        mi.iter_dec();
        &mut mi
    });
    assert!(
        ((md) == (&mut mi as *mut UnsafeBidirectionalIterator<(i32, i32)>))
            && (((*mi.iter_deref()).0) == (1))
    );
    k = 0;
    let value_0: *const u32 = &raw const (*m.get(&(k as i16)).expect("out of range!")).1;
    assert!(
        ((((((((m.len()).wrapping_add((x1 as usize))).wrapping_add((x2 as usize)))
            .wrapping_add((x3 as usize)))
        .wrapping_add((x4 as usize)))
        .wrapping_add((x5 as usize)))
        .wrapping_add(((*value_0) as usize)))
            == (21_usize))
    );
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    let mut ptr_counts: UnsafeMap<*mut i32, (*mut i32, i32)> = UnsafeMap::new();
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) = 1;
    ptr_key = (&mut pk2 as *mut i32);
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) = 2;
    (*ptr_counts.subscript(&ptr_key, || 0_i32)) += 3;
    assert!(((ptr_counts.len()) == (2_usize)));
    assert!(((*ptr_counts.subscript(&ptr_key, || 0_i32)) == (5)));
    ptr_key = (&mut pk1 as *mut i32);
    assert!(((*ptr_counts.subscript(&ptr_key, || 0_i32)) == (1)));
    (*ptr_counts.subscript_move(
        &mut (&mut pk2 as *mut i32),
        |__k| cpp_move_unsafe!(__k),
        || 0_i32,
    )) += 1;
    assert!(
        ((*ptr_counts.subscript_move(
            &mut (&mut pk2 as *mut i32),
            |__k| cpp_move_unsafe!(__k),
            || 0_i32
        )) == (6))
    );
    assert!(((pk1) == (0)) && ((pk2) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
