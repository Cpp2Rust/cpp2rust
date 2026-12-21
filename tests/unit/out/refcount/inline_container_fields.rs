extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
    pub coeffs: CxxVector<i16>,
}
impl Elem {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Elem>) {
        let _a0 = _a0.as_pointer();
        field!(this, id).write({ (*_a0.upgrade().deref()).id });
        field!(this, hist).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).hist[(__i) as usize],
        )));
        Constructor::construct(
            (field_ptr!(this, coeffs)),
            ((field_ptr!(_a0, coeffs)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, id).write(0_i32);
        field!(this, hist).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        Constructor::construct((field_ptr!(this, coeffs)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
    pub elems: CxxVector<Elem>,
    #[offset(64)]
    #[byte_size(24)]
    pub rows: CxxVector<CxxVector<i32>>,
}
impl State {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<State>) {
        let _a0 = _a0.as_pointer();
        field!(this, count).write({ (*_a0.upgrade().deref()).count });
        field!(this, grid).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| {
                Box::<[_]>::from(std::array::from_fn::<_, 3, _>(|__i2: usize| {
                    (*_a0.upgrade().deref()).grid[(__i) as usize][(__i2) as usize]
                }))
            },
        )));
        {
            (field_ptr!(this, arr))
                .write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (field_ptr!(this, arr)).decay();
            for __i in 0..3 {
                Constructor::construct(
                    __p.offset(__i),
                    ((field_ref!(_a0, arr).decay()).offset(__i).bind_rvalue(),),
                );
            }
        };
        Constructor::construct(
            (field_ptr!(this, elems)),
            ((field_ptr!(_a0, elems)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, rows)),
            ((field_ptr!(_a0, rows)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, count).write(0_i32);
        field!(this, grid).write(
            (0..2)
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>(),
        );
        field!(this, arr).write(Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(|_| {
            0_i32
        })));
        Constructor::construct((field_ptr!(this, elems)), ());
        Constructor::construct((field_ptr!(this, rows)), ());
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
    CxxVector::resize((field_ptr!(s, elems)).bind_lvalue(), (3_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                field!(
                    (CxxVector::element((field_ptr!(s, elems)).bind_lvalue(), (i as usize)))
                        .as_pointer(),
                    id
                )
                .write(i);
                array_elem!(
                    (CxxVector::element((field_ptr!(s, elems)).bind_lvalue(), (i as usize)))
                        .as_pointer(),
                    hist,
                    i
                )
                .write((10 * i));
                CxxVector::resize_value(
                    (field_ptr!(
                        (CxxVector::element((field_ptr!(s, elems)).bind_lvalue(), (i as usize)))
                            .as_pointer(),
                        coeffs
                    ))
                    .bind_lvalue(),
                    (4_usize),
                    ((Rc::new(RefCell::new((i as i16)))).as_pointer()).bind_lvalue_const(),
                );
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_0: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (field_ptr!(s, rows)).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (__tmp_0.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
                        3
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            ))
            .bind_rvalue(),
        )
    };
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Counted>>) -> LvalueRef<Counted> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Counted {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Counted>) -> LvalueRef<Counted> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_5.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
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
    object!(s, (State), |s| {
        (field_ptr!(s.clone(), count)).write(0_i32);
        (field_ptr!(s.clone(), grid)).write(
            (0..2)
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>(),
        );
        (field_ptr!(s.clone(), arr)).write(Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(
            |_| 0_i32,
        )));
        Constructor::construct((field_ptr!(s.clone(), elems)), ());
        Constructor::construct((field_ptr!(s.clone(), rows)), ());
    });
    ({ fill_1((s.as_pointer())) });
    assert!(
        ({
            ((*s.borrow()).grid[(1) as usize][(2) as usize] == 5)
                && (({ sum_0(array_field_ptr!(s.as_pointer(), grid).offset(1).decay(), 3) }) == 12)
        })
    );
    assert!(((elem!(field_ref!(s.as_pointer(), arr).decay(), 1_usize).read()) == 7));
    let mut e: Ptr<Elem> =
        ((CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (2_usize)))
            .as_pointer());
    let mut h: Ptr<i32> = array_field_ptr!(e, hist);
    let mut c: Ptr<i16> =
        ((CxxVector::element((field_ptr!(e, coeffs)).bind_lvalue(), (1_usize))).as_pointer());
    let mut id: Ptr<i32> = (field_ptr!(
        (CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (1_usize)))
            .as_pointer(),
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
        ((({
            sum_0(
                array_field_ptr!(
                    (CxxVector::element(
                        (field_ptr!(s.as_pointer(), elems)).bind_lvalue(),
                        (2_usize)
                    ))
                    .as_pointer(),
                    hist
                ),
                4,
            )
        }) == 26)
            && (((CxxVector::element(
                (field_ptr!(
                    (CxxVector::element(
                        (field_ptr!(s.as_pointer(), elems)).bind_lvalue(),
                        (2_usize)
                    ))
                    .as_pointer(),
                    coeffs
                ))
                .bind_lvalue(),
                (1_usize)
            )
            .read()) as i32)
                == 7))
    );
    assert!(
        (((CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.id)
            == 11)
            && ({ h.offset((3) as isize) } == {
                (array_field_ptr!(
                    (CxxVector::element(
                        (field_ptr!(s.as_pointer(), elems)).bind_lvalue(),
                        (2_usize)
                    ))
                    .as_pointer(),
                    hist
                )
                .offset((3) as isize))
            }))
    );
    let mut row: Ptr<i32> = ((CxxVector::element(
        ((CxxVector::element((field_ptr!(s.as_pointer(), rows)).bind_lvalue(), (0_usize)))
            .as_pointer())
        .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer());
    elem!(row, 2).write(9);
    assert!(
        ((CxxVector::element(
            ((CxxVector::element((field_ptr!(s.as_pointer(), rows)).bind_lvalue(), (0_usize)))
                .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .read())
            == 9)
    );
    let t: Value<State> = Rc::new(RefCell::new((*s.borrow()).clone()));
    let _dtor_t = std::mem::DropGuard::new(t.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    array_elem!(
        (CxxVector::element((field_ptr!(t.as_pointer(), elems)).bind_lvalue(), (2_usize)))
            .as_pointer(),
        hist,
        0
    )
    .write(100);
    (*t.borrow_mut()).grid[(0) as usize][(0) as usize] = 100;
    (CxxVector::element(
        ((CxxVector::element((field_ptr!(t.as_pointer(), rows)).bind_lvalue(), (0_usize)))
            .as_pointer())
        .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer()
    .write(100);
    assert!(
        ({
            (((array_elem!(
                (CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (2_usize)))
                    .as_pointer(),
                hist,
                0
            )
            .read())
                == 0)
                && ((*s.borrow()).grid[(0) as usize][(0) as usize] == 0))
                && ((CxxVector::element(
                    ((CxxVector::element(
                        (field_ptr!(s.as_pointer(), rows)).bind_lvalue(),
                        (0_usize),
                    ))
                    .as_pointer())
                    .bind_lvalue(),
                    (0_usize),
                )
                .read())
                    == 1)
        })
    );
    assert!(
        (((CxxVector::element(
            (field_ptr!(
                (CxxVector::element((field_ptr!(t.as_pointer(), elems)).bind_lvalue(), (2_usize)))
                    .as_pointer(),
                coeffs
            ))
            .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == 7)
    );
    let mut p: Ptr<State> = (t.as_pointer());
    let __rhs = ({ (*p.upgrade().deref()).grid[(1) as usize][(1) as usize] } + {
        (elem!(field_ref!(p, arr).decay(), 1_usize).read())
    });
    array_elem!(
        (CxxVector::element((field_ptr!(p, elems)).bind_lvalue(), (0_usize))).as_pointer(),
        hist,
        3
    )
    .write(__rhs);
    assert!(
        ((array_elem!(
            (CxxVector::element((field_ptr!(t.as_pointer(), elems)).bind_lvalue(), (0_usize)))
                .as_pointer(),
            hist,
            3
        )
        .read())
            == 11)
    );
    CxxVector::push_back(
        (field_ptr!(p, elems)).bind_lvalue(),
        ((CxxVector::element((field_ptr!(p, elems)).bind_lvalue(), (2_usize))).as_pointer())
            .bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::size((field_ptr!(p, elems)).bind_lvalue_const()) == 4_usize)
            && ((array_elem!(
                (CxxVector::element((field_ptr!(p, elems)).bind_lvalue(), (3_usize))).as_pointer(),
                hist,
                0
            )
            .read())
                == 100))
    );
    object!(elems, (CxxVector<Elem>), |elems| Constructor::construct(
        (elems.clone()),
        ((2_usize),)
    ));
    let mut first: Ptr<Elem> =
        ((CxxVector::element((elems.as_pointer()).bind_lvalue(), (0_usize))).as_pointer());
    CxxVector::resize(
        (field_ptr!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            coeffs
        ))
        .bind_lvalue(),
        (2_usize),
    );
    (CxxVector::element(
        (field_ptr!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            coeffs
        ))
        .bind_lvalue(),
        (1_usize),
    ))
    .as_pointer()
    .write(4_i16);
    let __rhs = (((CxxVector::element(
        (field_ptr!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            coeffs
        ))
        .bind_lvalue(),
        (1_usize),
    )
    .read()) as i32)
        + 1);
    array_elem!(
        (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
        hist,
        2
    )
    .write(__rhs);
    assert!(
        (((array_elem!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            hist,
            2
        )
        .read())
            == 5)
            && ((array_elem!(first, hist, 2).read()) == 0))
    );
    object!(moved, State::constructor_3(RvalueRef::bind(t.as_pointer())));
    assert!(
        ({
            ((*moved.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*moved.borrow()).grid[(1) as usize][(2) as usize] == 5)
        })
    );
    assert!(
        (((CxxVector::size((field_ptr!(moved.as_pointer(), elems)).bind_lvalue_const())
            == 4_usize)
            && (CxxVector::empty((field_ptr!(t.as_pointer(), elems)).bind_lvalue_const())))
            && (CxxVector::empty((field_ptr!(t.as_pointer(), rows)).bind_lvalue_const())))
    );
    assert!(
        (((elem!(field_ref!(moved.as_pointer(), arr).decay(), 1_usize).read()) == 7)
            && ((elem!(field_ref!(t.as_pointer(), arr).decay(), 1_usize).read()) == 7))
    );
    object!(assigned, (State), |assigned| {
        (field_ptr!(assigned.clone(), count)).write(0_i32);
        (field_ptr!(assigned.clone(), grid)).write(
            (0..2)
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>(),
        );
        (field_ptr!(assigned.clone(), arr)).write(Box::<[i32]>::from(
            std::array::from_fn::<_, 3, _>(|_| 0_i32),
        ));
        Constructor::construct((field_ptr!(assigned.clone(), elems)), ());
        Constructor::construct((field_ptr!(assigned.clone(), rows)), ());
    });
    assign!(assigned = RvalueRef(moved));
    assert!(
        ({
            ((*assigned.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*assigned.borrow()).grid[(1) as usize][(1) as usize] == 4)
        })
    );
    assert!(
        ((((CxxVector::element(
            (field_ptr!(
                (CxxVector::element(
                    (field_ptr!(assigned.as_pointer(), elems)).bind_lvalue(),
                    (2_usize)
                ))
                .as_pointer(),
                coeffs
            ))
            .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == 7)
            && (CxxVector::empty((field_ptr!(moved.as_pointer(), elems)).bind_lvalue_const())))
    );
    assert!(
        (((elem!(field_ref!(assigned.as_pointer(), arr).decay(), 1_usize).read()) == 7)
            && ((elem!(field_ref!(moved.as_pointer(), arr).decay(), 1_usize).read()) == 7))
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
    object!(cb, (Box<[Counted]>), |cb| {
        (cb.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<Counted> = (cb.clone()).decay();
        for __i in 0..3 {
            Constructor::construct(__p.offset(__i), ((ca.decay()).offset(__i).bind_rvalue(),));
        }
    });
    assert!(
        ((((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 0))
            && ({ (*cb.borrow())[1_usize].v } == 5))
            && ({ (*ca.borrow())[1_usize].v } == -1_i32))
    );
    object!(cc, (Box<[Counted]>), |cc| {
        (cc.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<Counted> = (cc.clone()).decay();
        for __i in 0..3 {
            Constructor::construct(
                __p.offset(__i),
                ((cb.decay()).offset(__i).bind_lvalue_const(),),
            );
        }
    });
    assert!(
        (((copies_2.with(|rc| *rc.borrow()) == 3) && ({ (*cc.borrow())[1_usize].v } == 5))
            && ({ (*cb.borrow())[1_usize].v } == 5))
    );
    assert!((3 == 3_usize));
    (*cc.borrow_mut())[2_usize].v = 8;
    {
        for __i in 0..3 {
            assign!(*(cb.as_pointer()).decay().offset(__i) = *(cc.decay()).offset(__i));
        }
        (cb.as_pointer()).bind_lvalue()
    };
    assert!(
        (((copy_assigns_4.with(|rc| *rc.borrow()) == 3)
            && (move_assigns_5.with(|rc| *rc.borrow()) == 0))
            && ({ (*cb.borrow())[2_usize].v } == 8))
    );
    {
        for __i in 0..3 {
            assign!(*(ca.as_pointer()).decay().offset(__i) = RvalueRef(*(cb.decay()).offset(__i)));
        }
        (ca.as_pointer()).bind_lvalue()
    };
    assert!(
        (((move_assigns_5.with(|rc| *rc.borrow()) == 3) && ({ (*ca.borrow())[2_usize].v } == 8))
            && ({ (*cb.borrow())[2_usize].v } == -1_i32))
    );
    assert!(
        (((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 3))
            && (copy_assigns_4.with(|rc| *rc.borrow()) == 3))
    );
    let va: Value<Box<[CxxVector<i32>]>> = Rc::new(RefCell::new(Box::<[CxxVector<i32>]>::from(
        std::array::from_fn::<_, 2, _>(|_| CxxVector::zero_init()),
    )));
    let _dtor_va = std::mem::DropGuard::new(va.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    CxxVector::push_back_rvalue(
        (va.decay().offset(0_usize)).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(vb, (Box<[CxxVector<i32>]>), |vb| {
        (vb.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<CxxVector<i32>> = (vb.clone()).decay();
        for __i in 0..2 {
            Constructor::construct(__p.offset(__i), ((va.decay()).offset(__i).bind_rvalue(),));
        }
    });
    assert!(
        ((CxxVector::size((vb.decay().offset(0_usize)).bind_lvalue_const()) == 1_usize)
            && (CxxVector::empty((va.decay().offset(0_usize)).bind_lvalue_const())))
    );
    let vc: Value<Box<[CxxVector<i32>]>> = Rc::new(RefCell::new(Box::<[CxxVector<i32>]>::from(
        std::array::from_fn::<_, 2, _>(|_| CxxVector::zero_init()),
    )));
    let _dtor_vc = std::mem::DropGuard::new(vc.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        for __i in 0..2 {
            assign!(*(vc.as_pointer()).decay().offset(__i) = RvalueRef(*(vb.decay()).offset(__i)));
        }
        (vc.as_pointer()).bind_lvalue()
    };
    assert!(
        ((CxxVector::size((vc.decay().offset(0_usize)).bind_lvalue_const()) == 1_usize)
            && (CxxVector::empty((vb.decay().offset(0_usize)).bind_lvalue_const())))
    );
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Elem::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<()> for Counted {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Elem {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Elem::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Counted::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Counted::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = copy_assigns_4.with(|_| ());
    let _ = move_assigns_5.with(|_| ());
}
