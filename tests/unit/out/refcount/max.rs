extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static xs_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
);
pub fn size_of_2(mut i: i32) -> usize {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return ((i * 3) as usize);
}
pub fn pick_3(mut i: i32) -> Ptr<i32> {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return xs_1.with(|v| v.decay()).offset(i);
}
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Bag >>)]
#[byte_size(4)]
pub struct Bag {
    #[offset(0)]
    pub n: i32,
}
impl Bag {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, n).write(n);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Bag>>) {
        let o = o.as_pointer();
        field!(this, n).write(o.with(|__s| __s.n));
        (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn operator_lt_4(a: Ptr<Bag>, b: Ptr<Bag>) -> bool {
    return ({ a.with(|__s| __s.n) } < { b.with(|__s| __s.n) });
}
pub fn make_5(__return: Ptr<Bag>, mut n: i32) {
    Bag::constructor_1(__return.clone(), n);
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(1));
    let x2: Value<i32> = Rc::new(RefCell::new(2));
    let x3: Value<i32> = Rc::new(RefCell::new(10));
    let x4: Value<i32> = Rc::new(RefCell::new(20));
    let mut p1: Ptr<i32> = (x1.as_pointer());
    let mut p2: Ptr<i32> = (x2.as_pointer());
    let mut r1: i32 = (if LessThanComparable::is_less(
        x1.as_pointer().clone().bind_lvalue_const(),
        x2.as_pointer().clone().bind_lvalue_const(),
    ) {
        x2.as_pointer()
    } else {
        x1.as_pointer()
    }
    .read());
    let mut r2: i32 = (if LessThanComparable::is_less(
        x4.as_pointer().clone().bind_lvalue_const(),
        x3.as_pointer().clone().bind_lvalue_const(),
    ) {
        x4.as_pointer()
    } else {
        x3.as_pointer()
    }
    .read());
    let mut r3: i32 = (if LessThanComparable::is_less(
        (p1).clone().clone().bind_lvalue_const(),
        x2.as_pointer().clone().bind_lvalue_const(),
    ) {
        x2.as_pointer()
    } else {
        (p1).clone()
    }
    .read());
    let mut r4: i32 = (if LessThanComparable::is_less(
        x3.as_pointer().clone().bind_lvalue_const(),
        (p2).clone().clone().bind_lvalue_const(),
    ) {
        x3.as_pointer()
    } else {
        (p2).clone()
    }
    .read());
    let mut r5: i32 = {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (
            temporary!(__tmp_1 = Rc::new(RefCell::new(30))),
            temporary!(__tmp_3 = Rc::new(RefCell::new(40))),
        ) {
            (__tmp_0, __tmp_2) => {
                if LessThanComparable::is_less(
                    (__tmp_0).clone().clone().bind_lvalue_const(),
                    (__tmp_2).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_2).clone()
                } else {
                    (__tmp_0).clone()
                }
            }
        }
        .read())
    };
    assert!((((((r1 + r2) + r3) + r4) + r5) == 56));
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 7, 7, 3])));
    object!(max, (Ptr<i32>), |max| {
        temporary!(__tmp_4: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(__tmp_4 = Rc::new(RefCell::new(values.decay()))))
                .bind_parameter_object();
            let __last =
                (temporary!(__tmp_5 = Rc::new(RefCell::new(values.decay().offset((4) as isize)))))
                    .bind_parameter_object();
            object!(__best, Ptr<i32>, |__this| {
                CopyConstructible::copy_constructor(__this, __it.as_pointer().bind_lvalue_const())
            });
            if NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                let __r: Value<<Ptr<i32> as PrefixIncrement>::PrefixIncrementResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PrefixIncrement::prefix_increment(
                    __r.as_pointer(),
                    __it.as_pointer().bind_lvalue(),
                );
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    if <i32 as LessThanComparable<_, _, _>>::is_less(
                        {
                            let __r: Value<<Ptr<i32> as Indirection>::IndirectionResult> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Indirection::indirection(
                                __r.as_pointer(),
                                __best.as_pointer().bind_lvalue_const(),
                            );
                            Rc::try_unwrap(__r).ok().unwrap().into_inner()
                        },
                        {
                            let __r: Value<<Ptr<i32> as Indirection>::IndirectionResult> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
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
                    let __r: Value<<Ptr<i32> as PrefixIncrement>::PrefixIncrementResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PrefixIncrement::prefix_increment(
                        __r.as_pointer(),
                        __it.as_pointer().bind_lvalue(),
                    );
                }
            }
            MoveConstructible::move_constructor((max.clone()), __best.as_pointer().bind_rvalue());
        }
    });
    assert!(({ ({ (*max.borrow()).clone() } == { values.decay().offset((1) as isize) }) }));
    assert!(
        ((match (({ pick_3(0,) }), ({ pick_3(1,) }),) {
            (__tmp_6, __tmp_7) => {
                if LessThanComparable::is_less(
                    (__tmp_6).clone().clone().bind_lvalue_const(),
                    (__tmp_7).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_7).clone()
                } else {
                    (__tmp_6).clone()
                }
            }
        }
        .read())
            == 2)
            && (calls_0.with(|rc| *rc.borrow()) == 2)
    );
    assert!(
        ((match (({ pick_3(1,) }), ({ pick_3(0,) }),) {
            (__tmp_8, __tmp_9) => {
                if LessThanComparable::is_less(
                    (__tmp_9).clone().clone().bind_lvalue_const(),
                    (__tmp_8).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_9).clone()
                } else {
                    (__tmp_8).clone()
                }
            }
        }
        .read())
            == 1)
            && (calls_0.with(|rc| *rc.borrow()) == 4)
    );
    calls_0.with(|rc| *rc.borrow_mut() = 0);
    {
        temporary!(__tmp_11: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (
                temporary!(__tmp_11, ({ make_5(__tmp_11.as_pointer(), 1,) })),
                temporary!(__tmp_13, ({ make_5(__tmp_13.as_pointer(), 2,) })),
            ) {
                (__tmp_10, __tmp_12) => {
                    if LessThanComparable::is_less(
                        (__tmp_10).clone().clone().bind_lvalue_const(),
                        (__tmp_12).clone().clone().bind_lvalue_const(),
                    ) {
                        (__tmp_12).clone()
                    } else {
                        (__tmp_10).clone()
                    }
                }
            }
            .with(|__s| __s.n)
                == 2)
                && (match (
                    temporary!(__tmp_15, ({ make_5(__tmp_15.as_pointer(), 1,) })),
                    temporary!(__tmp_17, ({ make_5(__tmp_17.as_pointer(), 2,) })),
                ) {
                    (__tmp_14, __tmp_16) => {
                        if LessThanComparable::is_less(
                            (__tmp_16).clone().clone().bind_lvalue_const(),
                            (__tmp_14).clone().clone().bind_lvalue_const(),
                        ) {
                            (__tmp_16).clone()
                        } else {
                            (__tmp_14).clone()
                        }
                    }
                }
                .with(|__s| __s.n)
                    == 1)
        )
    };
    assert!((calls_0.with(|rc| *rc.borrow()) == 0));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                {
                    temporary!(__tmp_19: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_20: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    largest = (({
                        temporary!(__tmp_20 = Rc::new(RefCell::new((largest as u64))));
                        (match (temporary!(
                            __tmp_19 = Rc::new(RefCell::new((({ size_of_2(i,) }) as u64)))
                        ),)
                        {
                            (__tmp_18,) => {
                                if LessThanComparable::is_less(
                                    __tmp_20.as_pointer().clone().bind_lvalue_const(),
                                    (__tmp_18).clone().clone().bind_lvalue_const(),
                                ) {
                                    (__tmp_18).clone()
                                } else {
                                    __tmp_20.as_pointer()
                                }
                            }
                        }
                        .read())
                    }) as usize)
                };
            }
            i.prefix_inc();
        }
    }
    assert!((largest == 6_usize) && (calls_0.with(|rc| *rc.borrow()) == 3));
    return 0;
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
            temporary!(__tmp_21: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_21 =
                            Rc::new(RefCell::new(({ operator_lt_4((a).clone(), (b).clone(),) })))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_21.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
    let _ = xs_1.with(|_| ());
}
