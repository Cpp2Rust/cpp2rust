extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static destroyed_0: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static destructions_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static constructions_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn reset_3() {
    destructions_1.with(|rc| *rc.borrow_mut() = 0);
    constructions_2.with(|rc| *rc.borrow_mut() = 0);
}
pub fn count_4() -> i32 {
    return destructions_1.with(|rc| *rc.borrow());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub id: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
        (*constructions_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn get(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.id);
    }
    pub fn bump(this: Ptr<Self>) -> i32 {
        return field!(this, id).with_mut(|__v| __v.prefix_inc().clone());
    }
}
impl Destructible for Tracked {
    fn destroy(this: Ptr<Self>) {
        (*destroyed_0.with(Value::clone).borrow_mut())
            [((*destructions_1.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
    }
}
operators!(
    Tracked,
    is_less = |__lhs, __rhs| { ({ operator_lt_5((__lhs).clone(), (__rhs).clone(),) }) },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ operator_add_6((__lhs).clone(), (__rhs).clone()) }));
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Source {
    #[offset(0)]
    pub id: i32,
}
impl Source {
    pub fn to_Tracked(this: Ptr<Self>, __return: Ptr<Tracked>) {
        {
            let __tmp_0: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_0_dtor = None;
            {
                Tracked::constructor_1(__tmp_0.as_pointer(), this.with(|__s| __s.id));
                __tmp_0_dtor = Some(std::mem::DropGuard::new(__tmp_0.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            }
        };
        return;
    }
}
impl Destructible for Source {
    fn destroy(this: Ptr<Self>) {
        (*destroyed_0.with(Value::clone).borrow_mut())
            [((*destructions_1.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            -this.with(|__s| __s.id);
    }
}
operators!(
    Source,
    is_less = |__lhs, __rhs| {
        {
            let __tmp_1: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_1_dtor = None;
            let __tmp_2: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_2_dtor = None;
            ({
                ({ Source::to_Tracked((__lhs).clone(), __tmp_1.as_pointer()) });
                __tmp_1_dtor = Some(std::mem::DropGuard::new(__tmp_1.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                ({ Source::to_Tracked((__rhs).clone(), __tmp_2.as_pointer()) });
                __tmp_2_dtor = Some(std::mem::DropGuard::new(__tmp_2.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                operator_lt_5(__tmp_1.as_pointer(), __tmp_2.as_pointer())
            })
        }
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write({
            let __tmp_3: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_3_dtor = None;
            let __tmp_4: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_4_dtor = None;
            ({
                ({ Source::to_Tracked((__lhs).clone(), __tmp_3.as_pointer()) });
                __tmp_3_dtor = Some(std::mem::DropGuard::new(__tmp_3.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                ({ Source::to_Tracked((__rhs).clone(), __tmp_4.as_pointer()) });
                __tmp_4_dtor = Some(std::mem::DropGuard::new(__tmp_4.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                operator_add_6(__tmp_3.as_pointer(), __tmp_4.as_pointer())
            })
        });
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Plain {
    #[offset(0)]
    pub id: i32,
}
impl Destructible for Plain {
    fn destroy(this: Ptr<Self>) {
        (*destroyed_0.with(Value::clone).borrow_mut())
            [((*destructions_1.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Nested {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub inner: Plain,
    #[offset(4)]
    pub other: i32,
}
pub fn operator_lt_5(left: Ptr<Tracked>, right: Ptr<Tracked>) -> bool {
    return ({ left.with(|__s| __s.id) } < { right.with(|__s| __s.id) });
}
pub fn operator_add_6(left: Ptr<Tracked>, right: Ptr<Tracked>) -> i32 {
    return ({ left.with(|__s| __s.id) } + { right.with(|__s| __s.id) });
}
pub fn make_7(__return: Ptr<Tracked>, mut id: i32) {
    {
        let __tmp_5: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_5_dtor = None;
        {
            Tracked::constructor_1(__tmp_5.as_pointer(), id);
            __tmp_5_dtor = Some(std::mem::DropGuard::new(__tmp_5.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        }
    };
    return;
}
pub fn make_plain_8(__return: Ptr<Plain>, mut id: i32) {
    __return.write(Plain { id: id });
    return;
}
pub fn make_nested_9(__return: Ptr<Nested>, mut id: i32) {
    __return.write(Nested {
        inner: Plain { id: id },
        other: 0,
    });
    return;
}
pub fn plain_id_of_10(plain: Ptr<Plain>) -> i32 {
    return plain.with(|__s| __s.id);
}
pub fn id_of_11(tracked: Ptr<Tracked>) -> i32 {
    return tracked.with(|__s| __s.id);
}
pub fn identity_12(tracked: Ptr<Tracked>) -> Ptr<Tracked> {
    return (tracked).clone();
}
pub fn same_13(value: Ptr<i32>) -> Ptr<i32> {
    return (value).clone();
}
pub fn test_14() {
    ({ reset_3() });
    let mut seen: i32 = {
        let mut __tmp_6: Value<i32>;
        (({
            __tmp_6 = Rc::new(RefCell::new(5));
            same_13(__tmp_6.as_pointer())
        })
        .read())
    };
    assert!((seen == 5));
    {
        let mut __tmp_7: Value<i32>;
        seen = (({
            __tmp_7 = Rc::new(RefCell::new((2.5_f64 as i32)));
            same_13(__tmp_7.as_pointer())
        })
        .read())
    };
    assert!((seen == 2));
    let mut alive: bool = {
        let __tmp_8: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_8_dtor = None;
        (({
            Tracked::constructor_1(__tmp_8.as_pointer(), 1);
            __tmp_8_dtor = Some(std::mem::DropGuard::new(__tmp_8.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_8.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    {
        object!(local, Tracked::constructor_1(7));
        {
            let mut __tmp_9: Value<Tracked>;
            let mut __tmp_9_dtor = None;
            alive = (({
                __tmp_9 = Rc::new(RefCell::new((*local.borrow()).clone()));
                __tmp_9_dtor = Some(std::mem::DropGuard::new(__tmp_9.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_9.as_pointer())
            }) == 7)
                && (({ count_4() }) == 1)
        };
        assert!(
            ((alive) && (({ count_4() }) == 2))
                && (({
                    let __idx0 = (1) as usize;
                    destroyed_0.with(|rc| rc.borrow()[__idx0])
                }) == 7)
        );
    }
}
pub fn test_15() {
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_10: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_11: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_11_dtor = None;
        let mut __tmp_10_dtor = None;
        {
            {
                Tracked::constructor_1(__tmp_11.as_pointer(), 1);
                __tmp_11_dtor = Some(std::mem::DropGuard::new(__tmp_11.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_10_dtor = Some(std::mem::DropGuard::new(__tmp_10.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_10.as_pointer()
        }
        .with(|__s| __s.id)
    };
    assert!((id == 1) && (({ count_4() }) == 1));
    let mut alive: bool = {
        let __tmp_12: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_12_dtor = None;
        (({
            Tracked::get({
                ({ make_7(__tmp_12.as_pointer(), 2) });
                __tmp_12_dtor = Some(std::mem::DropGuard::new(__tmp_12.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_12.as_pointer()
            })
        }) == 2)
            && (({ count_4() }) == 1)
    };
    assert!(alive);
    assert!(
        (({ count_4() }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
    let mut bumped: i32 = {
        let __tmp_13: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_13_dtor = None;
        ({
            Tracked::bump({
                ({ make_7(__tmp_13.as_pointer(), 3) });
                __tmp_13_dtor = Some(std::mem::DropGuard::new(__tmp_13.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_13.as_pointer()
            })
        })
    };
    assert!(
        ((bumped == 4) && (({ count_4() }) == 3))
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 4)
    );
    let mut plain: i32 = {
        let mut __tmp_14: Value<Plain>;
        let mut __tmp_14_dtor = None;
        {
            __tmp_14 = Rc::new(RefCell::new(Plain { id: 5 }));
            __tmp_14_dtor = Some(std::mem::DropGuard::new(__tmp_14.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_14.as_pointer()
        }
        .with(|__s| __s.id)
    };
    assert!(
        ((plain == 5) && (({ count_4() }) == 4))
            && (({
                let __idx0 = (3) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 5)
    );
    let mut inner: i32 = {
        let __tmp_15: Value<Nested> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_15_dtor = None;
        {
            ({ make_nested_9(__tmp_15.as_pointer(), 6) });
            __tmp_15_dtor = Some(std::mem::DropGuard::new(__tmp_15.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_15.as_pointer()
        }
        .with(|__s| __s.inner.id)
    };
    assert!(
        ((inner == 6) && (({ count_4() }) == 5))
            && (({
                let __idx0 = (4) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 6)
    );
}
pub fn test_16() {
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_16: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let __tmp_17: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let __tmp_18: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_18_dtor = None;
        let __tmp_19: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_19_dtor = None;
        let mut __tmp_17_dtor = None;
        let mut __tmp_16_dtor = None;
        elem!(
            {
                {
                    {
                        {
                            Tracked::constructor_1(__tmp_18.as_pointer(), 1);
                            __tmp_18_dtor =
                                Some(std::mem::DropGuard::new(__tmp_18.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        {
                            Tracked::constructor_1(__tmp_19.as_pointer(), 2);
                            __tmp_19_dtor =
                                Some(std::mem::DropGuard::new(__tmp_19.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                    };
                    __tmp_17_dtor = Some(std::mem::DropGuard::new(__tmp_17.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_16_dtor = Some(std::mem::DropGuard::new(__tmp_16.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_16.decay()
            },
            1
        )
        .with(|__s| __s.id)
    };
    assert!((id == 2) && (({ count_4() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    let mut alive: bool = {
        let __tmp_20: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let __tmp_21: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let __tmp_22: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_22_dtor = None;
        let __tmp_23: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_23_dtor = None;
        let mut __tmp_21_dtor = None;
        let mut __tmp_20_dtor = None;
        (({
            {
                {
                    {
                        Tracked::constructor_1(__tmp_22.as_pointer(), 3);
                        __tmp_22_dtor = Some(std::mem::DropGuard::new(__tmp_22.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    {
                        Tracked::constructor_1(__tmp_23.as_pointer(), 4);
                        __tmp_23_dtor = Some(std::mem::DropGuard::new(__tmp_23.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                };
                __tmp_21_dtor = Some(std::mem::DropGuard::new(__tmp_21.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_20_dtor = Some(std::mem::DropGuard::new(__tmp_20.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_20.decay()
        }
        .offset((1) as isize))
        .with(|__s| __s.id)
            == 4)
            && (({ count_4() }) == 2)
    };
    assert!((alive) && (({ count_4() }) == 4));
    assert!(
        (({
            let __idx0 = (2) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (3) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
}
pub fn sum_of_17(list: ParameterObject<CxxInitializerList<Tracked>>) -> i32 {
    let list = list.as_pointer();
    let mut sum: i32 = 0;
    'loop_: for __begin1 in Iterator::new(
        CxxInitializerList::begin(((list).clone()).bind_lvalue_const()),
        CxxInitializerList::end(((list).clone()).bind_lvalue_const()),
    ) {
        let tracked: Ptr<Tracked> = (__begin1.read());
        sum += tracked.with(|__s| __s.id);
    }
    return sum;
}
pub fn test_18() {
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_25: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_25_dtor = None;
        let __tmp_26: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_26_dtor = None;
        let mut __tmp_24: Value<CxxInitializerList<Tracked>>;
        (({
            __tmp_24 = Rc::new(RefCell::new(CxxInitializerList::new({
                let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                ));
                {
                    {
                        Tracked::constructor_1(__tmp_25.as_pointer(), 1);
                        __tmp_25_dtor = Some(std::mem::DropGuard::new(__tmp_25.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    {
                        Tracked::constructor_1(__tmp_26.as_pointer(), 2);
                        __tmp_26_dtor = Some(std::mem::DropGuard::new(__tmp_26.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                };
                *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                    .ok()
                    .unwrap()
            })));
            sum_of_17(ParameterObject::bind(__tmp_24.as_pointer()))
        }) == 3)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!(
        ((({ count_4() }) == 2)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_19() {
    ({ reset_3() });
    assert!((4usize == 4usize));
    object!(declared, Tracked, |declared| {
        let __tmp_27: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_27_dtor = None;
        {
            ({ make_7(__tmp_27.as_pointer(), 4) });
            __tmp_27_dtor = Some(std::mem::DropGuard::new(__tmp_27.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        }
    });
    assert!(
        (({ (*declared.borrow()).id } == 4) && (constructions_2.with(|rc| *rc.borrow()) == 1))
            && (({ count_4() }) == 0)
    );
}
pub fn test_20() {
    ({ reset_3() });
    {
        let __tmp_28: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_28_dtor = None;
        {
            Tracked::constructor_1(__tmp_28.as_pointer(), 1);
            __tmp_28_dtor = Some(std::mem::DropGuard::new(__tmp_28.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        }
    };
    assert!((({ count_4() }) == 1));
    {
        let __tmp_29: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_29_dtor = None;
        {
            ({ make_7(__tmp_29.as_pointer(), 2) });
            __tmp_29_dtor = Some(std::mem::DropGuard::new(__tmp_29.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        }
    };
    assert!((({ count_4() }) == 2));
    {
        let __tmp_30: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_30_dtor = None;
        &({
            ({ make_7(__tmp_30.as_pointer(), 3) });
            __tmp_30_dtor = Some(std::mem::DropGuard::new(__tmp_30.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        })
    };
    assert!(
        (({ count_4() }) == 3)
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
    {
        let mut __tmp_31: Value<Plain>;
        let mut __tmp_31_dtor = None;
        {
            __tmp_31 = Rc::new(RefCell::new(Plain { id: 4 }));
            __tmp_31_dtor = Some(std::mem::DropGuard::new(__tmp_31.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        }
    };
    assert!(
        (({ count_4() }) == 4)
            && (({
                let __idx0 = (3) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 4)
    );
    {
        let __tmp_32: Value<Plain> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_32_dtor = None;
        {
            ({ make_plain_8(__tmp_32.as_pointer(), 5) });
            __tmp_32_dtor = Some(std::mem::DropGuard::new(__tmp_32.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        }
    };
    assert!(
        (({ count_4() }) == 5)
            && (({
                let __idx0 = (4) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 5)
    );
}
pub fn by_value_21(tracked: ParameterObject<Tracked>) -> i32 {
    let tracked = tracked.as_pointer();
    return tracked.with(|__s| __s.id);
}
pub fn test_22() {
    ({ reset_3() });
    {
        object!(first, Tracked, |first| {
            let __tmp_33: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_33_dtor = None;
            {
                Tracked::constructor_1(__tmp_33.as_pointer(), 1);
                __tmp_33_dtor = Some(std::mem::DropGuard::new(__tmp_33.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            }
        });
        object!(second, Tracked, |second| {
            let __tmp_34: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_34_dtor = None;
            {
                ({ make_7(__tmp_34.as_pointer(), 2) });
                __tmp_34_dtor = Some(std::mem::DropGuard::new(__tmp_34.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            }
        });
        object!(converted, Tracked::constructor_1(4));
        assert!(
            ((({ count_4() }) == 0) && ({ (*first.borrow()).id } == 1))
                && ({ (*second.borrow()).id } == 2)
        );
        assert!(({ (*converted.borrow()).id } == 4));
    }
    assert!((({ count_4() }) == 3));
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_35: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_36: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_36_dtor = None;
        let mut __tmp_35_dtor = None;
        ({
            {
                Tracked::constructor_1(__tmp_36.as_pointer(), 3);
                __tmp_36_dtor = Some(std::mem::DropGuard::new(__tmp_36.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_35_dtor = Some(std::mem::DropGuard::new(__tmp_35.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            by_value_21(ParameterObject::bind(__tmp_35.as_pointer()))
        })
    };
    assert!((id == 3) && (({ count_4() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, Pointer<Const<i8 >>)]
#[byte_size(32)]
pub struct p4_pointer_into_argument_temporary_Text {
    #[offset(0)]
    #[byte_size(32)]
    pub chars: Vec<i8>,
}
impl p4_pointer_into_argument_temporary_Text {
    pub fn constructor_1(this: Ptr<Self>, chars: Pointer<Const<i8>>) {
        let mut chars = chars.as_pointer();
        field!(this, chars).write({
            let mut __bytes = chars.to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn data(this: Ptr<Self>) -> Ptr<i8> {
        return field_ref!(this, chars).decay();
    }
}
pub fn data_of_23(text: Ptr<p4_pointer_into_argument_temporary_Text>) -> Ptr<i8> {
    return ({ p4_pointer_into_argument_temporary_Text::data((text).clone()) });
}
pub fn make_24(__return: Ptr<p4_pointer_into_argument_temporary_Text>) {
    {
        let __tmp_37: Value<p4_pointer_into_argument_temporary_Text> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            p4_pointer_into_argument_temporary_Text::constructor_1(
                __tmp_37.as_pointer(),
                Pointer::bind(Ptr::<i8>::from_string_literal(b"hello")),
            );
        }
    };
    return;
}
pub fn test_25() {
    let mut first: i8 = {
        let __tmp_38: Value<p4_pointer_into_argument_temporary_Text> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            ({ make_24(__tmp_38.as_pointer()) });
            data_of_23(__tmp_38.as_pointer())
        })
        .read())
    };
    assert!(((first as i32) == (('h' as i8) as i32)));
}
pub fn test_26() {
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_39: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_40: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_40_dtor = None;
        let mut __tmp_39_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_40.as_pointer(), 1);
                __tmp_40_dtor = Some(std::mem::DropGuard::new(__tmp_40.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_39_dtor = Some(std::mem::DropGuard::new(__tmp_39.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_39.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    let mut sum: i32 = {
        let mut __tmp_41: Value<Plain>;
        let mut __tmp_41_dtor = None;
        let __tmp_42: Value<Plain> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_42_dtor = None;
        (({
            __tmp_41 = Rc::new(RefCell::new(Plain { id: 2 }));
            __tmp_41_dtor = Some(std::mem::DropGuard::new(__tmp_41.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            plain_id_of_10(__tmp_41.as_pointer())
        }) + ({
            ({ make_plain_8(__tmp_42.as_pointer(), 3) });
            __tmp_42_dtor = Some(std::mem::DropGuard::new(__tmp_42.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            plain_id_of_10(__tmp_42.as_pointer())
        }))
    };
    assert!((sum == 5) && (({ count_4() }) == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i8)]
#[byte_size(2)]
pub struct p4_pointer_into_conditional_temporary_Text {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    pub chars: Box<[i8]>,
}
impl p4_pointer_into_conditional_temporary_Text {
    pub fn constructor_1(this: Ptr<Self>, mut first: i8) {
        field!(this, chars).write(Box::new([first, 0_i8]));
    }
    pub fn data(this: Ptr<Self>) -> Ptr<i8> {
        return array_field_ptr!(this, chars);
    }
}
impl Destructible for p4_pointer_into_conditional_temporary_Text {
    fn destroy(this: Ptr<Self>) {
        array_elem!(this, chars, 0).write(0_i8);
    }
}
pub fn data_of_27(text: Ptr<p4_pointer_into_conditional_temporary_Text>) -> Ptr<i8> {
    return ({ p4_pointer_into_conditional_temporary_Text::data((text).clone()) });
}
pub fn make_28(__return: Ptr<p4_pointer_into_conditional_temporary_Text>, mut first: i8) {
    {
        let __tmp_43: Value<p4_pointer_into_conditional_temporary_Text> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_43_dtor = None;
        {
            p4_pointer_into_conditional_temporary_Text::constructor_1(__tmp_43.as_pointer(), first);
            __tmp_43_dtor = Some(std::mem::DropGuard::new(__tmp_43.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
        }
    };
    return;
}
pub fn test_29(mut flag: bool) {
    let mut other: Ptr<i8> = Ptr::<i8>::from_string_literal(b"x");
    let mut first: i8 = {
        let __tmp_44: Value<p4_pointer_into_conditional_temporary_Text> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_44_dtor = None;
        ((if flag {
            ({
                ({ make_28(__tmp_44.as_pointer(), ('h' as i8)) });
                __tmp_44_dtor = Some(std::mem::DropGuard::new(__tmp_44.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                data_of_27(__tmp_44.as_pointer())
            })
        } else {
            (other).clone()
        })
        .read())
    };
    assert!(((first as i32) == (('h' as i8) as i32)));
}
pub fn test_30(mut flag: bool) {
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_45: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_46: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_46_dtor = None;
        let mut __tmp_45_dtor = None;
        ((if flag {
            ({
                {
                    Tracked::constructor_1(__tmp_46.as_pointer(), 1);
                    __tmp_46_dtor = Some(std::mem::DropGuard::new(__tmp_46.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_45_dtor = Some(std::mem::DropGuard::new(__tmp_45.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_45.as_pointer())
            })
        } else {
            0
        }) == 1)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_31(mut flag: bool) {
    ({ reset_3() });
    let mut taken: bool = {
        let __tmp_47: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_48: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_48_dtor = None;
        let mut __tmp_47_dtor = None;
        (flag)
            && (({
                {
                    Tracked::constructor_1(__tmp_48.as_pointer(), 1);
                    __tmp_48_dtor = Some(std::mem::DropGuard::new(__tmp_48.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_47_dtor = Some(std::mem::DropGuard::new(__tmp_47.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_47.as_pointer())
            }) == 1)
    };
    assert!((!(taken)) && (({ count_4() }) == 0));
    let mut seen: i32 = {
        let __tmp_49: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_50: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_50_dtor = None;
        let mut __tmp_49_dtor = None;
        let __tmp_51: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_52: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_52_dtor = None;
        let mut __tmp_51_dtor = None;
        if flag {
            ({
                {
                    Tracked::constructor_1(__tmp_50.as_pointer(), 2);
                    __tmp_50_dtor = Some(std::mem::DropGuard::new(__tmp_50.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_49_dtor = Some(std::mem::DropGuard::new(__tmp_49.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_49.as_pointer())
            })
        } else {
            ({
                {
                    Tracked::constructor_1(__tmp_52.as_pointer(), 3);
                    __tmp_52_dtor = Some(std::mem::DropGuard::new(__tmp_52.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_51_dtor = Some(std::mem::DropGuard::new(__tmp_51.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_51.as_pointer())
            })
        }
    };
    assert!(
        ((seen == 3) && (({ count_4() }) == 1))
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
    let mut skipped: bool = {
        let __tmp_53: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_54: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_54_dtor = None;
        let mut __tmp_53_dtor = None;
        (!(flag))
            || (({
                {
                    Tracked::constructor_1(__tmp_54.as_pointer(), 4);
                    __tmp_54_dtor = Some(std::mem::DropGuard::new(__tmp_54.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_53_dtor = Some(std::mem::DropGuard::new(__tmp_53.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_53.as_pointer())
            }) == 4)
    };
    assert!(
        ((skipped) && (({ count_4() }) == 1)) && (constructions_2.with(|rc| *rc.borrow()) == 1)
    );
}
pub fn test_32() {
    ({ reset_3() });
    let mut seen: i32 = {
        let __tmp_55: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_56: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_56_dtor = None;
        let mut __tmp_55_dtor = None;
        {
            &({
                {
                    Tracked::constructor_1(__tmp_56.as_pointer(), 1);
                    __tmp_56_dtor = Some(std::mem::DropGuard::new(__tmp_56.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_55_dtor = Some(std::mem::DropGuard::new(__tmp_55.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_55.as_pointer())
            });
            ({ count_4() })
        }
    };
    assert!((seen == 0) && (({ count_4() }) == 1));
}
pub fn test_33() {
    ({ reset_3() });
    let mut iterations: i32 = 0;
    'loop_: while {
        let __tmp_57: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_58: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_58_dtor = None;
        let mut __tmp_57_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_58.as_pointer(), iterations);
                __tmp_58_dtor = Some(std::mem::DropGuard::new(__tmp_58.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_57_dtor = Some(std::mem::DropGuard::new(__tmp_57.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_57.as_pointer())
        }) < 3)
    } {
        assert!((({ count_4() }) == (iterations + 1)));
        iterations.prefix_inc();
    }
    assert!((iterations == 3) && (({ count_4() }) == 4));
}
pub fn test_34() {
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_59: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_60: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_60_dtor = None;
        let mut __tmp_59_dtor = None;
        ({
            {
                Tracked::constructor_1(__tmp_60.as_pointer(), 1);
                __tmp_60_dtor = Some(std::mem::DropGuard::new(__tmp_60.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_59_dtor = Some(std::mem::DropGuard::new(__tmp_59.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_59.as_pointer())
        })
    };
    let mut seen: i32 = ({ count_4() });
    assert!((id == 1) && (seen == 1));
}
pub fn test_35() {
    ({ reset_3() });
    if {
        let __tmp_61: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_62: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_62_dtor = None;
        let mut __tmp_61_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_62.as_pointer(), 1);
                __tmp_62_dtor = Some(std::mem::DropGuard::new(__tmp_62.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_61_dtor = Some(std::mem::DropGuard::new(__tmp_61.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_61.as_pointer())
        }) == 1)
    } {
        assert!((({ count_4() }) == 1));
    } else {
        assert!(false);
    }
}
pub fn test_36() {
    ({ reset_3() });
    {
        let mut i: i32 = {
            let __tmp_63: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_64: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_64_dtor = None;
            let mut __tmp_63_dtor = None;
            ({
                {
                    Tracked::constructor_1(__tmp_64.as_pointer(), 0);
                    __tmp_64_dtor = Some(std::mem::DropGuard::new(__tmp_64.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_63_dtor = Some(std::mem::DropGuard::new(__tmp_63.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_63.as_pointer())
            })
        };
        'loop_: while {
            let __tmp_65: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_66: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_66_dtor = None;
            let mut __tmp_65_dtor = None;
            (i < ({
                {
                    Tracked::constructor_1(__tmp_66.as_pointer(), 2);
                    __tmp_66_dtor = Some(std::mem::DropGuard::new(__tmp_66.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_65_dtor = Some(std::mem::DropGuard::new(__tmp_65.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_65.as_pointer())
            }))
        } {
            'for_body: {
                assert!((({ count_4() }) == ((2 * i) + 2)));
            }
            {
                let __tmp_67: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let __tmp_68: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let mut __tmp_68_dtor = None;
                let mut __tmp_67_dtor = None;
                i += ({
                    {
                        Tracked::constructor_1(__tmp_68.as_pointer(), 1);
                        __tmp_68_dtor = Some(std::mem::DropGuard::new(__tmp_68.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_67_dtor = Some(std::mem::DropGuard::new(__tmp_67.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    id_of_11(__tmp_67.as_pointer())
                })
            };
        }
    }
    assert!((({ count_4() }) == 6));
}
pub fn alive_in_return_37() -> bool {
    return {
        let __tmp_69: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_70: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_70_dtor = None;
        let mut __tmp_69_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_70.as_pointer(), 1);
                __tmp_70_dtor = Some(std::mem::DropGuard::new(__tmp_70.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_69_dtor = Some(std::mem::DropGuard::new(__tmp_69.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_69.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    };
}
pub fn test_38() {
    ({ reset_3() });
    assert!(({ alive_in_return_37() }));
    assert!((({ count_4() }) == 1));
}
pub fn seen_by_39(tracked: Ptr<Tracked>) -> i32 {
    return ({ count_4() });
}
pub fn test_40() {
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_71: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_72: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_72_dtor = None;
        let mut __tmp_71_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_72.as_pointer(), 1);
                __tmp_72_dtor = Some(std::mem::DropGuard::new(__tmp_72.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_71_dtor = Some(std::mem::DropGuard::new(__tmp_71.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            seen_by_39(__tmp_71.as_pointer())
        }) == 0)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!((({ count_4() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct p4_mem_initializer_Wrapper {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub seen: i32,
}
impl p4_mem_initializer_Wrapper {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_mem_initializer_Wrapper {
    fn default() -> Self {
        {
            p4_mem_initializer_Wrapper {
                id: {
                    let __tmp_73: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let __tmp_74: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let mut __tmp_74_dtor = None;
                    let mut __tmp_73_dtor = None;
                    ({
                        {
                            Tracked::constructor_1(__tmp_74.as_pointer(), 1);
                            __tmp_74_dtor =
                                Some(std::mem::DropGuard::new(__tmp_74.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_73_dtor = Some(std::mem::DropGuard::new(__tmp_73.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        id_of_11(__tmp_73.as_pointer())
                    })
                },
                seen: ({ count_4() }),
            }
        }
    }
}
pub fn test_41() {
    ({ reset_3() });
    let mut wrapper: p4_mem_initializer_Wrapper = <p4_mem_initializer_Wrapper>::default();
    assert!((wrapper.id == 1) && (wrapper.seen == 1));
}
pub fn test_42() {
    ({ reset_3() });
    switch!(match {
        let __tmp_75: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_76: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_76_dtor = None;
        let mut __tmp_75_dtor = None;
        ({
            {
                Tracked::constructor_1(__tmp_76.as_pointer(), 1);
                __tmp_76_dtor = Some(std::mem::DropGuard::new(__tmp_76.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_75_dtor = Some(std::mem::DropGuard::new(__tmp_75.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_75.as_pointer())
        })
    } {
        __v if __v == 1 => {
            assert!((({ count_4() }) == 1));
            break;
        }
        _ => {
            assert!(false);
        }
    });
    {
        let mut id: i32 = {
            let __tmp_77: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_78: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_78_dtor = None;
            let mut __tmp_77_dtor = None;
            ({
                {
                    Tracked::constructor_1(__tmp_78.as_pointer(), 2);
                    __tmp_78_dtor = Some(std::mem::DropGuard::new(__tmp_78.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_77_dtor = Some(std::mem::DropGuard::new(__tmp_77.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_77.as_pointer())
            })
        };
        if (id != 0) {
            assert!((id == 2) && (({ count_4() }) == 2));
        }
    }
    {
        let mut id: i32 = {
            let __tmp_79: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_80: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_80_dtor = None;
            let mut __tmp_79_dtor = None;
            ({
                {
                    Tracked::constructor_1(__tmp_80.as_pointer(), 3);
                    __tmp_80_dtor = Some(std::mem::DropGuard::new(__tmp_80.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_79_dtor = Some(std::mem::DropGuard::new(__tmp_79.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_79.as_pointer())
            })
        };
        if (id == 3) {
            assert!((({ count_4() }) == 3));
        }
    }
    let mut iterations: i32 = 0;
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            let __tmp_81: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_82: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_82_dtor = None;
            let mut __tmp_81_dtor = None;
            (({
                {
                    Tracked::constructor_1(__tmp_82.as_pointer(), iterations);
                    __tmp_82_dtor = Some(std::mem::DropGuard::new(__tmp_82.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_81_dtor = Some(std::mem::DropGuard::new(__tmp_81.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_81.as_pointer())
            }) < 2)
        })
    {
        __do_while = false;
        iterations.prefix_inc();
    }
    assert!((iterations == 2) && (({ count_4() }) == 5));
}
pub fn test_43() {
    let mut round: i32 = 0_i32;
    goto_block!({
        '__entry: {
            ({ reset_3() });
            round = 0;
        }
        'again: {
            let mut alive: bool = {
                let __tmp_83: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let __tmp_84: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let mut __tmp_84_dtor = None;
                let mut __tmp_83_dtor = None;
                (({
                    {
                        Tracked::constructor_1(__tmp_84.as_pointer(), round);
                        __tmp_84_dtor = Some(std::mem::DropGuard::new(__tmp_84.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_83_dtor = Some(std::mem::DropGuard::new(__tmp_83.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    id_of_11(__tmp_83.as_pointer())
                }) == round)
                    && (({ count_4() }) == round)
            };
            assert!(alive);
            if ((*round.prefix_inc()) < 2) {
                goto!('again);
            }
            assert!((({ count_4() }) == 2));
        }
    });
}
pub fn test_44() {
    ({ reset_3() });
    let mut values: [i32; 2] = {
        let __tmp_85: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_86: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_86_dtor = None;
        let mut __tmp_85_dtor = None;
        [
            ({
                {
                    Tracked::constructor_1(__tmp_86.as_pointer(), 1);
                    __tmp_86_dtor = Some(std::mem::DropGuard::new(__tmp_86.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_85_dtor = Some(std::mem::DropGuard::new(__tmp_85.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_85.as_pointer())
            }),
            ({ count_4() }),
        ]
    };
    assert!(((values[(0) as usize] == 1) && (values[(1) as usize] == 0)) && (({ count_4() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct p4_default_member_initializer_of_constructor_Defaults {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub seen: i32,
}
impl p4_default_member_initializer_of_constructor_Defaults {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_default_member_initializer_of_constructor_Defaults {
    fn default() -> Self {
        {
            p4_default_member_initializer_of_constructor_Defaults {
                id: {
                    let __tmp_87: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let __tmp_88: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let mut __tmp_88_dtor = None;
                    let mut __tmp_87_dtor = None;
                    ({
                        {
                            Tracked::constructor_1(__tmp_88.as_pointer(), 1);
                            __tmp_88_dtor =
                                Some(std::mem::DropGuard::new(__tmp_88.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_87_dtor = Some(std::mem::DropGuard::new(__tmp_87.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        id_of_11(__tmp_87.as_pointer())
                    })
                },
                seen: ({ count_4() }),
            }
        }
    }
}
pub fn test_45() {
    ({ reset_3() });
    let mut defaults: p4_default_member_initializer_of_constructor_Defaults =
        <p4_default_member_initializer_of_constructor_Defaults>::default();
    assert!(((defaults.id == 1) && (defaults.seen == 1)) && (({ count_4() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct p4_array_initializer_default_arguments_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p4_array_initializer_default_arguments_Element {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_pointer();
        field!(this, seen).write(({ count_4() }));
    }
}
impl Constructor<()> for p4_array_initializer_default_arguments_Element {
    fn constructor(this: Ptr<Self>, _: ()) {
        {
            let __tmp_89: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_90: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_90_dtor = None;
            let mut __tmp_89_dtor = None;
            p4_array_initializer_default_arguments_Element::constructor_1(
                this.clone(),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_90.as_pointer(), 1);
                        __tmp_90_dtor = Some(std::mem::DropGuard::new(__tmp_90.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_89_dtor = Some(std::mem::DropGuard::new(__tmp_89.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_89.as_pointer()
                }),
            )
        };
    }
}
pub fn test_46() {
    ({ reset_3() });
    let elements: Value<Box<[p4_array_initializer_default_arguments_Element]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        let __tmp_91: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_92: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_92_dtor = None;
        let mut __tmp_91_dtor = None;
        let __tmp_93: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_94: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_94_dtor = None;
        let mut __tmp_93_dtor = None;
        {
            p4_array_initializer_default_arguments_Element::constructor_1(
                elements.as_pointer().decay().offset(0),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_92.as_pointer(), 1);
                        __tmp_92_dtor = Some(std::mem::DropGuard::new(__tmp_92.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_91_dtor = Some(std::mem::DropGuard::new(__tmp_91.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_91.as_pointer()
                }),
            );
            p4_array_initializer_default_arguments_Element::constructor_1(
                elements.as_pointer().decay().offset(1),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_94.as_pointer(), 1);
                        __tmp_94_dtor = Some(std::mem::DropGuard::new(__tmp_94.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_93_dtor = Some(std::mem::DropGuard::new(__tmp_93.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_93.as_pointer()
                }),
            );
        }
    };
    assert!(
        (({ (*elements.borrow())[(0) as usize].seen } == 0)
            && ({ (*elements.borrow())[(1) as usize].seen } == 0))
            && (({ count_4() }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
#[byte_size(8)]
pub struct p4_constructor_argument_Wrapper {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub seen: i32,
}
impl p4_constructor_argument_Wrapper {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_pointer();
        field!(this, id).write(tracked.with(|__s| __s.id));
        field!(this, seen).write(({ count_4() }));
    }
}
pub fn test_47() {
    ({ reset_3() });
    object!(direct, p4_constructor_argument_Wrapper, |direct| {
        let __tmp_95: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_96: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_96_dtor = None;
        let mut __tmp_95_dtor = None;
        p4_constructor_argument_Wrapper::constructor_1(
            direct.clone(),
            LvalueRef::bind({
                {
                    Tracked::constructor_1(__tmp_96.as_pointer(), 1);
                    __tmp_96_dtor = Some(std::mem::DropGuard::new(__tmp_96.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_95_dtor = Some(std::mem::DropGuard::new(__tmp_95.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_95.as_pointer()
            }),
        )
    });
    assert!(
        (({ (*direct.borrow()).id } == 1) && ({ (*direct.borrow()).seen } == 0))
            && (({ count_4() }) == 1)
    );
    object!(copied, p4_constructor_argument_Wrapper, |copied| {
        let __tmp_97: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_98: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_98_dtor = None;
        let mut __tmp_97_dtor = None;
        p4_constructor_argument_Wrapper::constructor_1(
            copied.clone(),
            LvalueRef::bind({
                {
                    Tracked::constructor_1(__tmp_98.as_pointer(), 2);
                    __tmp_98_dtor = Some(std::mem::DropGuard::new(__tmp_98.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_97_dtor = Some(std::mem::DropGuard::new(__tmp_97.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_97.as_pointer()
            }),
        )
    });
    assert!(
        (({ (*copied.borrow()).id } == 2) && ({ (*copied.borrow()).seen } == 1))
            && (({ count_4() }) == 2)
    );
}
pub fn test_48() {
    ({ reset_3() });
    let run: Value<FnPtr<fn() -> bool>> =
        Rc::new(RefCell::new(FnPtr::<fn() -> bool>::new(|| -> bool {
            {
                return {
                    let __tmp_99: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let __tmp_100: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let mut __tmp_100_dtor = None;
                    let mut __tmp_99_dtor = None;
                    (({
                        {
                            Tracked::constructor_1(__tmp_100.as_pointer(), 1);
                            __tmp_100_dtor =
                                Some(std::mem::DropGuard::new(__tmp_100.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_99_dtor = Some(std::mem::DropGuard::new(__tmp_99.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        id_of_11(__tmp_99.as_pointer())
                    }) == 1)
                        && (({ count_4() }) == 0)
                };
            }
        })));
    let mut inner: bool = ({ (*run.borrow()).call() }) && (({ count_4() }) == 1);
    assert!(inner);
}
pub fn test_49() {
    ({ reset_3() });
    let id: Value<FnPtr<fn(Ptr<Tracked>) -> i32>> =
        Rc::new(RefCell::new(FnPtr::<fn(Ptr<Tracked>) -> i32>::new(
            |tracked: Ptr<Tracked>| -> i32 {
                {
                    return tracked.with(|__s| __s.id);
                }
            },
        )));
    let mut alive: bool = {
        let __tmp_101: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_102: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_102_dtor = None;
        let mut __tmp_101_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_102.as_pointer(), 1);
                __tmp_102_dtor = Some(std::mem::DropGuard::new(__tmp_102.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_101_dtor = Some(std::mem::DropGuard::new(__tmp_101.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            (*id.borrow()).call(__tmp_101.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!((({ count_4() }) == 1));
}
pub fn test_50() {
    ({ reset_3() });
    let mut sum: i32 = {
        let __tmp_103: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_104: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_104_dtor = None;
        let mut __tmp_103_dtor = None;
        let __tmp_105: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_106: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_106_dtor = None;
        let mut __tmp_105_dtor = None;
        ({
            {
                Tracked::constructor_1(__tmp_104.as_pointer(), 1);
                __tmp_104_dtor = Some(std::mem::DropGuard::new(__tmp_104.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_103_dtor = Some(std::mem::DropGuard::new(__tmp_103.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            {
                Tracked::constructor_1(__tmp_106.as_pointer(), 2);
                __tmp_106_dtor = Some(std::mem::DropGuard::new(__tmp_106.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_105_dtor = Some(std::mem::DropGuard::new(__tmp_105.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            operator_add_6(__tmp_103.as_pointer(), __tmp_105.as_pointer())
        })
    };
    assert!((sum == 3) && (({ count_4() }) == 2));
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_108: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_109: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_109_dtor = None;
        let mut __tmp_108_dtor = None;
        let __tmp_111: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_112: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_112_dtor = None;
        let mut __tmp_111_dtor = None;
        (match (
            {
                {
                    Tracked::constructor_1(__tmp_109.as_pointer(), 1);
                    __tmp_109_dtor = Some(std::mem::DropGuard::new(__tmp_109.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_108_dtor = Some(std::mem::DropGuard::new(__tmp_108.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_108.as_pointer()
            },
            {
                {
                    Tracked::constructor_1(__tmp_112.as_pointer(), 2);
                    __tmp_112_dtor = Some(std::mem::DropGuard::new(__tmp_112.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_111_dtor = Some(std::mem::DropGuard::new(__tmp_111.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_111.as_pointer()
            },
        ) {
            (__tmp_107, __tmp_110) => {
                if LessThanComparable::is_less(
                    (__tmp_107).clone().clone().bind_lvalue_const(),
                    (__tmp_110).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_110).clone()
                } else {
                    (__tmp_107).clone()
                }
            }
        }
        .with(|__s| __s.id)
            == 2)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!((({ count_4() }) == 2));
    ({ reset_3() });
    {
        object!(values, CxxVector<Tracked>, |values| {
            DefaultConstructible::default_constructor((values.clone()))
        });
        CxxVector::reserve((values.as_pointer()).bind_lvalue(), 1_usize);
        {
            let __tmp_113: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_114: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_114_dtor = None;
            let mut __tmp_113_dtor = None;
            CxxVector::push_back_rvalue(
                (values.as_pointer()).bind_lvalue(),
                ({
                    {
                        Tracked::constructor_1(__tmp_114.as_pointer(), 3);
                        __tmp_114_dtor = Some(std::mem::DropGuard::new(__tmp_114.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_113_dtor = Some(std::mem::DropGuard::new(__tmp_113.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_113.as_pointer()
                })
                .bind_rvalue(),
            )
        };
        assert!(
            (({ count_4() }) == 1)
                && (CxxVector::element((values.as_pointer()).bind_lvalue(), 0_usize)
                    .with(|__s| __s.id)
                    == 3)
        );
        object!(numbers, CxxVector<i32>, |numbers| {
            DefaultConstructible::default_constructor((numbers.clone()))
        });
        {
            let mut __tmp_115: Value<i32>;
            CxxVector::push_back_rvalue(
                (numbers.as_pointer()).bind_lvalue(),
                ({
                    __tmp_115 = Rc::new(RefCell::new(5));
                    __tmp_115.as_pointer()
                })
                .bind_rvalue(),
            )
        };
        assert!(((CxxVector::element((numbers.as_pointer()).bind_lvalue(), 0_usize).read()) == 5));
    }
    assert!((({ count_4() }) == 2));
}
pub fn test_51(mut flag: bool) {
    ({ reset_3() });
    let mut late: bool = {
        let __tmp_116: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_117: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_117_dtor = None;
        let mut __tmp_116_dtor = None;
        ((constructions_2.with(|rc| *rc.borrow()) == 0)
            && (({
                {
                    Tracked::constructor_1(__tmp_117.as_pointer(), 1);
                    __tmp_117_dtor = Some(std::mem::DropGuard::new(__tmp_117.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_116_dtor = Some(std::mem::DropGuard::new(__tmp_116.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_116.as_pointer())
            }) == 1))
            && (constructions_2.with(|rc| *rc.borrow()) == 1)
    };
    assert!(late);
    let mut seen: i32 = {
        let __tmp_118: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_119: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_119_dtor = None;
        let mut __tmp_118_dtor = None;
        if flag {
            ({
                {
                    Tracked::constructor_1(__tmp_119.as_pointer(), 2);
                    __tmp_119_dtor = Some(std::mem::DropGuard::new(__tmp_119.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_118_dtor = Some(std::mem::DropGuard::new(__tmp_118.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                id_of_11(__tmp_118.as_pointer())
            })
        } else {
            constructions_2.with(|rc| *rc.borrow())
        }
    };
    assert!(
        ((seen == 1) && (constructions_2.with(|rc| *rc.borrow()) == 1)) && (({ count_4() }) == 1)
    );
}
pub fn test_52(mut flag: bool) {
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_120: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_121: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_121_dtor = None;
        let __tmp_122: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_122_dtor = None;
        let mut __tmp_120_dtor = None;
        {
            if flag {
                {
                    ({ make_7(__tmp_121.as_pointer(), 1) });
                    __tmp_121_dtor = Some(std::mem::DropGuard::new(__tmp_121.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
            } else {
                {
                    ({ make_7(__tmp_122.as_pointer(), 2) });
                    __tmp_122_dtor = Some(std::mem::DropGuard::new(__tmp_122.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
            };
            __tmp_120_dtor = Some(std::mem::DropGuard::new(__tmp_120.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_120.as_pointer()
        }
        .with(|__s| __s.id)
    };
    assert!(
        ((id == 1) && (({ count_4() }) == 1))
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    let mut plain: i32 = {
        let __tmp_123: Value<Plain> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_124: Value<Plain> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_124_dtor = None;
        let mut __tmp_123_dtor = None;
        {
            if flag {
                {
                    ({ make_plain_8(__tmp_124.as_pointer(), 3) });
                    __tmp_124_dtor = Some(std::mem::DropGuard::new(__tmp_124.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
            } else {
                (__tmp_123.as_pointer()).write(Plain { id: 4 });
            };
            __tmp_123_dtor = Some(std::mem::DropGuard::new(__tmp_123.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_123.as_pointer()
        }
        .with(|__s| __s.id)
    };
    assert!(
        ((plain == 3) && (({ count_4() }) == 2))
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p4_member_function_and_pointer_arguments_Receiver {}
impl p4_member_function_and_pointer_arguments_Receiver {
    pub fn id_of(this: Ptr<Self>, tracked: Ptr<Tracked>) -> i32 {
        return tracked.with(|__s| __s.id);
    }
}
pub fn test_53() {
    ({ reset_3() });
    let receiver: Value<p4_member_function_and_pointer_arguments_Receiver> = Rc::new(RefCell::new(
        <p4_member_function_and_pointer_arguments_Receiver>::default(),
    ));
    let mut alive: bool = {
        let __tmp_125: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_126: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_126_dtor = None;
        let mut __tmp_125_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_126.as_pointer(), 1);
                __tmp_126_dtor = Some(std::mem::DropGuard::new(__tmp_126.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_125_dtor = Some(std::mem::DropGuard::new(__tmp_125.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            p4_member_function_and_pointer_arguments_Receiver::id_of(
                receiver.as_pointer(),
                __tmp_125.as_pointer(),
            )
        }) == 1)
            && (({ count_4() }) == 0)
    };
    assert!((alive) && (({ count_4() }) == 1));
    let mut pointer: FnPtr<fn(Ptr<Tracked>) -> i32> =
        FnPtr::<fn(Ptr<Tracked>) -> i32>::new(id_of_11);
    {
        let __tmp_127: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_128: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_128_dtor = None;
        let mut __tmp_127_dtor = None;
        alive = (({
            {
                Tracked::constructor_1(__tmp_128.as_pointer(), 2);
                __tmp_128_dtor = Some(std::mem::DropGuard::new(__tmp_128.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_127_dtor = Some(std::mem::DropGuard::new(__tmp_127.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            pointer.call(__tmp_127.as_pointer())
        }) == 2)
            && (({ count_4() }) == 1)
    };
    assert!((alive) && (({ count_4() }) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct p4_new_expression_argument_Wrapper {
    #[offset(0)]
    pub seen: i32,
}
impl p4_new_expression_argument_Wrapper {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_pointer();
        field!(this, seen).write(({ count_4() }));
    }
}
pub fn test_54() {
    ({ reset_3() });
    let mut wrapper: Ptr<p4_new_expression_argument_Wrapper> = {
        let __p = Ptr::alloc(<p4_new_expression_argument_Wrapper>::zero_init());
        {
            let __tmp_129: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_130: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_130_dtor = None;
            let mut __tmp_129_dtor = None;
            p4_new_expression_argument_Wrapper::constructor_1(
                __p.clone(),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_130.as_pointer(), 1);
                        __tmp_130_dtor = Some(std::mem::DropGuard::new(__tmp_130.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_129_dtor = Some(std::mem::DropGuard::new(__tmp_129.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_129.as_pointer()
                }),
            )
        };
        __p
    };
    assert!((wrapper.with(|__s| __s.seen) == 0) && (({ count_4() }) == 1));
    wrapper.delete();
}
pub fn once_55() -> bool {
    return alive_56.with(|rc| *rc.borrow());
}
pub fn test_57() {
    ({ reset_3() });
    assert!(({ once_55() }) && (({ count_4() }) == 1));
    assert!(
        (({ once_55() }) && (({ count_4() }) == 1))
            && (constructions_2.with(|rc| *rc.borrow()) == 1)
    );
}
thread_local!(
    static alive_56: Value<bool> = Rc::new(RefCell::new({
        let __tmp_131: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_132: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_132_dtor = None;
        let mut __tmp_131_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_132.as_pointer(), 1);
                __tmp_132_dtor = Some(std::mem::DropGuard::new(__tmp_132.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_131_dtor = Some(std::mem::DropGuard::new(__tmp_131.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_131.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    }));
);
thread_local!(
    pub static alive_58: Value<bool> = Rc::new(RefCell::new({
        let __tmp_133: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_134: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_134_dtor = None;
        let mut __tmp_133_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_134.as_pointer(), 1);
                __tmp_134_dtor = Some(std::mem::DropGuard::new(__tmp_134.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_133_dtor = Some(std::mem::DropGuard::new(__tmp_133.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_133.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    }));
);
thread_local!(
    pub static seen_59: Value<i32> = Rc::new(RefCell::new(({ count_4() })));
);
pub fn test_60() {
    assert!((alive_58.with(|rc| *rc.borrow())) && (seen_59.with(|rc| *rc.borrow()) == 1));
}
pub fn test_61() {
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_135: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_136: Value<Source>;
        let mut __tmp_136_dtor = None;
        let mut __tmp_135_dtor = None;
        (({
            ({
                Source::to_Tracked(
                    {
                        __tmp_136 = Rc::new(RefCell::new(Source { id: 1 }));
                        __tmp_136_dtor = Some(std::mem::DropGuard::new(__tmp_136.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        __tmp_136.as_pointer()
                    },
                    __tmp_135.as_pointer(),
                )
            });
            __tmp_135_dtor = Some(std::mem::DropGuard::new(__tmp_135.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_135.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    };
    assert!((alive) && (({ count_4() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == -1_i32)
    );
    {
        let __tmp_137: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_137_dtor = None;
        alive = (({
            Tracked::constructor_1(__tmp_137.as_pointer(), 2);
            __tmp_137_dtor = Some(std::mem::DropGuard::new(__tmp_137.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_137.as_pointer())
        }) == 2)
            && (({ count_4() }) == 2)
    };
    assert!(
        ((alive) && (({ count_4() }) == 3))
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
}
pub fn test_62() {
    ({ reset_3() });
    object!(target, Tracked::constructor_1(0));
    {
        let __tmp_138: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_138_dtor = None;
        ({
            ({ make_7(__tmp_138.as_pointer(), 1) });
            __tmp_138_dtor = Some(std::mem::DropGuard::new(__tmp_138.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            assign!(target = __tmp_138)
        })
    };
    assert!(
        (({ (*target.borrow()).id } == 1) && (({ count_4() }) == 1))
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
    {
        let __tmp_139: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_139_dtor = None;
        ({
            Tracked::constructor_1(__tmp_139.as_pointer(), 2);
            __tmp_139_dtor = Some(std::mem::DropGuard::new(__tmp_139.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            assign!(target = __tmp_139)
        })
    };
    assert!(
        (({ (*target.borrow()).id } == 2) && (({ count_4() }) == 2))
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct p4_return_order_Snapshot {
    #[offset(0)]
    pub seen: i32,
}
impl p4_return_order_Snapshot {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_pointer();
        field!(this, seen).write(({ count_4() }));
    }
}
pub fn build_63() -> p4_return_order_Snapshot {
    object!(local, Tracked::constructor_1(1));
    return {
        let __tmp_140: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_141: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_141_dtor = None;
        let mut __tmp_140_dtor = None;
        {
            let __v: Value<p4_return_order_Snapshot> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p4_return_order_Snapshot::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_141.as_pointer(), 2);
                        __tmp_141_dtor = Some(std::mem::DropGuard::new(__tmp_141.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_140_dtor = Some(std::mem::DropGuard::new(__tmp_140.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_140.as_pointer()
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn test_64() {
    ({ reset_3() });
    let mut snapshot: p4_return_order_Snapshot = ({ build_63() });
    assert!((snapshot.seen == 0) && (({ count_4() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct p4_contextual_conversion_Truthy {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub tracked: Tracked,
}
impl p4_contextual_conversion_Truthy {
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return (({ count_4() }) == 0);
    }
}
pub fn test_65() {
    ({ reset_3() });
    if {
        let __tmp_142: Value<p4_contextual_conversion_Truthy> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_143: Value<p4_contextual_conversion_Truthy> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_144: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_144_dtor = None;
        let mut __tmp_143_dtor = None;
        let mut __tmp_142_dtor = None;
        ({
            p4_contextual_conversion_Truthy::to_bool({
                {
                    {
                        {
                            Tracked::constructor_1(__tmp_144.as_pointer(), 1);
                            __tmp_144_dtor =
                                Some(std::mem::DropGuard::new(__tmp_144.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                    };
                    __tmp_143_dtor = Some(std::mem::DropGuard::new(__tmp_143.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_142_dtor = Some(std::mem::DropGuard::new(__tmp_142.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_142.as_pointer()
            })
        })
    } {
        assert!((({ count_4() }) == 1));
    } else {
        assert!(false);
    }
}
pub fn test_66() {
    ({ reset_3() });
    let mut id: i32 = ({
        let mut __tmp_145: FnPtr<fn() -> i32>;
        ({
            (*{
                __tmp_145 = lambda!(
                    {
                        let tracked: Value<Tracked> = Rc::new(RefCell::new({
                            let __v: Value<Tracked> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Tracked::constructor_1(__v.as_pointer(), 1);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                    },
                    || -> i32 {
                        return { (*tracked.borrow()).id };
                    }
                );
                &mut __tmp_145
            })
            .call()
        })
    })
    .clone();
    assert!((id == 1) && (({ count_4() }) == 1));
    let mut alive: bool = {
        let mut __tmp_146: FnPtr<fn() -> bool>;
        ({
            (*{
                __tmp_146 = lambda!(
                    {
                        let tracked: Value<Tracked> = Rc::new(RefCell::new({
                            let __v: Value<Tracked> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Tracked::constructor_1(__v.as_pointer(), 2);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                    },
                    || -> bool {
                        return (({ count_4() }) == 1);
                    }
                );
                &mut __tmp_146
            })
            .call()
        }) && (({ count_4() }) == 1)
    };
    assert!(
        ((alive) && (({ count_4() }) == 2))
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct p5_default_argument_of_array_element_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p5_default_argument_of_array_element_Element {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_pointer();
        field!(this, seen).write(({ count_4() }));
    }
}
impl Constructor<()> for p5_default_argument_of_array_element_Element {
    fn constructor(this: Ptr<Self>, _: ()) {
        {
            let __tmp_147: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_148: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_148_dtor = None;
            let mut __tmp_147_dtor = None;
            p5_default_argument_of_array_element_Element::constructor_1(
                this.clone(),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_148.as_pointer(), 1);
                        __tmp_148_dtor = Some(std::mem::DropGuard::new(__tmp_148.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_147_dtor = Some(std::mem::DropGuard::new(__tmp_147.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_147.as_pointer()
                }),
            )
        };
    }
}
pub fn test_67() {
    ({ reset_3() });
    let elements: Value<Box<[p5_default_argument_of_array_element_Element]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        let __tmp_150: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_151: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_151_dtor = None;
        let mut __tmp_150_dtor = None;
        for __tmp_149 in 0..2 {
            p5_default_argument_of_array_element_Element::constructor_1(
                elements.as_pointer().decay().offset(__tmp_149),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_151.as_pointer(), 1);
                        __tmp_151_dtor = Some(std::mem::DropGuard::new(__tmp_151.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_150_dtor = Some(std::mem::DropGuard::new(__tmp_150.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_150.as_pointer()
                }),
            );
        }
    };
    assert!(
        (({ (*elements.borrow())[(0) as usize].seen } == 0)
            && ({ (*elements.borrow())[(1) as usize].seen } == 1))
            && (({ count_4() }) == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct p5_default_argument_of_new_array_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p5_default_argument_of_new_array_Element {
    pub fn constructor_1(this: Ptr<Self>, tracked: LvalueRef<Const<Tracked>>) {
        let tracked = tracked.as_pointer();
        field!(this, seen).write(({ count_4() }));
    }
}
impl Constructor<()> for p5_default_argument_of_new_array_Element {
    fn constructor(this: Ptr<Self>, _: ()) {
        {
            let __tmp_152: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_153: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_153_dtor = None;
            let mut __tmp_152_dtor = None;
            p5_default_argument_of_new_array_Element::constructor_1(
                this.clone(),
                LvalueRef::bind({
                    {
                        Tracked::constructor_1(__tmp_153.as_pointer(), 1);
                        __tmp_153_dtor = Some(std::mem::DropGuard::new(__tmp_153.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_152_dtor = Some(std::mem::DropGuard::new(__tmp_152.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_152.as_pointer()
                }),
            )
        };
    }
}
pub fn test_68() {
    ({ reset_3() });
    let mut elements: Ptr<p5_default_argument_of_new_array_Element> = {
        let __n = (2_usize) as usize;
        let __p = Ptr::alloc_array(
            (0..__n)
                .map(|_| <p5_default_argument_of_new_array_Element>::zero_init())
                .collect::<Box<[p5_default_argument_of_new_array_Element]>>(),
        );
        for __i in 0..__n {
            {
                let __tmp_154: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let __tmp_155: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let mut __tmp_155_dtor = None;
                let mut __tmp_154_dtor = None;
                p5_default_argument_of_new_array_Element::constructor_1(
                    __p.offset(__i),
                    LvalueRef::bind({
                        {
                            Tracked::constructor_1(__tmp_155.as_pointer(), 1);
                            __tmp_155_dtor =
                                Some(std::mem::DropGuard::new(__tmp_155.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_154_dtor = Some(std::mem::DropGuard::new(__tmp_154.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        __tmp_154.as_pointer()
                    }),
                )
            };
        }
        __p
    };
    assert!(
        ((elem!(elements, 0).with(|__s| __s.seen) == 0)
            && (elem!(elements, 1).with(|__s| __s.seen) == 1))
            && (({ count_4() }) == 2)
    );
    elements.delete();
}
pub fn test_69() {
    ({ reset_3() });
    {
        let __tmp_156: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_156_dtor = None;
        let bound: Ptr<Tracked> = {
            let __tmp_157: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_157_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_157.as_pointer(), 1);
                    __tmp_157_dtor = Some(std::mem::DropGuard::new(__tmp_157.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_156_dtor = Some(std::mem::DropGuard::new(__tmp_156.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_156.as_pointer()
            }
        };
        assert!((({ count_4() }) == 0) && (bound.with(|__s| __s.id) == 1));
    }
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_70() {
    ({ reset_3() });
    {
        let __tmp_158: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_158_dtor = None;
        let constant: Ptr<Tracked> = {
            let __tmp_159: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_159_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_159.as_pointer(), 1);
                    __tmp_159_dtor = Some(std::mem::DropGuard::new(__tmp_159.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_158_dtor = Some(std::mem::DropGuard::new(__tmp_158.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_158.as_pointer()
            }
        };
        let __tmp_160: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_160_dtor = None;
        let dynamic: Ptr<Tracked> = {
            let __tmp_161: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_161_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_161.as_pointer(), 2);
                    __tmp_161_dtor = Some(std::mem::DropGuard::new(__tmp_161.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_160_dtor = Some(std::mem::DropGuard::new(__tmp_160.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_160.as_pointer()
            }
        };
        let __tmp_162: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_162_dtor = None;
        let reinterpreted: Ptr<Tracked> = {
            let __tmp_163: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_163_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_163.as_pointer(), 3);
                    __tmp_163_dtor = Some(std::mem::DropGuard::new(__tmp_163.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_162_dtor = Some(std::mem::DropGuard::new(__tmp_162.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_162.as_pointer()
            }
        };
        let __tmp_164: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_164_dtor = None;
        let explicit_conversion: Ptr<Tracked> = {
            let __tmp_165: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_165_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_165.as_pointer(), 4);
                    __tmp_165_dtor = Some(std::mem::DropGuard::new(__tmp_165.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_164_dtor = Some(std::mem::DropGuard::new(__tmp_164.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_164.as_pointer()
            }
        };
        assert!((({ count_4() }) == 0));
        assert!((constant.with(|__s| __s.id) == 1) && (dynamic.with(|__s| __s.id) == 2));
        assert!(
            (reinterpreted.with(|__s| __s.id) == 3)
                && (explicit_conversion.with(|__s| __s.id) == 4)
        );
    }
    assert!((({ count_4() }) == 4));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
    assert!(
        (({
            let __idx0 = (2) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (3) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_71() {
    ({ reset_3() });
    {
        let list: Value<CxxInitializerList<Tracked>> = Rc::new(RefCell::new({
            let __tmp_166: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_166_dtor = None;
            let __tmp_167: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_167_dtor = None;
            CxxInitializerList::new({
                let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                ));
                {
                    {
                        Tracked::constructor_1(__tmp_166.as_pointer(), 1);
                        __tmp_166_dtor = Some(std::mem::DropGuard::new(__tmp_166.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    {
                        Tracked::constructor_1(__tmp_167.as_pointer(), 2);
                        __tmp_167_dtor = Some(std::mem::DropGuard::new(__tmp_167.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                };
                *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                    .ok()
                    .unwrap()
            })
        }));
        assert!(
            (({ count_4() }) == 0)
                && (CxxInitializerList::size((list.as_pointer()).bind_lvalue_const()) == 2_usize)
        );
    }
    assert!(
        ((({ count_4() }) == 2)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_72() {
    ({ reset_3() });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let __tmp_168: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let mut __tmp_168_dtor = None;
                let bound: Ptr<Tracked> = {
                    let __tmp_169: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let mut __tmp_169_dtor = None;
                    {
                        {
                            Tracked::constructor_1(__tmp_169.as_pointer(), i);
                            __tmp_169_dtor =
                                Some(std::mem::DropGuard::new(__tmp_169.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_168_dtor = Some(std::mem::DropGuard::new(__tmp_168.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        __tmp_168.as_pointer()
                    }
                };
                assert!((({ count_4() }) == i) && ({ bound.with(|__s| __s.id) } == { i }));
            }
            i.prefix_inc();
        }
    }
    assert!((({ count_4() }) == 2));
}
pub fn leave_early_73() -> i32 {
    let __tmp_170: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    let mut __tmp_170_dtor = None;
    let bound: Ptr<Tracked> = {
        let __tmp_171: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_171_dtor = None;
        {
            {
                Tracked::constructor_1(__tmp_171.as_pointer(), 2);
                __tmp_171_dtor = Some(std::mem::DropGuard::new(__tmp_171.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_170_dtor = Some(std::mem::DropGuard::new(__tmp_170.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_170.as_pointer()
        }
    };
    if (bound.with(|__s| __s.id) == 2) {
        return ({ count_4() });
    }
    return -1_i32;
}
pub fn test_74() {
    goto_block!({
        '__entry: {
            ({ reset_3() });
            'loop_: while true {
                let __tmp_172: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let mut __tmp_172_dtor = None;
                let bound: Ptr<Tracked> = {
                    let __tmp_173: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let mut __tmp_173_dtor = None;
                    {
                        {
                            Tracked::constructor_1(__tmp_173.as_pointer(), 1);
                            __tmp_173_dtor =
                                Some(std::mem::DropGuard::new(__tmp_173.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_172_dtor = Some(std::mem::DropGuard::new(__tmp_172.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        __tmp_172.as_pointer()
                    }
                };
                if (bound.with(|__s| __s.id) == 1) {
                    break;
                };
            }
            assert!((({ count_4() }) == 1));
            assert!((({ leave_early_73() }) == 1) && (({ count_4() }) == 2));
            {
                let __tmp_174: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let mut __tmp_174_dtor = None;
                let bound: Ptr<Tracked> = {
                    let __tmp_175: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    let mut __tmp_175_dtor = None;
                    {
                        {
                            Tracked::constructor_1(__tmp_175.as_pointer(), 3);
                            __tmp_175_dtor =
                                Some(std::mem::DropGuard::new(__tmp_175.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_174_dtor = Some(std::mem::DropGuard::new(__tmp_174.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        __tmp_174.as_pointer()
                    }
                };
                if (bound.with(|__s| __s.id) == 3) {
                    goto!('out);
                }
            }
        }
        'out: {
            assert!(
                (({ count_4() }) == 3)
                    && (({
                        let __idx0 = (2) as usize;
                        destroyed_0.with(|rc| rc.borrow()[__idx0])
                    }) == 3)
            );
        }
    });
}
pub fn test_75() {
    ({ reset_3() });
    {
        let __tmp_176: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_176_dtor = None;
        let bound: Ptr<Tracked> = {
            let __tmp_177: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_177_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_177.as_pointer(), 1);
                    __tmp_177_dtor = Some(std::mem::DropGuard::new(__tmp_177.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_176_dtor = Some(std::mem::DropGuard::new(__tmp_176.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_176.as_pointer()
            }
        };
        if (bound.with(|__s| __s.id) == 1) {
            assert!((({ count_4() }) == 0));
        }
    }
    assert!((({ count_4() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p6_1_converted_initializer_Bits {
    #[offset(0)]
    pub field: i32,
}
pub fn test_76() {
    ({ reset_3() });
    {
        let __tmp_178: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_178_dtor = None;
        let converted: Ptr<Tracked> = {
            let mut __tmp_179: Value<Source>;
            let mut __tmp_179_dtor = None;
            {
                ({
                    Source::to_Tracked(
                        {
                            __tmp_179 = Rc::new(RefCell::new(Source { id: 1 }));
                            __tmp_179_dtor =
                                Some(std::mem::DropGuard::new(__tmp_179.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                            __tmp_179.as_pointer()
                        },
                        __tmp_178.as_pointer(),
                    )
                });
                __tmp_178_dtor = Some(std::mem::DropGuard::new(__tmp_178.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_178.as_pointer()
            }
        };
        assert!(
            ((({ count_4() }) == 1)
                && (({
                    let __idx0 = (0) as usize;
                    destroyed_0.with(|rc| rc.borrow()[__idx0])
                }) == -1_i32))
                && (converted.with(|__s| __s.id) == 1)
        );
        let __tmp_180: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_180_dtor = None;
        let constructed: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_180.as_pointer(), 2);
            __tmp_180_dtor = Some(std::mem::DropGuard::new(__tmp_180.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_180.as_pointer()
        };
        let __tmp_181: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_181_dtor = None;
        let listed: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_181.as_pointer(), 3);
            __tmp_181_dtor = Some(std::mem::DropGuard::new(__tmp_181.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_181.as_pointer()
        };
        let mut __tmp_182: Value<f64>;
        let widened: Ptr<f64> = {
            __tmp_182 = Rc::new(RefCell::new(4_f64));
            __tmp_182.as_pointer()
        };
        let mut narrow: i32 = 5;
        let mut __tmp_183: Value<i64>;
        let copied: Ptr<i64> = {
            __tmp_183 = Rc::new(RefCell::new((narrow as i64)));
            __tmp_183.as_pointer()
        };
        narrow = 6;
        let mut bits: p6_1_converted_initializer_Bits =
            p6_1_converted_initializer_Bits { field: 7 };
        let mut __tmp_184: Value<i32>;
        let field: Ptr<i32> = {
            __tmp_184 = Rc::new(RefCell::new(bits.field));
            __tmp_184.as_pointer()
        };
        bits.field = 1;
        assert!(
            ((({ count_4() }) == 1) && (constructed.with(|__s| __s.id) == 2))
                && (listed.with(|__s| __s.id) == 3)
        );
        assert!(
            (((widened.read()) == 4_f64) && ((copied.read()) == 5_i64)) && ((field.read()) == 7)
        );
    }
    assert!((({ count_4() }) == 4));
    assert!(
        ((({
            let __idx0 = (1) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 3)
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (3) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_77() {
    ({ reset_3() });
    {
        let __tmp_185: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_185_dtor = None;
        let __decomp_78: Ptr<Tracked> = {
            ({ make_7(__tmp_185.as_pointer(), 1) });
            __tmp_185_dtor = Some(std::mem::DropGuard::new(__tmp_185.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            __tmp_185.as_pointer()
        };
        object!(__decomp_79, Tracked, |__decomp_79| {
            let __tmp_186: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_186_dtor = None;
            {
                ({ make_7(__tmp_186.as_pointer(), 2) });
                __tmp_186_dtor = Some(std::mem::DropGuard::new(__tmp_186.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            }
        });
        assert!(
            ((({ count_4() }) == 0) && (__decomp_78.with(|__s| __s.id) == 1))
                && ({ (*__decomp_79.borrow()).id } == 2)
        );
    }
    assert!(
        ((({ count_4() }) == 2)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_80() {
    ({ reset_3() });
    {
        let __tmp_187: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_187_dtor = None;
        let id: Ptr<i32> = {
            let __tmp_188: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_188_dtor = None;
            field_ptr!(
                {
                    {
                        Tracked::constructor_1(__tmp_188.as_pointer(), 1);
                        __tmp_188_dtor = Some(std::mem::DropGuard::new(__tmp_188.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_187_dtor = Some(std::mem::DropGuard::new(__tmp_187.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_187.as_pointer()
                },
                id
            )
        };
        assert!((({ count_4() }) == 0) && ((id.read()) == 1));
    }
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_81(mut flag: bool) {
    ({ reset_3() });
    {
        let __tmp_189: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_189_dtor = None;
        let parenthesized: Ptr<Tracked> = {
            let __tmp_190: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_190_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_190.as_pointer(), 1);
                    __tmp_190_dtor = Some(std::mem::DropGuard::new(__tmp_190.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_189_dtor = Some(std::mem::DropGuard::new(__tmp_189.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_189.as_pointer()
            }
        };
        let __tmp_191: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let mut __tmp_191_dtor = None;
        let element: Ptr<Tracked> = {
            let __tmp_192: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
            ));
            let __tmp_193: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_193_dtor = None;
            let __tmp_194: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_194_dtor = None;
            let mut __tmp_192_dtor = None;
            {
                {
                    {
                        {
                            Tracked::constructor_1(__tmp_193.as_pointer(), 2);
                            __tmp_193_dtor =
                                Some(std::mem::DropGuard::new(__tmp_193.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        {
                            Tracked::constructor_1(__tmp_194.as_pointer(), 3);
                            __tmp_194_dtor =
                                Some(std::mem::DropGuard::new(__tmp_194.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                    };
                    __tmp_192_dtor = Some(std::mem::DropGuard::new(__tmp_192.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_191_dtor = Some(std::mem::DropGuard::new(__tmp_191.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_191.decay()
            }
            .offset((0) as isize)
        };
        let __tmp_195: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_195_dtor = None;
        let member: Ptr<i32> = {
            let __tmp_196: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_196_dtor = None;
            ({
                {
                    Tracked::constructor_1(__tmp_196.as_pointer(), 4);
                    __tmp_196_dtor = Some(std::mem::DropGuard::new(__tmp_196.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_195_dtor = Some(std::mem::DropGuard::new(__tmp_195.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_195.as_pointer()
            })
            .member::<i32>((DataMemberPointer::from_offset(offset_of_field!(Tracked, id) as isize)))
        };
        let __tmp_197: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_197_dtor = None;
        let cast: Ptr<Tracked> = {
            let __tmp_198: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_198_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_198.as_pointer(), 5);
                    __tmp_198_dtor = Some(std::mem::DropGuard::new(__tmp_198.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_197_dtor = Some(std::mem::DropGuard::new(__tmp_197.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_197.as_pointer()
            }
        };
        let __tmp_199: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_199_dtor = None;
        let __tmp_201: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_201_dtor = None;
        let chosen: Ptr<Tracked> = {
            let __tmp_200: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_200_dtor = None;
            let __tmp_202: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_202_dtor = None;
            if flag {
                {
                    {
                        Tracked::constructor_1(__tmp_200.as_pointer(), 6);
                        __tmp_200_dtor = Some(std::mem::DropGuard::new(__tmp_200.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_199_dtor = Some(std::mem::DropGuard::new(__tmp_199.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_199.as_pointer()
                }
            } else {
                {
                    {
                        Tracked::constructor_1(__tmp_202.as_pointer(), 7);
                        __tmp_202_dtor = Some(std::mem::DropGuard::new(__tmp_202.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_201_dtor = Some(std::mem::DropGuard::new(__tmp_201.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_201.as_pointer()
                }
            }
        };
        let __tmp_203: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_203_dtor = None;
        let last: Ptr<Tracked> = {
            let __tmp_204: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_204_dtor = None;
            {
                0;
                {
                    {
                        Tracked::constructor_1(__tmp_204.as_pointer(), 8);
                        __tmp_204_dtor = Some(std::mem::DropGuard::new(__tmp_204.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_203_dtor = Some(std::mem::DropGuard::new(__tmp_203.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_203.as_pointer()
                }
            }
        };
        assert!((({ count_4() }) == 0));
        assert!(
            ((parenthesized.with(|__s| __s.id) == 1) && (element.with(|__s| __s.id) == 2))
                && ((member.read()) == 4)
        );
        assert!(
            ((cast.with(|__s| __s.id) == 5) && (chosen.with(|__s| __s.id) == 6))
                && (last.with(|__s| __s.id) == 8)
        );
    }
    assert!((({ count_4() }) == 7));
    assert!(
        ((({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 8)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 6))
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 5)
    );
    assert!(
        ((({
            let __idx0 = (3) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (4) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 3))
            && (({
                let __idx0 = (5) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
    assert!(
        (({
            let __idx0 = (6) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_recursive_extension_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub tracked: Ptr<Tracked>,
}
pub fn test_82() {
    ({ reset_3() });
    {
        let __tmp_206: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_206_dtor = None;
        let mut __tmp_205: Value<p6_recursive_extension_Holder>;
        let holder: Ptr<p6_recursive_extension_Holder> = {
            let __tmp_207: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_207_dtor = None;
            {
                __tmp_205 = Rc::new(RefCell::new(p6_recursive_extension_Holder {
                    tracked: {
                        {
                            Tracked::constructor_1(__tmp_207.as_pointer(), 1);
                            __tmp_207_dtor =
                                Some(std::mem::DropGuard::new(__tmp_207.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_206_dtor = Some(std::mem::DropGuard::new(__tmp_206.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        __tmp_206.as_pointer()
                    },
                }));
                __tmp_205.as_pointer()
            }
        };
        assert!(
            (({ count_4() }) == 0)
                && (holder.with(|__s| __s.tracked.clone()).with(|__s| __s.id) == 1)
        );
    }
    assert!((({ count_4() }) == 1));
}
pub fn test_83() {
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_208: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_209: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_209_dtor = None;
        let mut __tmp_208_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_209.as_pointer(), 1);
                __tmp_209_dtor = Some(std::mem::DropGuard::new(__tmp_209.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_208_dtor = Some(std::mem::DropGuard::new(__tmp_208.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            identity_12(__tmp_208.as_pointer())
        })
        .with(|__s| __s.id)
            == 1)
            && (({ count_4() }) == 0)
    };
    assert!(alive);
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn take_84(tracked: Ptr<Tracked>) -> i32 {
    return tracked.with(|__s| __s.id);
}
pub fn test_85() {
    ({ reset_3() });
    let mut alive: bool = {
        let __tmp_210: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_211: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_211_dtor = None;
        let mut __tmp_210_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_211.as_pointer(), 1);
                __tmp_211_dtor = Some(std::mem::DropGuard::new(__tmp_211.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_210_dtor = Some(std::mem::DropGuard::new(__tmp_210.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            take_84(__tmp_210.as_pointer())
        }) == 1)
            && (({ count_4() }) == 0)
    };
    assert!((alive) && (({ count_4() }) == 1));
    {
        let __tmp_212: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_213: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_213_dtor = None;
        let mut __tmp_212_dtor = None;
        alive = (({
            take_84({
                {
                    Tracked::constructor_1(__tmp_213.as_pointer(), 2);
                    __tmp_213_dtor = Some(std::mem::DropGuard::new(__tmp_213.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_212_dtor = Some(std::mem::DropGuard::new(__tmp_212.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_212.as_pointer()
            })
        }) == 2)
            && (({ count_4() }) == 1)
    };
    assert!((alive) && (({ count_4() }) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p6_10_parenthesized_aggregate_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub tracked: Ptr<Tracked>,
}
pub fn test_86() {
    ({ reset_3() });
    {
        let mut __tmp_214: Value<p6_10_parenthesized_aggregate_Holder>;
        let holder: Ptr<p6_10_parenthesized_aggregate_Holder> = {
            let __tmp_215: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_216: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_216_dtor = None;
            let mut __tmp_215_dtor = None;
            {
                __tmp_214 = Rc::new(RefCell::new(p6_10_parenthesized_aggregate_Holder {
                    tracked: {
                        {
                            Tracked::constructor_1(__tmp_216.as_pointer(), 1);
                            __tmp_216_dtor =
                                Some(std::mem::DropGuard::new(__tmp_216.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_215_dtor = Some(std::mem::DropGuard::new(__tmp_215.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        __tmp_215.as_pointer()
                    },
                }));
                __tmp_214.as_pointer()
            }
        };
        assert!((({ count_4() }) == 1));
    }
    assert!((({ count_4() }) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct p6_12_new_initializer_Holder {
    #[offset(0)]
    pub id: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub tracked: Ptr<Tracked>,
}
pub fn test_87() {
    ({ reset_3() });
    let mut holder: Ptr<p6_12_new_initializer_Holder> = {
        let __tmp_217: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_218: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_218_dtor = None;
        let mut __tmp_217_dtor = None;
        Ptr::alloc(p6_12_new_initializer_Holder {
            id: 1,
            tracked: {
                {
                    Tracked::constructor_1(__tmp_218.as_pointer(), 2);
                    __tmp_218_dtor = Some(std::mem::DropGuard::new(__tmp_218.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_217_dtor = Some(std::mem::DropGuard::new(__tmp_217.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_217.as_pointer()
            },
        })
    };
    assert!((({ count_4() }) == 1) && (holder.with(|__s| __s.id) == 1));
    holder.delete();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct p7_range_initializer_Holder {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub tracked: Tracked,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub values: Box<[i32]>,
}
impl p7_range_initializer_Holder {
    pub fn self_(this: Ptr<Self>) -> Ptr<p7_range_initializer_Holder> {
        return (this).clone();
    }
}
pub fn test_88() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let __range1: Ptr<i32> = {
        let __tmp_219: Value<p7_range_initializer_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_220: Value<p7_range_initializer_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_221: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_221_dtor = None;
        let mut __tmp_220_dtor = None;
        let mut __tmp_219_dtor = None;
        array_field_ptr!(
            ({
                p7_range_initializer_Holder::self_({
                    {
                        {
                            {
                                Tracked::constructor_1(__tmp_221.as_pointer(), 1);
                                __tmp_221_dtor =
                                    Some(std::mem::DropGuard::new(__tmp_221.clone(), |__p| {
                                        Destructible::destroy(__p.as_pointer())
                                    }));
                            };
                            (field_ptr!(__tmp_220.as_pointer(), values)).write(Box::new([2, 3]));
                        };
                        __tmp_220_dtor = Some(std::mem::DropGuard::new(__tmp_220.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_219_dtor = Some(std::mem::DropGuard::new(__tmp_219.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    __tmp_219.as_pointer()
                })
            }),
            values
        )
    };
    'loop_: for __begin1 in Iterator::new((__range1).clone(), __range1.offset((2_i64) as isize)) {
        let mut value: i32 = ((__begin1.read()).read());
        assert!((({ count_4() }) == 0));
        sum += value;
    }
    assert!(
        ((sum == 5) && (({ count_4() }) == 1))
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct p7_reference_argument_extended_Holder {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub tracked: Tracked,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub values: Box<[i32]>,
}
pub fn values_in_89(holder: Ptr<p7_reference_argument_extended_Holder>) -> Ptr<i32> {
    return array_field_ptr!(holder, values);
}
pub fn test_90() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let __range1: Ptr<i32> = {
        let __tmp_222: Value<p7_reference_argument_extended_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_223: Value<p7_reference_argument_extended_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_224: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_224_dtor = None;
        let mut __tmp_223_dtor = None;
        let mut __tmp_222_dtor = None;
        ({
            {
                {
                    {
                        Tracked::constructor_1(__tmp_224.as_pointer(), 1);
                        __tmp_224_dtor = Some(std::mem::DropGuard::new(__tmp_224.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    (field_ptr!(__tmp_223.as_pointer(), values)).write(Box::new([2, 3]));
                };
                __tmp_223_dtor = Some(std::mem::DropGuard::new(__tmp_223.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_222_dtor = Some(std::mem::DropGuard::new(__tmp_222.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            values_in_89(__tmp_222.as_pointer())
        })
    };
    'loop_: for __begin1 in Iterator::new((__range1).clone(), __range1.offset((2_i64) as isize)) {
        let mut value: i32 = ((__begin1.read()).read());
        assert!((({ count_4() }) == 0));
        sum += value;
    }
    assert!((sum == 5) && (({ count_4() }) == 1));
}
pub fn test_91() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let mut __tmp_225: Value<CxxInitializerList<Tracked>>;
    let __range1: Ptr<CxxInitializerList<Tracked>> = {
        let __tmp_226: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_226_dtor = None;
        let __tmp_227: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_227_dtor = None;
        {
            __tmp_225 = Rc::new(RefCell::new(CxxInitializerList::new({
                let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                ));
                {
                    {
                        Tracked::constructor_1(__tmp_226.as_pointer(), 1);
                        __tmp_226_dtor = Some(std::mem::DropGuard::new(__tmp_226.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    {
                        Tracked::constructor_1(__tmp_227.as_pointer(), 2);
                        __tmp_227_dtor = Some(std::mem::DropGuard::new(__tmp_227.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                };
                *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                    .ok()
                    .unwrap()
            })));
            __tmp_225.as_pointer()
        }
    };
    'loop_: for __begin1 in Iterator::new(
        CxxInitializerList::begin(((__range1).clone()).bind_lvalue_const()),
        CxxInitializerList::end(((__range1).clone()).bind_lvalue_const()),
    ) {
        let tracked: Ptr<Tracked> = (__begin1.read());
        assert!((({ count_4() }) == 0));
        sum += tracked.with(|__s| __s.id);
    }
    assert!((sum == 3) && (({ count_4() }) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct p7_parameter_object_not_extended_Holder {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub tracked: Tracked,
}
pub fn values_of_92(holder: ParameterObject<p7_parameter_object_not_extended_Holder>) -> Ptr<i32> {
    let holder = holder.as_pointer();
    return values_93.with(|v| v.decay());
}
pub fn test_94() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let __range1: Ptr<i32> = {
        let __tmp_228: Value<p7_parameter_object_not_extended_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_229: Value<p7_parameter_object_not_extended_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_230: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_230_dtor = None;
        let mut __tmp_229_dtor = None;
        let mut __tmp_228_dtor = None;
        ({
            {
                {
                    {
                        Tracked::constructor_1(__tmp_230.as_pointer(), 1);
                        __tmp_230_dtor = Some(std::mem::DropGuard::new(__tmp_230.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                };
                __tmp_229_dtor = Some(std::mem::DropGuard::new(__tmp_229.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_228_dtor = Some(std::mem::DropGuard::new(__tmp_228.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            values_of_92(ParameterObject::bind(__tmp_228.as_pointer()))
        })
    };
    'loop_: for __begin1 in Iterator::new((__range1).clone(), __range1.offset((2_i64) as isize)) {
        let mut value: i32 = ((__begin1.read()).read());
        assert!((({ count_4() }) == 1));
        sum += value;
    }
    assert!((sum == 5) && (({ count_4() }) == 1));
}
thread_local!(
    static values_93: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([2, 3])));
);
pub fn test_95() {
    ({ reset_3() });
    let mut seen: i32 = {
        let __tmp_231: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_232: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_233: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_234: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_234_dtor = None;
        let mut __tmp_233_dtor = None;
        let mut __tmp_232_dtor = None;
        let mut __tmp_231_dtor = None;
        ({
            {
                Tracked::constructor_1(
                    __tmp_232.as_pointer(),
                    (({
                        {
                            Tracked::constructor_1(__tmp_234.as_pointer(), 1);
                            __tmp_234_dtor =
                                Some(std::mem::DropGuard::new(__tmp_234.clone(), |__p| {
                                    Destructible::destroy(__p.as_pointer())
                                }));
                        };
                        __tmp_233_dtor = Some(std::mem::DropGuard::new(__tmp_233.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                        id_of_11(__tmp_233.as_pointer())
                    }) + 1),
                );
                __tmp_232_dtor = Some(std::mem::DropGuard::new(__tmp_232.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_231_dtor = Some(std::mem::DropGuard::new(__tmp_231.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_231.as_pointer())
        })
    };
    assert!((seen == 2) && (({ count_4() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_96(mut flag: bool) {
    ({ reset_3() });
    let mut both: bool = {
        let __tmp_235: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_236: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_236_dtor = None;
        let mut __tmp_235_dtor = None;
        let __tmp_237: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_238: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_238_dtor = None;
        let mut __tmp_237_dtor = None;
        (({
            {
                Tracked::constructor_1(__tmp_236.as_pointer(), 1);
                __tmp_236_dtor = Some(std::mem::DropGuard::new(__tmp_236.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
            };
            __tmp_235_dtor = Some(std::mem::DropGuard::new(__tmp_235.clone(), |__p| {
                Destructible::destroy(__p.as_pointer())
            }));
            id_of_11(__tmp_235.as_pointer())
        }) == 1)
            && ((if flag {
                ({
                    {
                        Tracked::constructor_1(__tmp_238.as_pointer(), 2);
                        __tmp_238_dtor = Some(std::mem::DropGuard::new(__tmp_238.clone(), |__p| {
                            Destructible::destroy(__p.as_pointer())
                        }));
                    };
                    __tmp_237_dtor = Some(std::mem::DropGuard::new(__tmp_237.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                    id_of_11(__tmp_237.as_pointer())
                })
            } else {
                0
            }) == 2)
    };
    assert!((both) && (({ count_4() }) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_97() {
    ({ reset_3() });
    {
        object!(first, Tracked::constructor_1(1));
        let __tmp_239: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_239_dtor = None;
        let bound: Ptr<Tracked> = {
            let __tmp_240: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let mut __tmp_240_dtor = None;
            {
                {
                    Tracked::constructor_1(__tmp_240.as_pointer(), 2);
                    __tmp_240_dtor = Some(std::mem::DropGuard::new(__tmp_240.clone(), |__p| {
                        Destructible::destroy(__p.as_pointer())
                    }));
                };
                __tmp_239_dtor = Some(std::mem::DropGuard::new(__tmp_239.clone(), |__p| {
                    Destructible::destroy(__p.as_pointer())
                }));
                __tmp_239.as_pointer()
            }
        };
        object!(last, Tracked::constructor_1(3));
        assert!((bound.with(|__s| __s.id) == 2));
    }
    assert!((({ count_4() }) == 3));
    assert!(
        ((({
            let __idx0 = (0) as usize;
            destroyed_0.with(|rc| rc.borrow()[__idx0])
        }) == 3)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
thread_local!(
    pub static order_98: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static next_99: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p8_extended_order_with_statics_Static {
    #[offset(0)]
    pub id: i32,
}
impl p8_extended_order_with_statics_Static {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
}
impl Destructible for p8_extended_order_with_statics_Static {
    fn destroy(this: Ptr<Self>) {
        (*order_98.with(Value::clone).borrow_mut())
            [((*next_99.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
        if (this.with(|__s| __s.id) == 1) {
            assert!(
                (((next_99.with(|rc| *rc.borrow()) == 4)
                    && (({
                        let __idx0 = (0) as usize;
                        order_98.with(|rc| rc.borrow()[__idx0])
                    }) == 4))
                    && (({
                        let __idx0 = (1) as usize;
                        order_98.with(|rc| rc.borrow()[__idx0])
                    }) == 3))
                    && (({
                        let __idx0 = (2) as usize;
                        order_98.with(|rc| rc.borrow()[__idx0])
                    }) == 2)
            );
        }
    }
}
thread_local!(
    pub static first_100: Value<p8_extended_order_with_statics_Static> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(first_100.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    static __tmp_241: Value<p8_extended_order_with_statics_Static> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(__tmp_241.with(Value::clone).as_pointer())
        });
        __static
    };
    pub static bound_101: Ptr<p8_extended_order_with_statics_Static> =
        __tmp_241.with(Value::as_pointer);
);
thread_local!(
    pub static last_102: Value<p8_extended_order_with_statics_Static> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(last_102.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn bind_local_103() {
    assert!((local_104.with(Ptr::clone).with(|__s| __s.id) == 4));
}
pub fn test_105() {
    assert!(
        ((({ (*first_100.with(Value::clone).borrow()).id } == 1)
            && (bound_101.with(Ptr::clone).with(|__s| __s.id) == 2))
            && ({ (*last_102.with(Value::clone).borrow()).id } == 3))
            && (next_99.with(|rc| *rc.borrow()) == 0)
    );
    ({ bind_local_103() });
}
thread_local!(
    static __tmp_242: Value<p8_extended_order_with_statics_Static> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(__tmp_242.with(Value::clone).as_pointer())
        });
        __static
    };
    static local_104: Ptr<p8_extended_order_with_statics_Static> =
        __tmp_242.with(Value::as_pointer);
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_14() });
    ({ test_15() });
    ({ test_16() });
    ({ test_18() });
    ({ test_19() });
    ({ test_20() });
    ({ test_22() });
    ({ test_25() });
    ({ test_26() });
    ({ test_29(true) });
    ({ test_30(true) });
    ({ test_31(false) });
    ({ test_32() });
    ({ test_33() });
    ({ test_34() });
    ({ test_35() });
    ({ test_36() });
    ({ test_38() });
    ({ test_40() });
    ({ test_41() });
    ({ test_42() });
    ({ test_43() });
    ({ test_44() });
    ({ test_45() });
    ({ test_46() });
    ({ test_47() });
    ({ test_48() });
    ({ test_49() });
    ({ test_50() });
    ({ test_51(false) });
    ({ test_52(true) });
    ({ test_53() });
    ({ test_54() });
    ({ test_57() });
    ({ test_60() });
    ({ test_61() });
    ({ test_62() });
    ({ test_64() });
    ({ test_65() });
    ({ test_66() });
    ({ test_67() });
    ({ test_68() });
    ({ test_69() });
    ({ test_70() });
    ({ test_71() });
    ({ test_72() });
    ({ test_74() });
    ({ test_75() });
    ({ test_76() });
    ({ test_77() });
    ({ test_80() });
    ({ test_81(true) });
    ({ test_82() });
    ({ test_83() });
    ({ test_85() });
    ({ test_86() });
    ({ test_87() });
    ({ test_88() });
    ({ test_90() });
    ({ test_91() });
    ({ test_94() });
    ({ test_95() });
    ({ test_96(true) });
    ({ test_97() });
    ({ test_105() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_0.with(|_| ());
    let _ = destructions_1.with(|_| ());
    let _ = constructions_2.with(|_| ());
    let _ = alive_58.with(|_| ());
    let _ = seen_59.with(|_| ());
    let _ = order_98.with(|_| ());
    let _ = next_99.with(|_| ());
    let _ = first_100.with(|_| ());
    let _ = bound_101.with(|_| ());
    let _ = last_102.with(|_| ());
}
