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
    pub coeffs: UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>,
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
                coeffs: {
                    let mut __v: UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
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
    pub elems: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>,
    pub rows: UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    >,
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
                elems: {
                    let mut __v: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
                rows: {
                    let mut __v: UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    > = ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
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
    UnsafeCxxVector::resize(
        (&mut (*s).elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        3_usize,
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                *UnsafeCxxVector::element(
                    (&mut (*s).elems
                        as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                        .bind(),
                    (i as usize),
                )
                .id = i;
                *UnsafeCxxVector::element(
                    (&mut (*s).elems
                        as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                        .bind(),
                    (i as usize),
                )
                .hist[(i) as usize] = ((10) * (i));
                UnsafeCxxVector::resize_value(
                    (&mut *UnsafeCxxVector::element(
                        (&mut (*s).elems
                            as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                            .bind(),
                        (i as usize),
                    )
                    .coeffs
                        as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>)
                        .bind(),
                    4_usize,
                    (&mut { (i as i16) }).bind(),
                );
            }
            i.prefix_inc();
        }
    }
    UnsafeCxxVector::push_back(
        (&mut (*s).rows
            as LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >)
            .bind(),
        (&mut {
            {
                let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                    ZeroInitialization::zero_init();
                Constructor::constructor(
                    &raw mut __v,
                    (ParameterObject::bind(
                        (UnsafeCxxInitializerList::new([1, 2, 3]))
                            .bind()
                            .as_const_ptr()
                            .cast_mut(),
                    ),),
                );
                __v
            }
        })
            .bind(),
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
    unsafe fn copy_assign(this: *mut Self, o: LvalueRef<Const<Counted>>) -> *mut Counted {
        let o = (o.as_ptr() as *const Counted);
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_assigns_4)).prefix_inc();
        return &mut (*this);
    }
}
impl MoveAssignable for Counted {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<Counted>) -> *mut Counted {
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
        elems: {
            let mut __v: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        },
        rows: {
            let mut __v: UnsafeCxxVector<
                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
            > = ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        },
    };
    fill_1((&mut s as *mut State));
    assert!(
        ((s.grid[(1) as usize][(2) as usize]) == (5))
            && ((sum_0((s.grid[(1) as usize].as_mut_ptr()).cast_const(), 3,)) == (12))
    );
    assert!(((s.arr[(1_usize)]) == (7)));
    let mut e: *mut Elem = (&mut *UnsafeCxxVector::element(
        (&mut s.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        2_usize,
    ) as *mut Elem);
    let mut h: *mut i32 = (*e).hist.as_mut_ptr();
    let mut c: *mut i16 = (&mut *UnsafeCxxVector::element(
        (&mut (*e).coeffs as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>).bind(),
        1_usize,
    ) as *mut i16);
    let mut id: *mut i32 = (&mut *UnsafeCxxVector::element(
        (&mut s.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        1_usize,
    )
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
        ((sum_0(
            (*UnsafeCxxVector::element(
                (&mut s.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                    .bind(),
                2_usize
            )
            .hist
            .as_mut_ptr())
            .cast_const(),
            4,
        )) == (26))
            && (((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element(
                    (&mut s.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                        .bind(),
                    2_usize
                )
                .coeffs
                    as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>)
                    .bind(),
                1_usize
            )) as i32)
                == (7))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut s.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            1_usize
        )
        .id) == (11))
            && ((h.offset((3) as isize))
                == (&mut *UnsafeCxxVector::element(
                    (&mut s.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                        .bind(),
                    2_usize
                )
                .hist[(3) as usize] as *mut i32))
    );
    let mut row: *mut i32 = (&mut *UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element(
            (&mut s.rows
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            0_usize,
        ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        0_usize,
    ) as *mut i32);
    (*row.offset((2) as isize)) = 9;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut s.rows
                    as LvalueRef<
                        UnsafeCxxVector<
                            UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                            UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                        >,
                    >)
                    .bind(),
                0_usize
            ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind(),
            2_usize
        )) == (9))
    );
    let mut t: State = s.clone();
    *UnsafeCxxVector::element(
        (&mut t.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        2_usize,
    )
    .hist[(0) as usize] = 100;
    t.grid[(0) as usize][(0) as usize] = 100;
    *UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element(
            (&mut t.rows
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            0_usize,
        ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        0_usize,
    ) = 100;
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut s.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            2_usize
        )
        .hist[(0) as usize])
            == (0))
            && ((s.grid[(0) as usize][(0) as usize]) == (0)))
            && ((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element(
                    (&mut s.rows
                        as LvalueRef<
                            UnsafeCxxVector<
                                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                UnsafeCxxStdAllocator<
                                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                >,
                            >,
                        >)
                        .bind(),
                    0_usize
                ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                    .bind(),
                0_usize
            )) == (1))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut t.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                    .bind(),
                2_usize
            )
            .coeffs as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>)
                .bind(),
            1_usize
        )) as i32)
            == (7))
    );
    let mut p: *mut State = (&mut t as *mut State);
    *UnsafeCxxVector::element(
        (&mut (*p).elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        0_usize,
    )
    .hist[(3) as usize] = (((*p).grid[(1) as usize][(1) as usize]) + ((&mut (*p)).arr[(1_usize)]));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut t.elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            0_usize
        )
        .hist[(3) as usize])
            == (11))
    );
    UnsafeCxxVector::push_back(
        (&mut (*p).elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        (&mut *UnsafeCxxVector::element(
            (&mut (*p).elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                .bind(),
            2_usize,
        ))
            .bind(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut (*p).elems
                as LvalueRef<Const<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>)
                .bind()
        )) == (4_usize))
            && ((*UnsafeCxxVector::element(
                (&mut (*p).elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                    .bind(),
                3_usize
            )
            .hist[(0) as usize])
                == (100))
    );
    let mut elems: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> = {
        let mut __v: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (2_usize,));
        __v
    };
    let mut first: *mut Elem = (&mut *UnsafeCxxVector::element(
        (&mut elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        0_usize,
    ) as *mut Elem);
    UnsafeCxxVector::resize(
        (&mut *UnsafeCxxVector::element(
            (&mut elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            1_usize,
        )
        .coeffs as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>)
            .bind(),
        2_usize,
    );
    *UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element(
            (&mut elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            1_usize,
        )
        .coeffs as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>)
            .bind(),
        1_usize,
    ) = 4_i16;
    *UnsafeCxxVector::element(
        (&mut elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        1_usize,
    )
    .hist[(2) as usize] = (((*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element(
            (&mut elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            1_usize,
        )
        .coeffs as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>)
            .bind(),
        1_usize,
    )) as i32)
        + (1));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut elems as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            1_usize
        )
        .hist[(2) as usize])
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
        (((UnsafeCxxVector::size(
            (&mut moved.elems
                as LvalueRef<Const<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>)
                .bind()
        )) == (4_usize))
            && (UnsafeCxxVector::empty(
                (&mut t.elems
                    as LvalueRef<Const<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>)
                    .bind()
            )))
            && (UnsafeCxxVector::empty(
                (&mut t.rows
                    as LvalueRef<
                        Const<
                            UnsafeCxxVector<
                                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                UnsafeCxxStdAllocator<
                                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                >,
                            >,
                        >,
                    >)
                    .bind()
            ))
    );
    assert!(((moved.arr[(1_usize)]) == (7)) && ((t.arr[(1_usize)]) == (7)));
    let mut assigned: State = State {
        count: 0_i32,
        grid: std::array::from_fn::<_, 2, _>(|_| Default::default()),
        arr: std::array::from_fn::<_, 3, _>(|_| 0_i32),
        elems: {
            let mut __v: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        },
        rows: {
            let mut __v: UnsafeCxxVector<
                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
            > = ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        },
    };
    assign!(assigned = RvalueRef(moved));
    assert!(
        ((assigned.grid[(0) as usize][(0) as usize]) == (100))
            && ((assigned.grid[(1) as usize][(1) as usize]) == (4))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut assigned.elems
                    as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>)
                    .bind(),
                2_usize
            )
            .coeffs as LvalueRef<UnsafeCxxVector<i16, UnsafeCxxStdAllocator<i16>>>)
                .bind(),
            1_usize
        )) as i32)
            == (7))
            && (UnsafeCxxVector::empty(
                (&mut moved.elems
                    as LvalueRef<Const<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>>)
                    .bind()
            ))
    );
    assert!(((assigned.arr[(1_usize)]) == (7)) && ((moved.arr[(1_usize)]) == (7)));
    let mut ca: [Counted; 3] = std::array::from_fn::<_, 3, _>(|_| <Counted>::default_constructed());
    ca[(1_usize)].v = 5;
    let mut cb: [Counted; 3] = std::array::from_fn(|__i| move_constructed(&raw mut ca[__i]));
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((cb[(1_usize)].v) == (5)))
            && ((ca[(1_usize)].v) == (-1_i32))
    );
    let mut cc: [Counted; 3] = copy_constructed(&mut cb);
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
    let mut va: [UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>; 2] =
        std::array::from_fn::<_, 2, _>(|_| ZeroInitialization::zero_init());
    UnsafeCxxVector::push_back(
        (&mut va[(0_usize)] as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 1).bind(),
    );
    let mut vb: [UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>; 2] =
        std::array::from_fn(|__i| move_constructed(&raw mut va[__i]));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut vb[(0_usize)]
                as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (1_usize))
            && (UnsafeCxxVector::empty(
                (&mut va[(0_usize)]
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            ))
    );
    let mut vc: [UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>; 2] =
        std::array::from_fn::<_, 2, _>(|_| ZeroInitialization::zero_init());
    {
        for __i in 0..2 {
            assign!(vc[__i] = RvalueRef(vb[__i]));
        }
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut vc[(0_usize)]
                as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (1_usize))
            && (UnsafeCxxVector::empty(
                (&mut vb[(0_usize)]
                    as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            ))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_2);
    std::cell::LazyCell::force(&*&raw const moves_3);
    std::cell::LazyCell::force(&*&raw const copy_assigns_4);
    std::cell::LazyCell::force(&*&raw const move_assigns_5);
}
