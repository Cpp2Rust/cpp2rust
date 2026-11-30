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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct Elem {
    pub id: i32,
    pub hist: [i32; 4],
    pub coeffs: Vec<i16>,
}
impl MoveConstructibleUnsafe for Elem {
    unsafe fn move_constructor(&mut self, _a0: *mut Elem) {
        (&raw mut self.id).write((*_a0).id);
        (&raw mut self.hist).write(std::array::from_fn::<_, 4, _>(|__i: usize| {
            (*_a0).hist[(__i)]
        }));
        (&raw mut self.coeffs).write(std::mem::take(&mut (*_a0).coeffs));
    }
}
impl MoveAssignableUnsafe for Elem {
    unsafe fn move_assign(&mut self, _a0: *mut Elem) -> *mut Elem {
        self.id = (*_a0).id;
        {
            let mut __tmp_0 = { ((&mut self.hist as *mut [i32; 4]) as *mut ::libc::c_void) };
            let mut __tmp_1 = { ((&mut (*_a0).hist as *mut [i32; 4]) as *const ::libc::c_void) };
            if 16_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 16_usize)
            }
            __tmp_0
        };
        {
            self.coeffs = std::mem::take(&mut (*_a0).coeffs);
        };
        return &mut (*(self as *mut Elem));
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct State {
    pub count: i32,
    pub grid: [[i32; 3]; 2],
    pub arr: [i32; 3],
    pub elems: Vec<Elem>,
    pub rows: Vec<Vec<i32>>,
}
impl MoveConstructibleUnsafe for State {
    unsafe fn move_constructor(&mut self, _a0: *mut State) {
        (&raw mut self.count).write((*_a0).count);
        (&raw mut self.grid).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::array::from_fn::<_, 3, _>(|__i2: usize| (*_a0).grid[(__i)][(__i2)])
        }));
        (&raw mut self.arr).write((*_a0).arr.clone());
        (&raw mut self.elems).write(std::mem::take(&mut (*_a0).elems));
        (&raw mut self.rows).write(std::mem::take(&mut (*_a0).rows));
    }
}
impl MoveAssignableUnsafe for State {
    unsafe fn move_assign(&mut self, _a0: *mut State) -> *mut State {
        self.count = (*_a0).count;
        {
            let mut __tmp_2 = { ((&mut self.grid as *mut [[i32; 3]; 2]) as *mut ::libc::c_void) };
            let mut __tmp_3 =
                { ((&mut (*_a0).grid as *mut [[i32; 3]; 2]) as *const ::libc::c_void) };
            if 24_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 24_usize)
            }
            __tmp_2
        };
        {
            for __i in 0..3 {
                self.arr[__i].move_assign(&mut (&mut (*_a0)).arr[__i]);
            }
        };
        {
            self.elems = std::mem::take(&mut (*_a0).elems);
        };
        {
            self.rows = std::mem::take(&mut (*_a0).rows);
        };
        return &mut (*(self as *mut State));
    }
}
impl Default for State {
    fn default() -> Self {
        unsafe {
            State {
                count: 0_i32,
                grid: [[0_i32; 3]; 2],
                arr: std::array::from_fn::<_, 3, _>(|_| 0_i32),
                elems: Default::default(),
                rows: Default::default(),
            }
        }
    }
}
pub unsafe fn sum_0(mut p: *const i32, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                s += (*p.offset((i) as isize));
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub unsafe fn fill_1(mut s: *mut State) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (3)) {
                        'for_body: {
                            (*s).grid[(i) as usize][(j) as usize] = (((i) * (3)) + (j));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    (&mut (*s)).arr[(1_usize)] = 7;
    (*s).elems.resize_with(3_usize, || <Elem>::default());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (&mut (*s)).elems[(i as usize)].id = i;
                (&mut (*s)).elems[(i as usize)].hist[(i) as usize] = ((10) * (i));
                (&mut (*s)).elems[(i as usize)]
                    .coeffs
                    .resize(4_usize, (i as i16));
            }
            i.prefix_inc();
        }
    }
    {
        let __a1 = Vec::from([1, 2, 3]);
        (*s).rows.push(__a1)
    };
}
pub static mut copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct Counted {
    pub v: i32,
}
impl CopyConstructibleUnsafe for Counted {
    unsafe fn copy_constructor(&mut self, o: *const Counted) {
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)).prefix_inc();
    }
}
impl MoveConstructibleUnsafe for Counted {
    unsafe fn move_constructor(&mut self, o: *mut Counted) {
        (&raw mut self.v).write((*o).v);
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Counted {
    unsafe fn copy_assign(&mut self, o: *const Counted) -> *mut Counted {
        self.v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)).prefix_inc();
        return &mut (*(self as *mut Counted));
    }
}
impl MoveAssignableUnsafe for Counted {
    unsafe fn move_assign(&mut self, o: *mut Counted) -> *mut Counted {
        self.v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)).prefix_inc();
        return &mut (*(self as *mut Counted));
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Counted = <Counted>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Counted);
            __v
        }
    }
}
impl Default for Counted {
    fn default() -> Self {
        unsafe { Counted { v: 0 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: State = <State>::default();
    (unsafe { fill_1((&mut s as *mut State)) });
    assert!(
        ((s.grid[(1) as usize][(2) as usize]) == (5))
            && ((unsafe { sum_0((s.grid[(1) as usize].as_mut_ptr()).cast_const(), 3,) }) == (12))
    );
    assert!(((s.arr[(1_usize)]) == (7)));
    let mut e: *mut Elem = (&mut s.elems[(2_usize)] as *mut Elem);
    let mut h: *mut i32 = (*e).hist.as_mut_ptr();
    let mut c: *mut i16 = (&mut (&mut (*e)).coeffs[(1_usize)] as *mut i16);
    let mut id: *mut i32 = (&mut s.elems[(1_usize)].id as *mut i32);
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < (4)) {
            'for_body: {
                (*h.offset((k) as isize)) += k;
            }
            k.prefix_inc();
        }
    }
    (*c) = (((*c) as i32) + 5) as i16;
    (*id) = 11;
    s.count = 3;
    assert!(
        ((unsafe { sum_0((s.elems[(2_usize)].hist.as_mut_ptr()).cast_const(), 4,) }) == (26))
            && ((s.elems[(2_usize)].coeffs[(1_usize)] as i32) == (7))
    );
    assert!(
        ((s.elems[(1_usize)].id) == (11))
            && ((h.offset((3) as isize))
                == (&mut s.elems[(2_usize)].hist[(3) as usize] as *mut i32))
    );
    let mut row: *mut i32 = (&mut s.rows[(0_usize)][(0_usize)] as *mut i32);
    (*row.offset((2) as isize)) = 9;
    assert!(((s.rows[(0_usize)][(2_usize)]) == (9)));
    let mut t: State = s.clone();
    t.elems[(2_usize)].hist[(0) as usize] = 100;
    t.grid[(0) as usize][(0) as usize] = 100;
    t.rows[(0_usize)][(0_usize)] = 100;
    assert!(
        (((s.elems[(2_usize)].hist[(0) as usize]) == (0))
            && ((s.grid[(0) as usize][(0) as usize]) == (0)))
            && ((s.rows[(0_usize)][(0_usize)]) == (1))
    );
    assert!(((t.elems[(2_usize)].coeffs[(1_usize)] as i32) == (7)));
    let mut p: *mut State = (&mut t as *mut State);
    (&mut (*p)).elems[(0_usize)].hist[(3) as usize] =
        (((*p).grid[(1) as usize][(1) as usize]) + ((&mut (*p)).arr[(1_usize)]));
    assert!(((t.elems[(0_usize)].hist[(3) as usize]) == (11)));
    {
        let a0_clone = (&mut (*p)).elems[(2_usize)].clone();
        (*p).elems.push(a0_clone)
    };
    assert!(
        (((*p).elems.len()) == (4_usize))
            && (((&mut (*p)).elems[(3_usize)].hist[(0) as usize]) == (100))
    );
    let mut elems: Vec<Elem> = Vec::from_fn(2_usize, |_| <Elem>::default());
    let mut first: *mut Elem = (&mut elems[(0_usize)] as *mut Elem);
    elems[(1_usize)].coeffs.resize_with(2_usize, || 0_i16);
    elems[(1_usize)].coeffs[(1_usize)] = 4_i16;
    elems[(1_usize)].hist[(2) as usize] = ((elems[(1_usize)].coeffs[(1_usize)] as i32) + (1));
    assert!(
        ((elems[(1_usize)].hist[(2) as usize]) == (5)) && (((*first).hist[(2) as usize]) == (0))
    );
    let mut moved: State = {
        let mut __v: State = <State>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut t });
        __v
    };
    assert!(
        ((moved.grid[(0) as usize][(0) as usize]) == (100))
            && ((moved.grid[(1) as usize][(2) as usize]) == (5))
    );
    assert!((((moved.elems.len()) == (4_usize)) && (t.elems.is_empty())) && (t.rows.is_empty()));
    assert!(((moved.arr[(1_usize)]) == (7)) && ((t.arr[(1_usize)]) == (7)));
    let mut assigned: State = <State>::default();
    (unsafe { MoveAssignableUnsafe::move_assign(&mut assigned, &mut moved) });
    assert!(
        ((assigned.grid[(0) as usize][(0) as usize]) == (100))
            && ((assigned.grid[(1) as usize][(1) as usize]) == (4))
    );
    assert!(
        ((assigned.elems[(2_usize)].coeffs[(1_usize)] as i32) == (7)) && (moved.elems.is_empty())
    );
    assert!(((assigned.arr[(1_usize)]) == (7)) && ((moved.arr[(1_usize)]) == (7)));
    let mut ca: [Counted; 3] = std::array::from_fn::<_, 3, _>(|_| <Counted>::default());
    ca[(1_usize)].v = 5;
    let mut cb: [Counted; 3] = {
        let mut __v = std::mem::MaybeUninit::<[Counted; 3]>::uninit();
        let __p = __v.as_mut_ptr() as *mut Counted;
        for __i in 0..3 {
            (*__p.add(__i)).move_constructor(&mut ca[__i]);
        }
        __v.assume_init()
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((cb[(1_usize)].v) == (5)))
            && ((ca[(1_usize)].v) == (-1_i32))
    );
    let mut cc: [Counted; 3] = cb.clone();
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (3))
            && ((cc[(1_usize)].v) == (5)))
            && ((cb[(1_usize)].v) == (5))
    );
    assert!(((3) == (3_usize)));
    cc[(2_usize)].v = 8;
    {
        for __i in 0..3 {
            cb[__i].copy_assign(&cc[__i]);
        }
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)) == (0)))
            && ((cb[(2_usize)].v) == (8))
    );
    {
        for __i in 0..3 {
            ca[__i].move_assign(&mut cb[__i]);
        }
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)) == (3))
            && ((ca[(2_usize)].v) == (8)))
            && ((cb[(2_usize)].v) == (-1_i32))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (3)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)) == (3))
    );
    let mut va: [Vec<i32>; 2] = std::array::from_fn::<_, 2, _>(|_| Default::default());
    {
        let __a1 = 1;
        va[(0_usize)].push(__a1)
    };
    let mut vb: [Vec<i32>; 2] = {
        let mut __v = std::mem::MaybeUninit::<[Vec<i32>; 2]>::uninit();
        let __p = __v.as_mut_ptr() as *mut Vec<i32>;
        for __i in 0..2 {
            (*__p.add(__i)).move_constructor(&mut va[__i]);
        }
        __v.assume_init()
    };
    assert!(((vb[(0_usize)].len()) == (1_usize)) && (va[(0_usize)].is_empty()));
    let mut vc: [Vec<i32>; 2] = std::array::from_fn::<_, 2, _>(|_| Default::default());
    {
        for __i in 0..2 {
            vc[__i].move_assign(&mut vb[__i]);
        }
    };
    assert!(((vc[(0_usize)].len()) == (1_usize)) && (vb[(0_usize)].is_empty()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_2);
    std::cell::LazyCell::force(&*&raw const moves_3);
    std::cell::LazyCell::force(&*&raw const copy_assigns_4);
    std::cell::LazyCell::force(&*&raw const move_assigns_5);
}
