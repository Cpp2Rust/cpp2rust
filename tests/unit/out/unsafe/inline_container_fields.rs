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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Elem {
    pub id: i32,
    pub hist: [i32; 4],
    pub coeffs: CxxVector<i16>,
}
impl Elem {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Elem>) {
        let _a0 = (_a0.as_ptr() as *mut Elem);
        (&raw mut (*this).id).write((*_a0).id);
        (&raw mut (*this).hist).write(std::array::from_fn::<_, 4, _>(|__i: usize| {
            (*_a0).hist[(__i)]
        }));
        Constructor::construct(
            (&raw mut (*this).coeffs),
            ((&mut (*_a0).coeffs).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).id).write(0_i32);
        (&raw mut (*this).hist).write([0_i32; 4]);
        Constructor::construct((&raw mut (*this).coeffs), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct State {
    pub count: i32,
    pub grid: [[i32; 3]; 2],
    pub arr: [i32; 3],
    pub elems: CxxVector<Elem>,
    pub rows: CxxVector<CxxVector<i32>>,
}
impl State {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<State>) {
        let _a0 = (_a0.as_ptr() as *mut State);
        (&raw mut (*this).count).write((*_a0).count);
        (&raw mut (*this).grid).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::array::from_fn::<_, 3, _>(|__i2: usize| (*_a0).grid[(__i)][(__i2)])
        }));
        for __i in 0..3 {
            Constructor::construct(
                &raw mut (*(&raw mut (*this).arr))[__i],
                ((&raw mut ((&mut (*_a0)).arr)[__i]).bind_rvalue(),),
            );
        }
        Constructor::construct(
            (&raw mut (*this).elems),
            ((&mut (*_a0).elems).bind_rvalue(),),
        );
        Constructor::construct((&raw mut (*this).rows), ((&mut (*_a0).rows).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).count).write(0_i32);
        (&raw mut (*this).grid).write([[0_i32; 3]; 2]);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 3, _>(|_| 0_i32));
        Constructor::construct((&raw mut (*this).elems), ());
        Constructor::construct((&raw mut (*this).rows), ());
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
    CxxVector::resize((&mut (*s).elems).bind_lvalue(), (3_usize));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (*((CxxVector::element((&mut (*s).elems).bind_lvalue(), (i as usize))).as_ptr()
                    as *mut Elem))
                    .id = i;
                (*((CxxVector::element((&mut (*s).elems).bind_lvalue(), (i as usize))).as_ptr()
                    as *mut Elem))
                    .hist[(i) as usize] = ((10) * (i));
                CxxVector::resize_value(
                    (&mut (*((CxxVector::element((&mut (*s).elems).bind_lvalue(), (i as usize)))
                        .as_ptr() as *mut Elem))
                        .coeffs)
                        .bind_lvalue(),
                    (4_usize),
                    (&mut (i as i16)).bind_lvalue_const(),
                );
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut (*s).rows).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (&raw mut __tmp_0),
                    (
                        (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                            .bind_parameter_object(),
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
}
pub static mut copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_assigns_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Counted>) {
        let o = (o.as_ptr() as *mut Counted);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
    }
}
impl CopyAssignable for Counted {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Counted>>,
    ) -> LvalueRef<Counted> {
        let this = (this.as_ptr() as *mut Counted);
        let o = (o.as_ptr() as *const Counted);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Counted {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Counted>) -> LvalueRef<Counted> {
        let this = (this.as_ptr() as *mut Counted);
        let o = (o.as_ptr() as *mut Counted);
        (*this).v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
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
    object!(s, (State), |s| {
        (&raw mut (*s).count).write(0_i32);
        (&raw mut (*s).grid).write(std::array::from_fn::<_, 2, _>(|_| Default::default()));
        (&raw mut (*s).arr).write(std::array::from_fn::<_, 3, _>(|_| 0_i32));
        Constructor::construct((&raw mut (*s).elems), ());
        Constructor::construct((&raw mut (*s).rows), ());
    });
    fill_1((&mut s as *mut State));
    assert!(
        (((s.grid[(1) as usize][(2) as usize]) == (5))
            && ((sum_0((s.grid[(1) as usize].as_mut_ptr()).cast_const(), 3,)) == (12)))
    );
    assert!(((s.arr[(1_usize)]) == (7)));
    let mut e: *mut Elem = (&mut (*((CxxVector::element((&mut s.elems).bind_lvalue(), (2_usize)))
        .as_ptr() as *mut Elem)) as *mut Elem);
    let mut h: *mut i32 = (*e).hist.as_mut_ptr();
    let mut c: *mut i16 = (&mut (*((CxxVector::element((&mut (*e).coeffs).bind_lvalue(), (1_usize)))
        .as_ptr() as *mut i16)) as *mut i16);
    let mut id: *mut i32 = (&mut (*((CxxVector::element((&mut s.elems).bind_lvalue(), (1_usize)))
        .as_ptr() as *mut Elem))
        .id as *mut i32);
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
        (((sum_0(
            ((*((CxxVector::element((&mut s.elems).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Elem))
                .hist
                .as_mut_ptr())
            .cast_const(),
            4,
        )) == (26))
            && (((CxxVector::element(
                (&mut (*((CxxVector::element((&mut s.elems).bind_lvalue(), (2_usize))).as_ptr()
                    as *mut Elem))
                    .coeffs)
                    .bind_lvalue(),
                (1_usize)
            )
            .read()) as i32)
                == (7)))
    );
    assert!(
        ((((*((CxxVector::element((&mut s.elems).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Elem))
            .id)
            == (11))
            && ((h.offset((3) as isize))
                == (&mut (*((CxxVector::element((&mut s.elems).bind_lvalue(), (2_usize))).as_ptr()
                    as *mut Elem))
                    .hist[(3) as usize] as *mut i32)))
    );
    let mut row: *mut i32 = (&mut (*((CxxVector::element(
        ((CxxVector::element((&mut s.rows).bind_lvalue(), (0_usize))).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (0_usize),
    ))
    .as_ptr() as *mut i32)) as *mut i32);
    (*row.offset((2) as isize)) = 9;
    assert!(
        ((CxxVector::element(
            ((CxxVector::element((&mut s.rows).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<i32>)
                .bind_lvalue(),
            (2_usize)
        )
        .read())
            == (9))
    );
    let mut t: State = s.clone();
    let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*((CxxVector::element((&mut t.elems).bind_lvalue(), (2_usize))).as_ptr() as *mut Elem)).hist
        [(0) as usize] = 100;
    t.grid[(0) as usize][(0) as usize] = 100;
    (*((CxxVector::element(
        ((CxxVector::element((&mut t.rows).bind_lvalue(), (0_usize))).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (0_usize),
    ))
    .as_ptr() as *mut i32)) = 100;
    assert!(
        (((((*((CxxVector::element((&mut s.elems).bind_lvalue(), (2_usize))).as_ptr()
            as *mut Elem))
            .hist[(0) as usize])
            == (0))
            && ((s.grid[(0) as usize][(0) as usize]) == (0)))
            && ((CxxVector::element(
                ((CxxVector::element((&mut s.rows).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue(),
                (0_usize)
            )
            .read())
                == (1)))
    );
    assert!(
        (((CxxVector::element(
            (&mut (*((CxxVector::element((&mut t.elems).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Elem))
                .coeffs)
                .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == (7))
    );
    let mut p: *mut State = (&mut t as *mut State);
    (*((CxxVector::element((&mut (*p).elems).bind_lvalue(), (0_usize))).as_ptr() as *mut Elem))
        .hist[(3) as usize] =
        (((*p).grid[(1) as usize][(1) as usize]) + ((&mut (*p)).arr[(1_usize)]));
    assert!(
        (((*((CxxVector::element((&mut t.elems).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Elem))
            .hist[(3) as usize])
            == (11))
    );
    CxxVector::push_back(
        (&mut (*p).elems).bind_lvalue(),
        ((CxxVector::element((&mut (*p).elems).bind_lvalue(), (2_usize))).as_ptr() as *mut Elem)
            .bind_lvalue_const(),
    );
    assert!(
        (((CxxVector::size((&mut (*p).elems).bind_lvalue_const())) == (4_usize))
            && (((*((CxxVector::element((&mut (*p).elems).bind_lvalue(), (3_usize))).as_ptr()
                as *mut Elem))
                .hist[(0) as usize])
                == (100)))
    );
    object!(elems, (CxxVector<Elem>), |elems| Constructor::construct(
        (elems),
        ((2_usize),)
    ));
    let mut first: *mut Elem = (&mut (*((CxxVector::element((&mut elems).bind_lvalue(), (0_usize)))
        .as_ptr() as *mut Elem)) as *mut Elem);
    CxxVector::resize(
        (&mut (*((CxxVector::element((&mut elems).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Elem))
            .coeffs)
            .bind_lvalue(),
        (2_usize),
    );
    (*((CxxVector::element(
        (&mut (*((CxxVector::element((&mut elems).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Elem))
            .coeffs)
            .bind_lvalue(),
        (1_usize),
    ))
    .as_ptr() as *mut i16)) = 4_i16;
    (*((CxxVector::element((&mut elems).bind_lvalue(), (1_usize))).as_ptr() as *mut Elem)).hist
        [(2) as usize] = (((CxxVector::element(
        (&mut (*((CxxVector::element((&mut elems).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Elem))
            .coeffs)
            .bind_lvalue(),
        (1_usize),
    )
    .read()) as i32)
        + (1));
    assert!(
        ((((*((CxxVector::element((&mut elems).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Elem))
            .hist[(2) as usize])
            == (5))
            && (((*first).hist[(2) as usize]) == (0)))
    );
    object!(moved, State::constructor_3(RvalueRef::bind(&mut t)));
    assert!(
        (((moved.grid[(0) as usize][(0) as usize]) == (100))
            && ((moved.grid[(1) as usize][(2) as usize]) == (5)))
    );
    assert!(
        ((((CxxVector::size((&mut moved.elems).bind_lvalue_const())) == (4_usize))
            && (CxxVector::empty((&mut t.elems).bind_lvalue_const())))
            && (CxxVector::empty((&mut t.rows).bind_lvalue_const())))
    );
    assert!((((moved.arr[(1_usize)]) == (7)) && ((t.arr[(1_usize)]) == (7))));
    object!(assigned, (State), |assigned| {
        (&raw mut (*assigned).count).write(0_i32);
        (&raw mut (*assigned).grid).write(std::array::from_fn::<_, 2, _>(|_| Default::default()));
        (&raw mut (*assigned).arr).write(std::array::from_fn::<_, 3, _>(|_| 0_i32));
        Constructor::construct((&raw mut (*assigned).elems), ());
        Constructor::construct((&raw mut (*assigned).rows), ());
    });
    assign!(assigned = RvalueRef(moved));
    assert!(
        (((assigned.grid[(0) as usize][(0) as usize]) == (100))
            && ((assigned.grid[(1) as usize][(1) as usize]) == (4)))
    );
    assert!(
        ((((CxxVector::element(
            (&mut (*((CxxVector::element((&mut assigned.elems).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Elem))
                .coeffs)
                .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == (7))
            && (CxxVector::empty((&mut moved.elems).bind_lvalue_const())))
    );
    assert!((((assigned.arr[(1_usize)]) == (7)) && ((moved.arr[(1_usize)]) == (7))));
    let mut ca: [Counted; 3] = std::array::from_fn::<_, 3, _>(|_| <Counted>::default_constructed());
    ca[(1_usize)].v = 5;
    object!(cb, ([Counted; 3]), |cb| for __i in 0..3 {
        Constructor::construct(&raw mut (*(cb))[__i], ((&raw mut (ca)[__i]).bind_rvalue(),));
    });
    assert!(
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((cb[(1_usize)].v) == (5)))
            && ((ca[(1_usize)].v) == (-1_i32)))
    );
    object!(cc, ([Counted; 3]), |cc| Constructor::construct(
        (cc),
        ((&raw const *(&mut cb)).bind_lvalue_const(),)
    ));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (3))
            && ((cc[(1_usize)].v) == (5)))
            && ((cb[(1_usize)].v) == (5)))
    );
    assert!(((3) == (3_usize)));
    cc[(2_usize)].v = 8;
    {
        for __i in 0..3 {
            assign!((cb)[__i] = (cc)[__i]);
        }
        (&raw mut (cb)).bind_lvalue()
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)) == (0)))
            && ((cb[(2_usize)].v) == (8)))
    );
    {
        for __i in 0..3 {
            assign!((ca)[__i] = RvalueRef((cb)[__i]));
        }
        (&raw mut (ca)).bind_lvalue()
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_5)) == (3))
            && ((ca[(2_usize)].v) == (8)))
            && ((cb[(2_usize)].v) == (-1_i32)))
    );
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (3)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)) == (3)))
    );
    let mut va: [CxxVector<i32>; 2] =
        std::array::from_fn::<_, 2, _>(|_| ZeroInitialization::zero_init());
    let _dtor_va = std::mem::DropGuard::new(&raw mut va, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    CxxVector::push_back_rvalue((&mut va[(0_usize)]).bind_lvalue(), (&mut (1)).bind_rvalue());
    object!(vb, ([CxxVector<i32>; 2]), |vb| for __i in 0..2 {
        Constructor::construct(&raw mut (*(vb))[__i], ((&raw mut (va)[__i]).bind_rvalue(),));
    });
    assert!(
        (((CxxVector::size((&mut vb[(0_usize)]).bind_lvalue_const())) == (1_usize))
            && (CxxVector::empty((&mut va[(0_usize)]).bind_lvalue_const())))
    );
    let mut vc: [CxxVector<i32>; 2] =
        std::array::from_fn::<_, 2, _>(|_| ZeroInitialization::zero_init());
    let _dtor_vc = std::mem::DropGuard::new(&raw mut vc, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        for __i in 0..2 {
            assign!((vc)[__i] = RvalueRef((vb)[__i]));
        }
        (&raw mut (vc)).bind_lvalue()
    };
    assert!(
        (((CxxVector::size((&mut vc[(0_usize)]).bind_lvalue_const())) == (1_usize))
            && (CxxVector::empty((&mut vb[(0_usize)]).bind_lvalue_const())))
    );
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Elem::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Elem {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<()> for Counted {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Elem {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Elem::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Counted::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Counted::constructor_2(__return, LvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_2);
    std::cell::LazyCell::force(&*&raw const moves_3);
    std::cell::LazyCell::force(&*&raw const copy_assigns_4);
    std::cell::LazyCell::force(&*&raw const move_assigns_5);
}
