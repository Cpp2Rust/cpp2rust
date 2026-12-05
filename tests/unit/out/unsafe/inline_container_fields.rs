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
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Elem {
    pub id: i32,
    pub hist: [i32; 4],
    pub coeffs: Vec<i16>,
}
impl Elem {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Elem {
    fn default() -> Self {
        unsafe {
            Elem {
                id: 0_i32,
                hist: [0_i32; 4],
                coeffs: Vec::new(),
            }
        }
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
pub struct State {
    pub count: i32,
    pub grid: [[i32; 3]; 2],
    pub arr: [i32; 3],
    pub elems: Vec<Elem>,
    pub rows: Vec<Vec<i32>>,
}
impl State {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for State {
    fn default() -> Self {
        unsafe {
            State {
                count: 0_i32,
                grid: [[0_i32; 3]; 2],
                arr: std::array::from_fn::<_, 3, _>(|_| 0_i32),
                elems: Vec::new(),
                rows: Vec::new(),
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
    (*s).elems
        .resize_with(3_usize, || <Elem>::default_constructed());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (&mut (*s)).elems[(i as usize)].id = i;
                (&mut (*s)).elems[(i as usize)].hist[(i) as usize] = ((10) * (i));
                {
                    let mut __tmp_1: i16 = (i as i16);
                    match ((&mut (&mut (*s)).elems[(i as usize)].coeffs as *mut Vec<i16>),) {
                        (__tmp_0,) => {
                            if 4_usize <= (*__tmp_0).len() {
                                (*__tmp_0).truncate(4_usize);
                                return;
                            }
                            let __a2: i16 = copy_constructed_unsafe(&mut __tmp_1);
                            (*__tmp_0).resize_with(4_usize - 1, || copy_constructed_unsafe(&__a2));
                            (*__tmp_0).push(__a2)
                        }
                    }
                };
            }
            i.prefix_inc();
        }
    }
    match ((&mut Vec::from([1, 2, 3]) as *mut Vec<i32>),) {
        (__tmp_2,) => (*s).rows.push_moved(__tmp_2),
    };
}
pub static mut copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Counted >>)]
#[constructor(constructor_3, RvalueRefUnsafe<Counted >)]
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Counted>>) {
        let o = (o.as_ptr() as *const Counted);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<Counted>) {
        let o = (o.as_ptr() as *mut Counted);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Counted {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<Counted>>) -> *mut Counted {
        let o = (o.as_ptr() as *const Counted);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)).prefix_inc();
        return &mut (*this);
    }
}
impl MoveAssignableUnsafe for Counted {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<Counted>) -> *mut Counted {
        let o = (o.as_ptr() as *mut Counted);
        (*this).v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)).prefix_inc();
        return &mut (*this);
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
    let mut s: State = State {
        count: 0_i32,
        grid: std::array::from_fn::<_, 2, _>(|_| Default::default()),
        arr: std::array::from_fn::<_, 3, _>(|_| 0_i32),
        elems: Vec::new(),
        rows: Vec::new(),
    };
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
    (*p).elems.push_copied(&mut (&mut (*p)).elems[(2_usize)]);
    assert!(
        (((*p).elems.len()) == (4_usize))
            && (((&mut (*p)).elems[(3_usize)].hist[(0) as usize]) == (100))
    );
    let mut elems: Vec<Elem> = Vec::from_fn(2_usize, |_| <Elem>::default_constructed());
    let mut first: *mut Elem = (&mut elems[(0_usize)] as *mut Elem);
    elems[(1_usize)].coeffs.resize_with(2_usize, || 0_i16);
    elems[(1_usize)].coeffs[(1_usize)] = 4_i16;
    elems[(1_usize)].hist[(2) as usize] = ((elems[(1_usize)].coeffs[(1_usize)] as i32) + (1));
    assert!(
        ((elems[(1_usize)].hist[(2) as usize]) == (5)) && (((*first).hist[(2) as usize]) == (0))
    );
    object_unsafe!(moved, State, |moved| {
        <State as MoveConstructibleUnsafe>::move_constructor(moved, RvalueRefUnsafe::bind(&mut t))
    });
    assert!(
        ((moved.grid[(0) as usize][(0) as usize]) == (100))
            && ((moved.grid[(1) as usize][(2) as usize]) == (5))
    );
    assert!((((moved.elems.len()) == (4_usize)) && (t.elems.is_empty())) && (t.rows.is_empty()));
    assert!(((moved.arr[(1_usize)]) == (7)) && ((t.arr[(1_usize)]) == (7)));
    let mut assigned: State = State {
        count: 0_i32,
        grid: std::array::from_fn::<_, 2, _>(|_| Default::default()),
        arr: std::array::from_fn::<_, 3, _>(|_| 0_i32),
        elems: Vec::new(),
        rows: Vec::new(),
    };
    assign_unsafe!(assigned = RvalueRefUnsafe(moved));
    assert!(
        ((assigned.grid[(0) as usize][(0) as usize]) == (100))
            && ((assigned.grid[(1) as usize][(1) as usize]) == (4))
    );
    assert!(
        ((assigned.elems[(2_usize)].coeffs[(1_usize)] as i32) == (7)) && (moved.elems.is_empty())
    );
    assert!(((assigned.arr[(1_usize)]) == (7)) && ((moved.arr[(1_usize)]) == (7)));
    let mut ca: [Counted; 3] = std::array::from_fn::<_, 3, _>(|_| <Counted>::default_constructed());
    ca[(1_usize)].v = 5;
    let mut cb: [Counted; 3] = std::array::from_fn(|__i| move_constructed_unsafe(&raw mut ca[__i]));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((cb[(1_usize)].v) == (5)))
            && ((ca[(1_usize)].v) == (-1_i32))
    );
    let mut cc: [Counted; 3] = copy_constructed_unsafe(&mut cb);
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (3))
            && ((cc[(1_usize)].v) == (5)))
            && ((cb[(1_usize)].v) == (5))
    );
    assert!(((3) == (3_usize)));
    cc[(2_usize)].v = 8;
    {
        for __i in 0..3 {
            assign_unsafe!(cb[__i] = cc[__i]);
        }
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)) == (0)))
            && ((cb[(2_usize)].v) == (8))
    );
    {
        for __i in 0..3 {
            assign_unsafe!(ca[__i] = RvalueRefUnsafe(cb[__i]));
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
        let mut __tmp_3: i32 = 1;
        va[(0_usize)].push_moved(&mut __tmp_3)
    };
    let mut vb: [Vec<i32>; 2] =
        std::array::from_fn(|__i| move_constructed_unsafe(&raw mut va[__i]));
    assert!(((vb[(0_usize)].len()) == (1_usize)) && (va[(0_usize)].is_empty()));
    let mut vc: [Vec<i32>; 2] = std::array::from_fn::<_, 2, _>(|_| Default::default());
    {
        for __i in 0..2 {
            assign_unsafe!(vc[__i] = RvalueRefUnsafe(vb[__i]));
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
