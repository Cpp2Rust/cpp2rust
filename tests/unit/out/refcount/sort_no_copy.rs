extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Tracked>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Tracked>>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return LvalueRef::bind((this).clone());
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
pub fn operator_lt_1(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn greater_2(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<MoveOnly>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
pub fn operator_lt_3(a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Bag {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<Tracked>,
}
impl Bag {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Bag>>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, items)),
            ((field_ptr!(_a0, items)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Bag>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, items)),
            ((field_ptr!(_a0, items)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, items)), ());
    }
}
pub fn operator_lt_4(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ CxxVector::size((field_ptr!(a, items)).bind_lvalue_const()) } < {
        CxxVector::size((field_ptr!(b, items)).bind_lvalue_const())
    });
}
pub fn operator_eq_5(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ CxxVector::size((field_ptr!(a, items)).bind_lvalue_const()) } == {
        CxxVector::size((field_ptr!(b, items)).bind_lvalue_const())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
        (0..5).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Tracked::constructor_2(arr.as_pointer().decay().offset(0), 3);
        Tracked::constructor_2(arr.as_pointer().decay().offset(1), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(2), 4);
        Tracked::constructor_2(arr.as_pointer().decay().offset(3), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(4), 5);
    };
    {
        temporary!(__tmp_0: Value<Ptr< Tracked > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< Tracked > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_0 = Rc::new(RefCell::new(arr.decay())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_1 = Rc::new(RefCell::new(arr.decay().offset((5) as isize)))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Tracked> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((((({ (*arr.borrow())[(0) as usize].v } == 1)
            && ({ (*arr.borrow())[(1) as usize].v } == 1))
            && ({ (*arr.borrow())[(2) as usize].v } == 3))
            && ({ (*arr.borrow())[(3) as usize].v } == 4))
            && ({ (*arr.borrow())[(4) as usize].v } == 5))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(vec_, (CxxVector<Tracked>), |vec_| Constructor::construct(
        (vec_.clone()),
        ()
    ));
    CxxVector::reserve((vec_.as_pointer()).bind_lvalue(), (4_usize));
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 8);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (vec_.as_pointer()).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(CxxVector::begin((vec_.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_3,
                (__tmp_3.as_pointer()).write(CxxVector::end((vec_.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Tracked> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (((((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 1)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 2))
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 7))
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (3_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 8))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_4,
                (__tmp_4.as_pointer()).write(CxxVector::begin((vec_.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_5,
                (__tmp_5.as_pointer()).write(CxxVector::end((vec_.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Tracked> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if (greater_2).call(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Less
                } else if (greater_2).call(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 8)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (3_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 1))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_6,
                (__tmp_6.as_pointer()).write(CxxVector::begin((vec_.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_7,
                (__tmp_7.as_pointer()).write(CxxVector::end((vec_.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Tracked> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| { let __a = __at(__x); let __b = __at(__y); if (FnPtr::<fn(LvalueRef<Const<Tracked >>,LvalueRef<Const<Tracked >>,) -> bool >::new ( | a: LvalueRef<Const<Tracked >>, b: LvalueRef<Const<Tracked >>, | -> bool { { let a = a.as_pointer(); let b = b.as_pointer(); return ({ a.with(|__s| __s . v )  } < { b.with(|__s| __s . v )  }) ;
} } ) ).call( __a.clone().bind_lvalue_const(), __b.clone().bind_lvalue_const(), ) { std::cmp::Ordering::Less } else if (FnPtr::<fn(LvalueRef<Const<Tracked >>,LvalueRef<Const<Tracked >>,) -> bool >::new ( | a: LvalueRef<Const<Tracked >>, b: LvalueRef<Const<Tracked >>, | -> bool { { let a = a.as_pointer(); let b = b.as_pointer(); return ({ a.with(|__s| __s . v )  } < { b.with(|__s| __s . v )  }) ;
} } ) ).call(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal } });
            reorder(__order, __at);
        }
    };
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 1)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (3_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 8))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_8, {
                let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                Addition::addition(
                    (__tmp_8.as_pointer()),
                    (temporary!(
                        __tmp_9,
                        (__tmp_9.as_pointer())
                            .write(CxxVector::begin((vec_.as_pointer()).bind_lvalue()))
                    ))
                    .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            }))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_10,
                (__tmp_10.as_pointer()).write(CxxVector::end((vec_.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Tracked> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if (greater_2).call(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Less
                } else if (greater_2).call(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        ((((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 1)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 8))
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (3_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 2))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bags: Value<Box<[Bag]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_11 in 0..3 {
        Bag::constructor_1(bags.as_pointer().decay().offset(__tmp_11));
    }
    let _dtor_bags = std::mem::DropGuard::new(bags.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(bags.decay().offset(0), items)).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(bags.decay().offset(0), items)).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(bags.decay().offset(2), items)).bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        temporary!(__tmp_12: Value<Ptr< Bag > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<Ptr< Bag > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_12 = Rc::new(RefCell::new(bags.decay()))))
                .bind_parameter_object();
            let __last =
                (temporary!(__tmp_13 = Rc::new(RefCell::new(bags.decay().offset((3) as isize)))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Bag> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (((CxxVector::empty((field_ptr!(bags.decay().offset(0), items)).bind_lvalue_const()))
            && (CxxVector::size((field_ptr!(bags.decay().offset(1), items)).bind_lvalue_const())
                == 1_usize))
            && (CxxVector::size((field_ptr!(bags.decay().offset(2), items)).bind_lvalue_const())
                == 2_usize))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(bag_vec, (CxxVector<Bag>), |bag_vec| Constructor::construct(
        (bag_vec.clone()),
        ((3_usize),)
    ));
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(
                (CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
                items
            ))
            .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 5);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(
                (CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
                items
            ))
            .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 6);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(
                (CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (2_usize))).as_pointer(),
                items
            ))
            .bind_lvalue(),
            (RvalueRef::<Tracked>::bind(__init.as_pointer()),),
        )
    };
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_14,
                (__tmp_14.as_pointer())
                    .write(CxxVector::begin((bag_vec.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_15,
                (__tmp_15.as_pointer()).write(CxxVector::end((bag_vec.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Bag> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (((CxxVector::empty(
            (field_ptr!(
                (CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (0_usize))).as_pointer(),
                items
            ))
            .bind_lvalue_const()
        )) && (CxxVector::size(
            (field_ptr!(
                (CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
                items
            ))
            .bind_lvalue_const()
        ) == 1_usize))
            && ((CxxVector::element(
                (field_ptr!(
                    (CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (2_usize)))
                        .as_pointer(),
                    items
                ))
                .bind_lvalue(),
                (1_usize)
            ))
            .as_pointer()
            .with(|__s| __s.v)
                == 5))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_16, {
                    let __it = (temporary!(
                        __tmp_17,
                        (__tmp_17.as_pointer())
                            .write(CxxVector::begin((bag_vec.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_18,
                        (__tmp_18.as_pointer())
                            .write(CxxVector::end((bag_vec.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        (bags.decay().offset(1)).clone().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_16.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_19, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_19.as_pointer()),
                        (temporary!(
                            __tmp_20,
                            (__tmp_20.as_pointer())
                                .write(CxxVector::begin((bag_vec.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_21, {
                    let __it = (temporary!(
                        __tmp_22,
                        (__tmp_22.as_pointer())
                            .write(CxxVector::begin((bag_vec.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_23,
                        (__tmp_23.as_pointer())
                            .write(CxxVector::end((bag_vec.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    object!(__best, RandomAccessIterator<Bag>, |__this| {
                        Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
                    });
                    if NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    __best.as_pointer().bind_lvalue(),
                                    __it.as_pointer().bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                    }
                    Constructor::construct(
                        (__tmp_21.as_pointer()),
                        (__best.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_24, {
                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                    Addition::addition(
                        (__tmp_24.as_pointer()),
                        (temporary!(
                            __tmp_25,
                            (__tmp_25.as_pointer())
                                .write(CxxVector::begin((bag_vec.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    assert!(
        (((if LessThanComparable::is_less(
            (bags.decay().offset(2)).clone().bind_lvalue_const(),
            (bags.decay().offset(0)).clone().bind_lvalue_const(),
        ) {
            (bags.decay().offset(2)).bind_lvalue_const()
        } else {
            (bags.decay().offset(0)).bind_lvalue_const()
        })
        .as_pointer())
            == (bags.decay().offset(0)))
    );
    assert!(
        (((if LessThanComparable::is_less(
            (bags.decay().offset(0)).clone().bind_lvalue_const(),
            (bags.decay().offset(2)).clone().bind_lvalue_const(),
        ) {
            (bags.decay().offset(2)).bind_lvalue_const()
        } else {
            (bags.decay().offset(0)).bind_lvalue_const()
        })
        .as_pointer())
            == (bags.decay().offset(2)))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bag_map: Value<Map<Bag, (Value<Bag>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_bag_map = std::mem::DropGuard::new(bag_map.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    (match ((CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (2_usize))).as_pointer(),) {
        (__tmp_26,) => ({ (*bag_map.borrow_mut()).subscript_move((__tmp_26), || 0_i32) }),
    })
    .as_pointer()
    .write(2);
    (match ((CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), (0_usize))).as_pointer(),) {
        (__tmp_27,) => ({ (*bag_map.borrow_mut()).subscript_move((__tmp_27), || 0_i32) }),
    })
    .as_pointer()
    .write(0);
    {
        temporary!(__tmp_28: Value<BidirectionalIterator<(Value<Bag>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((*Indirection::indirection(
                (temporary!(
                    __tmp_28,
                    (__tmp_28.as_pointer()).write((bag_map.as_pointer()).with(
                        |__m: &Map<Bag, (Value<Bag>, Value<i32>)>| {
                            __m.find(&(bags.decay().offset(2)))
                        }
                    ))
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .as_pointer()
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 2)
        )
    };
    {
        temporary!(__tmp_29: Value<BidirectionalIterator<(Value<Bag>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<BidirectionalIterator<(Value<Bag>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_29,
                    (__tmp_29.as_pointer()).write((bag_map.as_pointer()).with(
                        |__m: &Map<Bag, (Value<Bag>, Value<i32>)>| {
                            __m.find(&(bags.decay().offset(1)))
                        }
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_30,
                    (__tmp_30.as_pointer()).write(
                        (bag_map.as_pointer())
                            .with(|__m: &Map<Bag, (Value<Bag>, Value<i32>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(
        moves,
        (CxxVector<MoveOnly>),
        |moves| Constructor::construct((moves.clone()), ())
    );
    {
        let __init: Value<MoveOnly> = Rc::new(RefCell::new({
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (moves.as_pointer()).bind_lvalue(),
            (RvalueRef::<MoveOnly>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<MoveOnly> = Rc::new(RefCell::new({
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (moves.as_pointer()).bind_lvalue(),
            (RvalueRef::<MoveOnly>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<MoveOnly> = Rc::new(RefCell::new({
            let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            MoveOnly::constructor_1(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (moves.as_pointer()).bind_lvalue(),
            (RvalueRef::<MoveOnly>::bind(__init.as_pointer()),),
        )
    };
    {
        temporary!(__tmp_31: Value<RandomAccessIterator<MoveOnly> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<MoveOnly> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_31,
                (__tmp_31.as_pointer()).write(CxxVector::begin((moves.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_32,
                (__tmp_32.as_pointer()).write(CxxVector::end((moves.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<MoveOnly> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((((CxxVector::element((moves.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 1)
            && ((CxxVector::element((moves.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 2))
            && ((CxxVector::element((moves.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 3))
    );
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<MoveOnly> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<MoveOnly> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_33,
                (__tmp_33.as_pointer()).write(CxxVector::begin((moves.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_34,
                (__tmp_34.as_pointer()).write(CxxVector::end((moves.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<MoveOnly> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| { let __a = __at(__x); let __b = __at(__y); if (FnPtr::<fn(LvalueRef<Const<MoveOnly >>,LvalueRef<Const<MoveOnly >>,) -> bool >::new ( | a: LvalueRef<Const<MoveOnly >>, b: LvalueRef<Const<MoveOnly >>, | -> bool { { let a = a.as_pointer(); let b = b.as_pointer(); return ({ a.with(|__s| __s . v )  } > { b.with(|__s| __s . v )  }) ;
} } ) ).call( __a.clone().bind_lvalue_const(), __b.clone().bind_lvalue_const(), ) { std::cmp::Ordering::Less } else if (FnPtr::<fn(LvalueRef<Const<MoveOnly >>,LvalueRef<Const<MoveOnly >>,) -> bool >::new ( | a: LvalueRef<Const<MoveOnly >>, b: LvalueRef<Const<MoveOnly >>, | -> bool { { let a = a.as_pointer(); let b = b.as_pointer(); return ({ a.with(|__s| __s . v )  } > { b.with(|__s| __s . v )  }) ;
} } ) ).call(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal } });
            reorder(__order, __at);
        }
    };
    assert!(
        ((((CxxVector::element((moves.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 3)
            && ((CxxVector::element((moves.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 2))
            && ((CxxVector::element((moves.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 1))
    );
    return copies_0.with(|rc| *rc.borrow());
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Tracked {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_lt_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_lt_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for Bag {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_eq_5(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_lt_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for MoveOnly {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_lt_3(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Tracked::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        MoveOnly::constructor_2(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Tracked::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<()> for Bag {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Bag::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Bag {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Bag::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
