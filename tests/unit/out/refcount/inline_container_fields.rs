extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Elem {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    #[byte_size(16)]
    #[array_len(4)]
    pub hist: Box<[i32]>,
    #[offset(24)]
    #[byte_size(24)]
    pub coeffs: CxxVector<i16, CxxStdAllocator<i16>>,
}
impl Elem {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Elem {
    fn default() -> Self {
        {
            Elem {
                id: 0_i32,
                hist: (0..4).map(|_| 0_i32).collect::<Box<[i32]>>(),
                coeffs: {
                    object!(__v, CxxVector<i16 , CxxStdAllocator<i16 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(88)]
pub struct State {
    #[offset(0)]
    pub count: i32,
    #[offset(4)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub grid: Box<[Box<[i32]>]>,
    #[offset(28)]
    #[byte_size(12)]
    #[array_len(3)]
    pub arr: Box<[i32]>,
    #[offset(40)]
    #[byte_size(24)]
    pub elems: CxxVector<Elem, CxxStdAllocator<Elem>>,
    #[offset(64)]
    #[byte_size(24)]
    pub rows: CxxVector<
        CxxVector<i32, CxxStdAllocator<i32>>,
        CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
    >,
}
impl State {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for State {
    fn default() -> Self {
        {
            State {
                count: 0_i32,
                grid: (0..2)
                    .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                    .collect::<Box<[Box<[i32]>]>>(),
                arr: Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(|_| 0_i32)),
                elems: {
                    object!(__v, CxxVector<Elem , CxxStdAllocator<Elem > >);
                    move_constructed(&__v.as_pointer())
                },
                rows: {
                    object!(
                        __v,
                        CxxVector<
                            CxxVector<i32, CxxStdAllocator<i32>>,
                            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                        >
                    );
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
pub fn sum_0(mut p: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                s += (elem!(p, i).read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn fill_1(mut s: Ptr<State>) {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 3) {
                        'for_body: {
                            index!(index!(field!(s, grid), i), j).write(((i * 3) + j));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    elem!(field_ref!(s, arr).decay(), 1_usize).write(7);
    CxxVector::resize(
        (field_ptr!(s, elems)).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
        3_usize,
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                field!(
                    CxxVector::element(
                        (field_ptr!(s, elems))
                            .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                        (i as usize)
                    ),
                    id
                )
                .write(i);
                array_elem!(
                    CxxVector::element(
                        (field_ptr!(s, elems))
                            .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                        (i as usize)
                    ),
                    hist,
                    i
                )
                .write((10 * i));
                ({
                    let __tmp_0: Value<i16> = Rc::new(RefCell::new((i as i16)));
                    CxxVector::resize_value(
                        (field_ptr!(
                            CxxVector::element(
                                (field_ptr!(s, elems))
                                    .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                                (i as usize)
                            ),
                            coeffs
                        ))
                        .bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
                        4_usize,
                        (__tmp_0.as_pointer()).bind::<LvalueRef<Const<i16>>>(),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    match (Rc::new(RefCell::new({object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) )); move_constructed(&__v.as_pointer())} )).as_pointer(),) { (__tmp_1,) => { CxxVector::push_back_rvalue((field_ptr!(s , rows) ).bind::<LvalueRef<CxxVector<CxxVector<i32 , CxxStdAllocator<i32 > > , CxxStdAllocator<CxxVector<i32 , CxxStdAllocator<i32 > > > >>>(), ((__tmp_1 ).clone()).bind::<RvalueRef<CxxVector<i32 , CxxStdAllocator<i32 > > >>()) } } ;
}
thread_local!(
    pub static copies_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copy_assigns_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static move_assigns_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
#[constructor(constructor_3, RvalueRef<Counted >)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Counted>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Counted>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Counted {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Counted>>) -> Ptr<Counted> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl MoveAssignable for Counted {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<Counted>) -> Ptr<Counted> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_5.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl Default for Counted {
    fn default() -> Self {
        { Counted { v: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<State> = Rc::new(RefCell::new(State {
        count: 0_i32,
        grid: (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
        arr: Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(|_| 0_i32)),
        elems: {
            object!(__v, CxxVector<Elem , CxxStdAllocator<Elem > >);
            move_constructed(&__v.as_pointer())
        },
        rows: {
            object!(
                __v,
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >
            );
            move_constructed(&__v.as_pointer())
        },
    }));
    ({ fill_1((s.as_pointer())) });
    assert!(
        ({
            ((*s.borrow()).grid[(1) as usize][(2) as usize] == 5)
                && (({ sum_0(array_field_ptr!(s.as_pointer(), grid).offset(1).decay(), 3) }) == 12)
        })
    );
    assert!(((elem!(field_ref!(s.as_pointer(), arr).decay(), 1_usize).read()) == 7));
    let mut e: Ptr<Elem> = (CxxVector::element(
        (field_ptr!(s.as_pointer(), elems))
            .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
        2_usize,
    ));
    let mut h: Ptr<i32> = array_field_ptr!(e, hist);
    let mut c: Ptr<i16> = (CxxVector::element(
        (field_ptr!(e, coeffs)).bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
        1_usize,
    ));
    let mut id: Ptr<i32> = (field_ptr!(
        CxxVector::element(
            (field_ptr!(s.as_pointer(), elems))
                .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
            1_usize
        ),
        id
    ));
    {
        let mut k: i32 = 0;
        'loop_: while (k < 4) {
            'for_body: {
                {
                    elem!(h, k).with_mut(|__v| *__v = *__v + k)
                };
            }
            k.prefix_inc();
        }
    }
    c.write({ (((c.read()) as i32) + 5) as i16 });
    id.write(11);
    (*s.borrow_mut()).count = 3;
    assert!(
        (({
            sum_0(
                array_field_ptr!(
                    CxxVector::element(
                        (field_ptr!(s.as_pointer(), elems))
                            .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                        2_usize
                    ),
                    hist
                ),
                4,
            )
        }) == 26)
            && (((CxxVector::element(
                (field_ptr!(
                    CxxVector::element(
                        (field_ptr!(s.as_pointer(), elems))
                            .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                        2_usize
                    ),
                    coeffs
                ))
                .bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
                1_usize
            )
            .read()) as i32)
                == 7)
    );
    assert!(
        (CxxVector::element(
            (field_ptr!(s.as_pointer(), elems))
                .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
            1_usize
        )
        .with(|__s| __s.id)
            == 11)
            && ({ h.offset((3) as isize) } == {
                (array_field_ptr!(
                    CxxVector::element(
                        (field_ptr!(s.as_pointer(), elems))
                            .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                        2_usize
                    ),
                    hist
                )
                .offset((3) as isize))
            })
    );
    let mut row: Ptr<i32> = (CxxVector::element(
        (CxxVector::element(
            (field_ptr!(s.as_pointer(), rows)).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            0_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    ));
    elem!(row, 2).write(9);
    assert!(
        ((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(s.as_pointer(), rows)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<i32, CxxStdAllocator<i32>>,
                        CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize
        )
        .read())
            == 9)
    );
    let t: Value<State> = Rc::new(RefCell::new((*s.borrow()).clone()));
    array_elem!(
        CxxVector::element(
            (field_ptr!(t.as_pointer(), elems))
                .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
            2_usize
        ),
        hist,
        0
    )
    .write(100);
    (*t.borrow_mut()).grid[(0) as usize][(0) as usize] = 100;
    CxxVector::element(
        (CxxVector::element(
            (field_ptr!(t.as_pointer(), rows)).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            0_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    )
    .write(100);
    assert!(
        ({
            (((array_elem!(
                CxxVector::element(
                    (field_ptr!(s.as_pointer(), elems))
                        .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                    2_usize
                ),
                hist,
                0
            )
            .read())
                == 0)
                && ((*s.borrow()).grid[(0) as usize][(0) as usize] == 0))
                && ((CxxVector::element(
                    (CxxVector::element(
                        (field_ptr!(s.as_pointer(), rows)).bind::<LvalueRef<
                            CxxVector<
                                CxxVector<i32, CxxStdAllocator<i32>>,
                                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                            >,
                        >>(),
                        0_usize,
                    ))
                    .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    0_usize,
                )
                .read())
                    == 1)
        })
    );
    assert!(
        (((CxxVector::element(
            (field_ptr!(
                CxxVector::element(
                    (field_ptr!(t.as_pointer(), elems))
                        .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                    2_usize
                ),
                coeffs
            ))
            .bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
            1_usize
        )
        .read()) as i32)
            == 7)
    );
    let mut p: Ptr<State> = (t.as_pointer());
    let __rhs = ({ (*p.upgrade().deref()).grid[(1) as usize][(1) as usize] } + {
        (elem!(field_ref!(p, arr).decay(), 1_usize).read())
    });
    array_elem!(
        CxxVector::element(
            (field_ptr!(p, elems)).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
            0_usize
        ),
        hist,
        3
    )
    .write(__rhs);
    assert!(
        ((array_elem!(
            CxxVector::element(
                (field_ptr!(t.as_pointer(), elems))
                    .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                0_usize
            ),
            hist,
            3
        )
        .read())
            == 11)
    );
    CxxVector::push_back(
        (field_ptr!(p, elems)).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
        (CxxVector::element(
            (field_ptr!(p, elems)).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
            2_usize,
        ))
        .bind::<LvalueRef<Const<Elem>>>(),
    );
    assert!(
        (CxxVector::size(
            (field_ptr!(p, elems))
                .bind::<LvalueRef<Const<CxxVector<Elem, CxxStdAllocator<Elem>>>>>()
        ) == 4_usize)
            && ((array_elem!(
                CxxVector::element(
                    (field_ptr!(p, elems))
                        .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                    3_usize
                ),
                hist,
                0
            )
            .read())
                == 100)
    );
    let elems: Value<CxxVector<Elem, CxxStdAllocator<Elem>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Elem , CxxStdAllocator<Elem > >, |__this| Constructor::constructor(__this, (2_usize ,)));
        move_constructed(&__v.as_pointer())
    }));
    let mut first: Ptr<Elem> = (CxxVector::element(
        (elems.as_pointer()).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
        0_usize,
    ));
    CxxVector::resize(
        (field_ptr!(
            CxxVector::element(
                (elems.as_pointer()).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                1_usize
            ),
            coeffs
        ))
        .bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
        2_usize,
    );
    CxxVector::element(
        (field_ptr!(
            CxxVector::element(
                (elems.as_pointer()).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                1_usize
            ),
            coeffs
        ))
        .bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
        1_usize,
    )
    .write(4_i16);
    let __rhs = (((CxxVector::element(
        (field_ptr!(
            CxxVector::element(
                (elems.as_pointer()).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                1_usize
            ),
            coeffs
        ))
        .bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
        1_usize,
    )
    .read()) as i32)
        + 1);
    array_elem!(
        CxxVector::element(
            (elems.as_pointer()).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
            1_usize
        ),
        hist,
        2
    )
    .write(__rhs);
    assert!(
        ((array_elem!(
            CxxVector::element(
                (elems.as_pointer()).bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                1_usize
            ),
            hist,
            2
        )
        .read())
            == 5)
            && ((array_elem!(first, hist, 2).read()) == 0)
    );
    object!(moved, State, |moved| {
        <State as MoveConstructible>::move_constructor(
            moved.clone(),
            RvalueRef::bind(t.as_pointer()),
        )
    });
    assert!(
        ({
            ((*moved.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*moved.borrow()).grid[(1) as usize][(2) as usize] == 5)
        })
    );
    assert!(
        ((CxxVector::size(
            (field_ptr!(moved.as_pointer(), elems))
                .bind::<LvalueRef<Const<CxxVector<Elem, CxxStdAllocator<Elem>>>>>()
        ) == 4_usize)
            && (CxxVector::empty(
                (field_ptr!(t.as_pointer(), elems))
                    .bind::<LvalueRef<Const<CxxVector<Elem, CxxStdAllocator<Elem>>>>>()
            )))
            && (CxxVector::empty((field_ptr!(t.as_pointer(), rows)).bind::<LvalueRef<
                Const<
                    CxxVector<
                        CxxVector<i32, CxxStdAllocator<i32>>,
                        CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                    >,
                >,
            >>()))
    );
    assert!(
        ((elem!(field_ref!(moved.as_pointer(), arr).decay(), 1_usize).read()) == 7)
            && ((elem!(field_ref!(t.as_pointer(), arr).decay(), 1_usize).read()) == 7)
    );
    let assigned: Value<State> = Rc::new(RefCell::new(State {
        count: 0_i32,
        grid: (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
        arr: Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(|_| 0_i32)),
        elems: {
            object!(__v, CxxVector<Elem , CxxStdAllocator<Elem > >);
            move_constructed(&__v.as_pointer())
        },
        rows: {
            object!(
                __v,
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >
            );
            move_constructed(&__v.as_pointer())
        },
    }));
    assign!(assigned = RvalueRef(moved));
    assert!(
        ({
            ((*assigned.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*assigned.borrow()).grid[(1) as usize][(1) as usize] == 4)
        })
    );
    assert!(
        (((CxxVector::element(
            (field_ptr!(
                CxxVector::element(
                    (field_ptr!(assigned.as_pointer(), elems))
                        .bind::<LvalueRef<CxxVector<Elem, CxxStdAllocator<Elem>>>>(),
                    2_usize
                ),
                coeffs
            ))
            .bind::<LvalueRef<CxxVector<i16, CxxStdAllocator<i16>>>>(),
            1_usize
        )
        .read()) as i32)
            == 7)
            && (CxxVector::empty(
                (field_ptr!(moved.as_pointer(), elems))
                    .bind::<LvalueRef<Const<CxxVector<Elem, CxxStdAllocator<Elem>>>>>()
            ))
    );
    assert!(
        ((elem!(field_ref!(assigned.as_pointer(), arr).decay(), 1_usize).read()) == 7)
            && ((elem!(field_ref!(moved.as_pointer(), arr).decay(), 1_usize).read()) == 7)
    );
    let ca: Value<Box<[Counted]>> =
        Rc::new(RefCell::new(Box::<[Counted]>::from(std::array::from_fn::<
            _,
            3,
            _,
        >(|_| {
            <Counted>::default_constructed()
        }))));
    (*ca.borrow_mut())[1_usize].v = 5;
    let cb: Value<Box<[Counted]>> = Rc::new(RefCell::new({
        let __v: Value<Box<[Counted]>> = Rc::new(RefCell::new(
            (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let __p: Ptr<Counted> = __v.decay();
        for __i in 0..3 {
            Constructor::constructor(
                __p.offset(__i),
                (RvalueRef::<Counted>::bind(ca.decay().offset(__i)),),
            );
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        (((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 0))
            && ({ (*cb.borrow())[1_usize].v } == 5))
            && ({ (*ca.borrow())[1_usize].v } == -1_i32)
    );
    let cc: Value<Box<[Counted]>> = Rc::new(RefCell::new(
        (0..3)
            .map(|__i| copy_constructed(cb.decay().offset(__i)))
            .collect(),
    ));
    assert!(
        ((copies_2.with(|rc| *rc.borrow()) == 3) && ({ (*cc.borrow())[1_usize].v } == 5))
            && ({ (*cb.borrow())[1_usize].v } == 5)
    );
    assert!((3 == 3_usize));
    (*cc.borrow_mut())[2_usize].v = 8;
    {
        for __i in 0..3 {
            assign!(*cb.as_pointer().decay().offset(__i) = *cc.decay().offset(__i));
        }
        cb.as_pointer()
    };
    assert!(
        ((copy_assigns_4.with(|rc| *rc.borrow()) == 3)
            && (move_assigns_5.with(|rc| *rc.borrow()) == 0))
            && ({ (*cb.borrow())[2_usize].v } == 8)
    );
    {
        for __i in 0..3 {
            assign!(*ca.as_pointer().decay().offset(__i) = RvalueRef(*cb.decay().offset(__i)));
        }
        ca.as_pointer()
    };
    assert!(
        ((move_assigns_5.with(|rc| *rc.borrow()) == 3) && ({ (*ca.borrow())[2_usize].v } == 8))
            && ({ (*cb.borrow())[2_usize].v } == -1_i32)
    );
    assert!(
        ((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 3))
            && (copy_assigns_4.with(|rc| *rc.borrow()) == 3)
    );
    let va: Value<Box<[CxxVector<i32, CxxStdAllocator<i32>>]>> = Rc::new(RefCell::new(Box::<
        [CxxVector<i32, CxxStdAllocator<i32>>],
    >::from(
        std::array::from_fn::<_, 2, _>(|_| CxxVector::zero_init()),
    )));
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (va.decay().offset(0_usize)).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    let vb: Value<Box<[CxxVector<i32, CxxStdAllocator<i32>>]>> = Rc::new(RefCell::new({
        let __v: Value<Box<[CxxVector<i32, CxxStdAllocator<i32>>]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let __p: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = __v.decay();
        for __i in 0..2 {
            Constructor::constructor(
                __p.offset(__i),
                (RvalueRef::<CxxVector<i32, CxxStdAllocator<i32>>>::bind(
                    va.decay().offset(__i),
                ),),
            );
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        (CxxVector::size(
            (vb.decay().offset(0_usize))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 1_usize)
            && (CxxVector::empty(
                (va.decay().offset(0_usize))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ))
    );
    let vc: Value<Box<[CxxVector<i32, CxxStdAllocator<i32>>]>> = Rc::new(RefCell::new(Box::<
        [CxxVector<i32, CxxStdAllocator<i32>>],
    >::from(
        std::array::from_fn::<_, 2, _>(|_| CxxVector::zero_init()),
    )));
    {
        for __i in 0..2 {
            assign!(*vc.as_pointer().decay().offset(__i) = RvalueRef(*vb.decay().offset(__i)));
        }
        vc.as_pointer()
    };
    assert!(
        (CxxVector::size(
            (vc.decay().offset(0_usize))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 1_usize)
            && (CxxVector::empty(
                (vb.decay().offset(0_usize))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = copy_assigns_4.with(|_| ());
    let _ = move_assigns_5.with(|_| ());
}
