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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Elem {
    pub id: i32,
    pub hist: [i32; 4],
    pub coeffs: UnsafeCxxVector<i16>,
}
impl Elem {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).id).write(0_i32);
        (&raw mut (*this).hist).write([0_i32; 4]);
        DefaultConstructible::default_constructor((&raw mut (*this).coeffs));
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct State {
    pub count: i32,
    pub grid: [[i32; 3]; 2],
    pub arr: [i32; 3],
    pub elems: UnsafeCxxVector<Elem>,
    pub rows: UnsafeCxxVector<UnsafeCxxVector<i32>>,
}
impl State {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).count).write(0_i32);
        (&raw mut (*this).grid).write([[0_i32; 3]; 2]);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 3, _>(|_| 0_i32));
        DefaultConstructible::default_constructor((&raw mut (*this).elems));
        DefaultConstructible::default_constructor((&raw mut (*this).rows));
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
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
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
                        PrefixIncrement::prefix_increment((&mut j).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    (&mut (*s)).arr[(1_usize)] = 7;
    UnsafeCxxVector::resize((&mut (*s).elems).bind_lvalue(), 3_usize);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (*UnsafeCxxVector::element((&mut (*s).elems).bind_lvalue(), (i as usize))).id = i;
                (*UnsafeCxxVector::element((&mut (*s).elems).bind_lvalue(), (i as usize))).hist
                    [(i) as usize] = ((10) * (i));
                UnsafeCxxVector::resize_value(
                    (&mut (*UnsafeCxxVector::element(
                        (&mut (*s).elems).bind_lvalue(),
                        (i as usize),
                    ))
                    .coeffs)
                        .bind_lvalue(),
                    4_usize,
                    (&mut { (i as i16) }).bind_lvalue_const(),
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    UnsafeCxxVector::push_back_rvalue(
        (&mut (*s).rows).bind_lvalue(),
        (temporary!(UnsafeCxxVector<i32>, |__this| Constructor::constructor(
            (__this),
            ((&mut { UnsafeCxxInitializerList::new([1, 2, 3,]) }).bind_parameter_object(),)
        )))
        .bind_rvalue(),
    );
}
pub static mut copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
#[constructor(constructor_3, RvalueRef<Counted >)]
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Counted>>) {
        let o = (o.as_ptr() as *const Counted);
        (&raw mut (*this).v).write((*o).v);
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2))).bind_lvalue(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Counted>) {
        let o = (o.as_ptr() as *mut Counted);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3))).bind_lvalue(),
        );
    }
}
impl CopyAssignable for Counted {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<Counted>>) -> *mut Counted {
        let o = (o.as_ptr() as *const Counted);
        (*this).v = (*o).v;
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4))).bind_lvalue(),
        );
        return &mut (*this);
    }
}
impl MoveAssignable for Counted {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<Counted>) -> *mut Counted {
        let o = (o.as_ptr() as *mut Counted);
        (*this).v = (*o).v;
        (*o).v = -1_i32;
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5))).bind_lvalue(),
        );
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
    object!(s, State, |s| {
        (&raw mut (*s).count).write(0_i32);
        (&raw mut (*s).grid).write(std::array::from_fn::<_, 2, _>(|_| Default::default()));
        (&raw mut (*s).arr).write(std::array::from_fn::<_, 3, _>(|_| 0_i32));
        DefaultConstructible::default_constructor((&raw mut (*s).elems));
        DefaultConstructible::default_constructor((&raw mut (*s).rows));
    });
    fill_1((&mut s as *mut State));
    assert!(
        ((s.grid[(1) as usize][(2) as usize]) == (5))
            && ((sum_0((s.grid[(1) as usize].as_mut_ptr()).cast_const(), 3,)) == (12))
    );
    assert!(((s.arr[(1_usize)]) == (7)));
    let mut e: *mut Elem =
        (&mut (*UnsafeCxxVector::element((&mut s.elems).bind_lvalue(), 2_usize)) as *mut Elem);
    let mut h: *mut i32 = (*e).hist.as_mut_ptr();
    let mut c: *mut i16 =
        (&mut (*UnsafeCxxVector::element((&mut (*e).coeffs).bind_lvalue(), 1_usize)) as *mut i16);
    let mut id: *mut i32 =
        (&mut (*UnsafeCxxVector::element((&mut s.elems).bind_lvalue(), 1_usize)).id as *mut i32);
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < (4)) {
            'for_body: {
                (*h.offset((k) as isize)) += k;
            }
            PrefixIncrement::prefix_increment((&mut k).bind_lvalue());
        }
    }
    (*c) = (((*c) as i32) + 5) as i16;
    (*id) = 11;
    s.count = 3;
    assert!(
        ((sum_0(
            ((*UnsafeCxxVector::element((&mut s.elems).bind_lvalue(), 2_usize))
                .hist
                .as_mut_ptr())
            .cast_const(),
            4,
        )) == (26))
            && (((*UnsafeCxxVector::element(
                (&mut (*UnsafeCxxVector::element((&mut s.elems).bind_lvalue(), 2_usize)).coeffs)
                    .bind_lvalue(),
                1_usize
            )) as i32)
                == (7))
    );
    assert!(
        (((*UnsafeCxxVector::element((&mut s.elems).bind_lvalue(), 1_usize)).id) == (11))
            && ((h.offset((3) as isize))
                == (&mut (*UnsafeCxxVector::element((&mut s.elems).bind_lvalue(), 2_usize)).hist
                    [(3) as usize] as *mut i32))
    );
    let mut row: *mut i32 = (&mut (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut s.rows).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )) as *mut i32);
    (*row.offset((2) as isize)) = 9;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element((&mut s.rows).bind_lvalue(), 0_usize)).bind_lvalue(),
            2_usize
        )) == (9))
    );
    let mut t: State = s.clone();
    (*UnsafeCxxVector::element((&mut t.elems).bind_lvalue(), 2_usize)).hist[(0) as usize] = 100;
    t.grid[(0) as usize][(0) as usize] = 100;
    (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut t.rows).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )) = 100;
    assert!(
        ((((*UnsafeCxxVector::element((&mut s.elems).bind_lvalue(), 2_usize)).hist[(0) as usize])
            == (0))
            && ((s.grid[(0) as usize][(0) as usize]) == (0)))
            && ((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element((&mut s.rows).bind_lvalue(), 0_usize))
                    .bind_lvalue(),
                0_usize
            )) == (1))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut (*UnsafeCxxVector::element((&mut t.elems).bind_lvalue(), 2_usize)).coeffs)
                .bind_lvalue(),
            1_usize
        )) as i32)
            == (7))
    );
    let mut p: *mut State = (&mut t as *mut State);
    (*UnsafeCxxVector::element((&mut (*p).elems).bind_lvalue(), 0_usize)).hist[(3) as usize] =
        (((*p).grid[(1) as usize][(1) as usize]) + ((&mut (*p)).arr[(1_usize)]));
    assert!(
        (((*UnsafeCxxVector::element((&mut t.elems).bind_lvalue(), 0_usize)).hist[(3) as usize])
            == (11))
    );
    UnsafeCxxVector::push_back(
        (&mut (*p).elems).bind_lvalue(),
        (&mut *UnsafeCxxVector::element((&mut (*p).elems).bind_lvalue(), 2_usize))
            .bind_lvalue_const(),
    );
    assert!(
        ((UnsafeCxxVector::size((&mut (*p).elems).bind_lvalue_const())) == (4_usize))
            && (((*UnsafeCxxVector::element((&mut (*p).elems).bind_lvalue(), 3_usize)).hist
                [(0) as usize])
                == (100))
    );
    object!(elems, UnsafeCxxVector<Elem>, |elems| {
        Constructor::constructor((elems), (2_usize,))
    });
    let mut first: *mut Elem =
        (&mut (*UnsafeCxxVector::element((&mut elems).bind_lvalue(), 0_usize)) as *mut Elem);
    UnsafeCxxVector::resize(
        (&mut (*UnsafeCxxVector::element((&mut elems).bind_lvalue(), 1_usize)).coeffs)
            .bind_lvalue(),
        2_usize,
    );
    (*UnsafeCxxVector::element(
        (&mut (*UnsafeCxxVector::element((&mut elems).bind_lvalue(), 1_usize)).coeffs)
            .bind_lvalue(),
        1_usize,
    )) = 4_i16;
    (*UnsafeCxxVector::element((&mut elems).bind_lvalue(), 1_usize)).hist[(2) as usize] =
        (((*UnsafeCxxVector::element(
            (&mut (*UnsafeCxxVector::element((&mut elems).bind_lvalue(), 1_usize)).coeffs)
                .bind_lvalue(),
            1_usize,
        )) as i32)
            + (1));
    assert!(
        (((*UnsafeCxxVector::element((&mut elems).bind_lvalue(), 1_usize)).hist[(2) as usize])
            == (5))
            && (((*first).hist[(2) as usize]) == (0))
    );
    object!(moved, State, |moved| {
        <State as MoveConstructible>::move_constructor(moved, RvalueRef::bind(&mut t))
    });
    assert!(
        ((moved.grid[(0) as usize][(0) as usize]) == (100))
            && ((moved.grid[(1) as usize][(2) as usize]) == (5))
    );
    assert!(
        (((UnsafeCxxVector::size((&mut moved.elems).bind_lvalue_const())) == (4_usize))
            && (UnsafeCxxVector::empty((&mut t.elems).bind_lvalue_const())))
            && (UnsafeCxxVector::empty((&mut t.rows).bind_lvalue_const()))
    );
    assert!(((moved.arr[(1_usize)]) == (7)) && ((t.arr[(1_usize)]) == (7)));
    object!(assigned, State, |assigned| {
        (&raw mut (*assigned).count).write(0_i32);
        (&raw mut (*assigned).grid).write(std::array::from_fn::<_, 2, _>(|_| Default::default()));
        (&raw mut (*assigned).arr).write(std::array::from_fn::<_, 3, _>(|_| 0_i32));
        DefaultConstructible::default_constructor((&raw mut (*assigned).elems));
        DefaultConstructible::default_constructor((&raw mut (*assigned).rows));
    });
    assign!(assigned = RvalueRef(moved));
    assert!(
        ((assigned.grid[(0) as usize][(0) as usize]) == (100))
            && ((assigned.grid[(1) as usize][(1) as usize]) == (4))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut (*UnsafeCxxVector::element((&mut assigned.elems).bind_lvalue(), 2_usize)).coeffs)
                .bind_lvalue(),
            1_usize
        )) as i32)
            == (7))
            && (UnsafeCxxVector::empty((&mut moved.elems).bind_lvalue_const()))
    );
    assert!(((assigned.arr[(1_usize)]) == (7)) && ((moved.arr[(1_usize)]) == (7)));
    let mut ca: [Counted; 3] = std::array::from_fn::<_, 3, _>(|_| <Counted>::default_constructed());
    ca[(1_usize)].v = 5;
    object!(cb, [Counted; 3], |cb| for __i in 0..3 {
        MoveConstructible::move_constructor(
            &raw mut (*(cb))[__i],
            (&raw mut ca[__i]).bind_rvalue(),
        );
    });
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((cb[(1_usize)].v) == (5)))
            && ((ca[(1_usize)].v) == (-1_i32))
    );
    object!(cc, [Counted; 3], |cc| CopyConstructible::copy_constructor(
        (cc),
        (&raw const *&mut cb).bind_lvalue_const()
    ));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (3))
            && ((cc[(1_usize)].v) == (5)))
            && ((cb[(1_usize)].v) == (5))
    );
    assert!(((3) == (3_usize)));
    cc[(2_usize)].v = 8;
    {
        for __i in 0..3 {
            assign!(cb[__i] = cc[__i]);
        }
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)) == (0)))
            && ((cb[(2_usize)].v) == (8))
    );
    {
        for __i in 0..3 {
            assign!(ca[__i] = RvalueRef(cb[__i]));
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
    let mut va: [UnsafeCxxVector<i32>; 2] =
        std::array::from_fn::<_, 2, _>(|_| ZeroInitialization::zero_init());
    UnsafeCxxVector::push_back_rvalue((&mut va[(0_usize)]).bind_lvalue(), (&mut 1).bind_rvalue());
    object!(vb, [UnsafeCxxVector<i32>; 2], |vb| for __i in 0..2 {
        MoveConstructible::move_constructor(
            &raw mut (*(vb))[__i],
            (&raw mut va[__i]).bind_rvalue(),
        );
    });
    assert!(
        ((UnsafeCxxVector::size((&mut vb[(0_usize)]).bind_lvalue_const())) == (1_usize))
            && (UnsafeCxxVector::empty((&mut va[(0_usize)]).bind_lvalue_const()))
    );
    let mut vc: [UnsafeCxxVector<i32>; 2] =
        std::array::from_fn::<_, 2, _>(|_| ZeroInitialization::zero_init());
    {
        for __i in 0..2 {
            assign!(vc[__i] = RvalueRef(vb[__i]));
        }
    };
    assert!(
        ((UnsafeCxxVector::size((&mut vc[(0_usize)]).bind_lvalue_const())) == (1_usize))
            && (UnsafeCxxVector::empty((&mut vb[(0_usize)]).bind_lvalue_const()))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_2);
    std::cell::LazyCell::force(&*&raw const moves_3);
    std::cell::LazyCell::force(&*&raw const copy_assigns_4);
    std::cell::LazyCell::force(&*&raw const move_assigns_5);
}
