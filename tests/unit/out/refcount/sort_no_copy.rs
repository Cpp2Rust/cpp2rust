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
#[derive(CppRecord, Destructible, TriviallyDestructible, Swappable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<Tracked >>)]
#[constructor(constructor_4, RvalueRef<Tracked >)]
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
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) -> Ptr<Tracked> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<Tracked>) -> Ptr<Tracked> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return (this).clone();
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
pub fn operator_lt_1(a: Ptr<Tracked>, b: Ptr<Tracked>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn greater_2(a: Ptr<Tracked>, b: Ptr<Tracked>) -> bool {
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
pub fn operator_lt_3(a: Ptr<MoveOnly>, b: Ptr<MoveOnly>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Bag {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<Tracked>,
}
impl Bag {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, items)));
    }
}
pub fn operator_lt_4(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
    return ({ CxxVector::size((field_ptr!(a, items)).bind_lvalue_const()) } < {
        CxxVector::size((field_ptr!(b, items)).bind_lvalue_const())
    });
}
pub fn operator_eq_5(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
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
                ({
                    let __r: Value<<Ptr<Tracked> as Subscripting<isize>>::SubscriptingResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (((({ (*arr.borrow())[(0) as usize].v } == 1)
            && ({ (*arr.borrow())[(1) as usize].v } == 1))
            && ({ (*arr.borrow())[(2) as usize].v } == 3))
            && ({ (*arr.borrow())[(3) as usize].v } == 4))
            && ({ (*arr.borrow())[(4) as usize].v } == 5)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(vec_, (CxxVector<Tracked>), |vec_| {
        DefaultConstructible::default_constructor((vec_.clone()))
    });
    CxxVector::reserve((vec_.as_pointer()).bind_lvalue(), 4_usize);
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
                ({
                    let __r: Value<
                        <RandomAccessIterator<Tracked> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v)
                == 2))
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.v)
                == 7))
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 3_usize).with(|__s| __s.v)
                == 8)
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
                ({
                    let __r: Value<
                        <RandomAccessIterator<Tracked> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if greater_2.call(__a.clone(), __b.clone()) {
                    std::cmp::Ordering::Less
                } else if greater_2.call(__b, __a) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 8)
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 3_usize).with(|__s| __s.v)
                == 1)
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
                ({
                    let __r: Value<
                        <RandomAccessIterator<Tracked> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if FnPtr::<fn(Ptr<Tracked>, Ptr<Tracked>) -> bool>::new(
                    |a: Ptr<Tracked>, b: Ptr<Tracked>| -> bool {
                        {
                            return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
                        }
                    },
                )
                .call(__a.clone(), __b.clone())
                {
                    std::cmp::Ordering::Less
                } else if FnPtr::<fn(Ptr<Tracked>, Ptr<Tracked>) -> bool>::new(
                    |a: Ptr<Tracked>, b: Ptr<Tracked>| -> bool {
                        {
                            return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
                        }
                    },
                )
                .call(__b, __a)
                {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 3_usize).with(|__s| __s.v)
                == 8)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_8, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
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
                ({
                    let __r: Value<
                        <RandomAccessIterator<Tracked> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if greater_2.call(__a.clone(), __b.clone()) {
                    std::cmp::Ordering::Less
                } else if greater_2.call(__b, __a) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v)
                == 8))
            && (CxxVector::element((vec_.as_pointer()).bind_lvalue(), 3_usize).with(|__s| __s.v)
                == 2)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bags: Value<Box<[Bag]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_11 in 0..3 {
        Bag::constructor_1(bags.as_pointer().decay().offset(__tmp_11));
    }
    let _dtor_bags =
        std::mem::DropGuard::new(bags.clone(), |__p| Destructible::destroy(__p.as_pointer()));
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
                ({
                    let __r: Value<<Ptr<Bag> as Subscripting<isize>>::SubscriptingResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::empty((field_ptr!(bags.decay().offset(0), items)).bind_lvalue_const()))
            && (CxxVector::size((field_ptr!(bags.decay().offset(1), items)).bind_lvalue_const())
                == 1_usize))
            && (CxxVector::size((field_ptr!(bags.decay().offset(2), items)).bind_lvalue_const())
                == 2_usize)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(bag_vec, (CxxVector<Bag>), |bag_vec| {
        Constructor::constructor((bag_vec.clone()), (3_usize,))
    });
    {
        let __init: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracked::constructor_2(__v.as_pointer(), 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (field_ptr!(
                CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), 1_usize),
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
                CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), 1_usize),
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
                CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), 2_usize),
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
                ({
                    let __r: Value<
                        <RandomAccessIterator<Bag> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::empty(
            (field_ptr!(
                CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), 0_usize),
                items
            ))
            .bind_lvalue_const()
        )) && (CxxVector::size(
            (field_ptr!(
                CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), 1_usize),
                items
            ))
            .bind_lvalue_const()
        ) == 1_usize))
            && (CxxVector::element(
                (field_ptr!(
                    CxxVector::element((bag_vec.as_pointer()).bind_lvalue(), 2_usize),
                    items
                ))
                .bind_lvalue(),
                1_usize
            )
            .with(|__s| __s.v)
                == 5)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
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
                ) && !<Bag as Cpp17EqualityComparable<_, _>>::is_equal(
                    {
                        let __r: Value<
                            <RandomAccessIterator<Bag> as Indirection>::IndirectionResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            __it.as_pointer().bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__r).ok().unwrap().into_inner()
                    },
                    bags.decay().offset(1).clone().bind_lvalue_const(),
                ) {
                    let __r: Value<
                        <RandomAccessIterator<Bag> as PrefixIncrement>::PrefixIncrementResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PrefixIncrement::prefix_increment(
                        __r.as_pointer(),
                        __it.as_pointer().bind_lvalue(),
                    );
                }
                MoveConstructible::move_constructor(
                    (__tmp_16.as_pointer()),
                    __it.as_pointer().bind_rvalue(),
                );
            }))
            .bind_lvalue_const(),
            (temporary!(__tmp_19, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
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
    };
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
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
                    CopyConstructible::copy_constructor(
                        __this,
                        __it.as_pointer().bind_lvalue_const(),
                    )
                });
                if NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    let __r: Value<
                        <RandomAccessIterator<Bag> as PrefixIncrement>::PrefixIncrementResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PrefixIncrement::prefix_increment(
                        __r.as_pointer(),
                        __it.as_pointer().bind_lvalue(),
                    );
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        if <Bag as LessThanComparable<_, _, _>>::is_less(
                            {
                                let __r: Value<
                                    <RandomAccessIterator<Bag> as Indirection>::IndirectionResult,
                                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Indirection::indirection(
                                    __r.as_pointer(),
                                    __best.as_pointer().bind_lvalue_const(),
                                );
                                Rc::try_unwrap(__r).ok().unwrap().into_inner()
                            },
                            {
                                let __r: Value<
                                    <RandomAccessIterator<Bag> as Indirection>::IndirectionResult,
                                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Indirection::indirection(
                                    __r.as_pointer(),
                                    __it.as_pointer().bind_lvalue_const(),
                                );
                                Rc::try_unwrap(__r).ok().unwrap().into_inner()
                            },
                        ) {
                            CopyAssignable::copy_assign(
                                __best.as_pointer(),
                                __it.as_pointer().bind_lvalue_const(),
                            );
                        }
                        let __r: Value<
                            <RandomAccessIterator<Bag> as PrefixIncrement>::PrefixIncrementResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        PrefixIncrement::prefix_increment(
                            __r.as_pointer(),
                            __it.as_pointer().bind_lvalue(),
                        );
                    }
                }
                MoveConstructible::move_constructor(
                    (__tmp_21.as_pointer()),
                    __best.as_pointer().bind_rvalue(),
                );
            }))
            .bind_lvalue_const(),
            (temporary!(__tmp_24, {
                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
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
    };
    assert!(
        ((if LessThanComparable::is_less(
            bags.decay().offset(2).clone().bind_lvalue_const(),
            bags.decay().offset(0).clone().bind_lvalue_const(),
        ) {
            bags.decay().offset(2)
        } else {
            bags.decay().offset(0)
        }) == (bags.decay().offset(0)))
    );
    assert!(
        ((if LessThanComparable::is_less(
            bags.decay().offset(0).clone().bind_lvalue_const(),
            bags.decay().offset(2).clone().bind_lvalue_const(),
        ) {
            bags.decay().offset(2)
        } else {
            bags.decay().offset(0)
        }) == (bags.decay().offset(2)))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let bag_map: Value<Map<Bag, (Value<Bag>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_bag_map = std::mem::DropGuard::new(bag_map.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    match (CxxVector::element(
        (bag_vec.as_pointer()).bind_lvalue(),
        2_usize,
    ),)
    {
        (__tmp_26,) => ({ (*bag_map.borrow_mut()).subscript_move(__tmp_26, || 0_i32) }),
    }
    .write(2);
    match (CxxVector::element(
        (bag_vec.as_pointer()).bind_lvalue(),
        0_usize,
    ),)
    {
        (__tmp_27,) => ({ (*bag_map.borrow_mut()).subscript_move(__tmp_27, || 0_i32) }),
    }
    .write(0);
    {
        temporary!(__tmp_28: Value<BidirectionalIterator<(Value<Bag>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(( (*( * {let __r: Value<<BidirectionalIterator<(Value<Bag>, Value<i32>)>  as Indirection>::IndirectionResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Indirection::indirection(__r.as_pointer(), (temporary!(__tmp_28, (__tmp_28.as_pointer()).write(bag_map .as_pointer() .with(|__m: &Map<Bag , (Value<Bag >, Value<i32 >)>| __m.find(&bags .decay() .offset(2 ) ))) )).bind_lvalue_const()); Rc::try_unwrap(__r).ok().unwrap().into_inner().as_pointer()} .upgrade().deref() ) .1.borrow()) == 2 ) )
    };
    {
        temporary!(__tmp_29: Value<BidirectionalIterator<(Value<Bag>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<BidirectionalIterator<(Value<Bag>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_29,
                (__tmp_29.as_pointer()).write(bag_map.as_pointer().with(
                    |__m: &Map<Bag, (Value<Bag>, Value<i32>)>| __m.find(&bags.decay().offset(1))
                ))
            ))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_30,
                (__tmp_30.as_pointer()).write(
                    bag_map
                        .as_pointer()
                        .with(|__m: &Map<Bag, (Value<Bag>, Value<i32>)>| __m.end())
                )
            ))
            .bind_lvalue_const()
        ))
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(moves, (CxxVector<MoveOnly>), |moves| {
        DefaultConstructible::default_constructor((moves.clone()))
    });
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
                ({
                    let __r: Value<
                        <RandomAccessIterator<MoveOnly> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((moves.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((moves.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v)
                == 2))
            && (CxxVector::element((moves.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.v)
                == 3)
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
                ({
                    let __r: Value<
                        <RandomAccessIterator<MoveOnly> as Subscripting<isize>>::SubscriptingResult,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Subscripting::subscripting(
                        __r.as_pointer(),
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__r).ok().unwrap().into_inner()
                })
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x);
                let __b = __at(__y);
                if FnPtr::<fn(Ptr<MoveOnly>, Ptr<MoveOnly>) -> bool>::new(
                    |a: Ptr<MoveOnly>, b: Ptr<MoveOnly>| -> bool {
                        {
                            return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
                        }
                    },
                )
                .call(__a.clone(), __b.clone())
                {
                    std::cmp::Ordering::Less
                } else if FnPtr::<fn(Ptr<MoveOnly>, Ptr<MoveOnly>) -> bool>::new(
                    |a: Ptr<MoveOnly>, b: Ptr<MoveOnly>| -> bool {
                        {
                            return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
                        }
                    },
                )
                .call(__b, __a)
                {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((moves.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 3)
            && (CxxVector::element((moves.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v)
                == 2))
            && (CxxVector::element((moves.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.v)
                == 1)
    );
    return copies_0.with(|rc| *rc.borrow());
}
impl LessThanComparable<Tracked, LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>> for Tracked {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_lt_1((a).clone(), (b).clone()) }));
    }
    fn is_less(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_35: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_35 =
                            Rc::new(RefCell::new(({ operator_lt_1((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_35.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl LessThanComparable<Bag, LvalueRef<Const<Bag>>, LvalueRef<Const<Bag>>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_lt_4((a).clone(), (b).clone()) }));
    }
    fn is_less(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_36: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_36 =
                            Rc::new(RefCell::new(({ operator_lt_4((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_36.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl Cpp17EqualityComparable<Bag, LvalueRef<Bag>, LvalueRef<Const<Bag>>> for Bag {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Bag>, b: LvalueRef<Const<Bag>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_eq_5((a).clone(), (b).clone()) }));
    }
    fn is_equal(a: LvalueRef<Bag>, b: LvalueRef<Const<Bag>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_37: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_37 =
                            Rc::new(RefCell::new(({ operator_eq_5((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_37.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl LessThanComparable<Bag, LvalueRef<Bag>, LvalueRef<Bag>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Bag>, b: LvalueRef<Bag>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_lt_4((a).clone(), (b).clone()) }));
    }
    fn is_less(a: LvalueRef<Bag>, b: LvalueRef<Bag>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_38: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_38 =
                            Rc::new(RefCell::new(({ operator_lt_4((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_38.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl LessThanComparable<MoveOnly, LvalueRef<Const<MoveOnly>>, LvalueRef<Const<MoveOnly>>>
    for MoveOnly
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ operator_lt_3((a).clone(), (b).clone()) }));
    }
    fn is_less(a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_39: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_39 =
                            Rc::new(RefCell::new(({ operator_lt_3((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_39.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
