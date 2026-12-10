extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static made_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static visits_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<i32 >, i32 )]
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = counter.as_pointer();
        field!(this, value).write({
            {
                counter.with_mut(|__v| *__v = *__v + amount)
            };
            (counter.read())
        });
        (*made_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        { Item { value: 0 } }
    }
}
pub fn receiver_2(
    m: Ptr<Map<i32, (Value<i32>, Value<Item>)>>,
) -> Ptr<Map<i32, (Value<i32>, Value<Item>)>> {
    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
    return (m).clone();
}
pub fn place_3(n: Ptr<i32>) -> Ptr<i32> {
    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
    return (n).clone();
}
thread_local!(
    pub static temporary_calls_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(12)]
pub struct Temporary {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub data: Box<[i32]>,
}
impl Temporary {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(5);
        field!(this, data).write(Box::new([6, 7]));
        (*temporary_calls_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(12)]
pub struct Nested {
    #[offset(0)]
    #[byte_size(12)]
    pub inner: Temporary,
}
impl Nested {
    pub fn constructor_1(this: Ptr<Self>) {
        Temporary::constructor_1(field_ptr!(this, inner));
    }
}
pub fn make_temporary_5() -> Temporary {
    return {
        let __v: Value<Temporary> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Temporary::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_nested_6() -> Nested {
    return {
        let __v: Value<Nested> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Nested::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Option<Value<Temporary>>,
}
impl Owner {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(Some(Rc::new(RefCell::new({
            let __v: Value<Temporary> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Temporary::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))));
    }
    pub fn value(this: Ptr<Self>) -> Ptr<i32> {
        return field_ptr!(this.with(|__s| __s.ptr.clone()).as_pointer(), n);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Noncopy {
    #[offset(0)]
    pub n: i32,
}
impl Noncopy {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        { Noncopy { n: 5 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<i32 >>)]
#[byte_size(8)]
pub struct Held {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i32>,
}
impl Held {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, n: LvalueRef<Const<i32>>) {
        let n = n.as_pointer();
        field!(this, ptr).write((n).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, n: Ptr<i32>, mut _a1: i32) {
        field!(this, ptr).write((n).clone());
    }
}
impl Default for Held {
    fn default() -> Self {
        {
            Held {
                ptr: Ptr::<i32>::null(),
            }
        }
    }
}
thread_local!(
    pub static global_values_7: Value<Map<i32, (Value<i32>, Value<i32>)>> =
        Rc::new(RefCell::new(Map::new()));
);
thread_local!(
    pub static global_key_8: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static conditional_key_9: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static owned_key_10: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static global_a_11: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static global_b_12: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static global_choose_13: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static global_temporary_14: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_2: Value<Temporary>;
        match ((match {
            __tmp_2 = Rc::new(RefCell::new(({ make_temporary_5() })));
            __tmp_2.as_pointer()
        } {
            __tmp_1 => field_ptr!(__tmp_1, n),
        }),)
        {
            (__tmp_0,) => {
                let (__it, __inserted) = Map::emplace(
                    global_values_7.with(|v| v.as_pointer()),
                    &global_key_8.with(|v| v.as_pointer()),
                    || {
                        (
                            Rc::new(RefCell::new(copy_constructed(
                                global_key_8.with(|v| v.as_pointer()).clone(),
                            ))),
                            Rc::new(RefCell::new((__tmp_0.read()))),
                        )
                    },
                );
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
);
thread_local!(
    pub static global_conditional_15: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (if global_choose_13.with(|rc| *rc.borrow()) {
            ({
                let __tmp_4 = global_a_11.with(|v| v.as_pointer());
                __tmp_4.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_4
            })
        } else {
            ({
                let __tmp_5 = global_b_12.with(|v| v.as_pointer());
                __tmp_5.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_5
            })
        },)
        {
            (__tmp_3,) => {
                let (__it, __inserted) = Map::emplace(
                    global_values_7.with(|v| v.as_pointer()),
                    &conditional_key_9.with(|v| v.as_pointer()),
                    || {
                        (
                            Rc::new(RefCell::new(copy_constructed(
                                conditional_key_9.with(|v| v.as_pointer()).clone(),
                            ))),
                            Rc::new(RefCell::new((__tmp_3.read()))),
                        )
                    },
                );
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
);
thread_local!(
    pub static global_owned_16: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_7: Option<Value<Temporary>>;
        match (field_ptr!(
            (*{
                __tmp_7 = Some(Rc::new(RefCell::new({
                    let __v: Value<Temporary> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Temporary::constructor_1(__v.as_pointer());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })));
                &mut __tmp_7
            })
            .as_pointer(),
            n
        ),)
        {
            (__tmp_6,) => {
                let (__it, __inserted) = Map::emplace(
                    global_values_7.with(|v| v.as_pointer()),
                    &owned_key_10.with(|v| v.as_pointer()),
                    || {
                        (
                            Rc::new(RefCell::new(copy_constructed(
                                owned_key_10.with(|v| v.as_pointer()).clone(),
                            ))),
                            Rc::new(RefCell::new((__tmp_6.read()))),
                        )
                    },
                );
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        ({
            (*(*global_temporary_14.with(Value::clone).borrow())
                .1
                .borrow())
                && ((*(*Indirection::indirection(
                    ({
                        (*global_temporary_14.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                    })
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 5)
        })
    );
    assert!(
        ({
            (*(*global_owned_16.with(Value::clone).borrow()).1.borrow())
                && ((*(*Indirection::indirection(
                    ({
                        (*global_owned_16.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                    })
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 5)
        })
    );
    assert!(
        ({
            (((*(*global_conditional_15.with(Value::clone).borrow())
                .1
                .borrow())
                && ((*(*Indirection::indirection(
                    ({
                        (*global_conditional_15.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                    })
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1))
                && (global_a_11.with(|rc| *rc.borrow()) == 0))
                && (global_b_12.with(|rc| *rc.borrow()) == 1)
        })
    );
    let m: Value<Map<i32, (Value<i32>, Value<Item>)>> = Rc::new(RefCell::new(Map::new()));
    let key: Value<i32> = Rc::new(RefCell::new(0));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        let mut __tmp_8: i32;
        {
            let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                (
                    Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                    Rc::new(RefCell::new({
                        let __v: Value<Item> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Item::constructor_2(
                            __v.as_pointer(),
                            LvalueRef::bind(counter.as_pointer()),
                            (*{
                                __tmp_8 = 3;
                                &mut __tmp_8
                            }),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    })),
                )
            });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    made_0.with(|rc| *rc.borrow_mut() = 0);
    let hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_12: i32;
        match (({ receiver_2(m.as_pointer()) }), {
            let __tmp_11 = ({ place_3(counter.as_pointer()) });
            __tmp_11.with_mut(|__v| {
                __v.prefix_inc();
            });
            __tmp_11
        }) {
            (__tmp_9, __tmp_10) => {
                let (__it, __inserted) = Map::emplace((__tmp_9).clone(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_10).clone()),
                                (*{
                                    __tmp_12 = 2;
                                    &mut __tmp_12
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(
        ({
            ((((*counter.borrow()) == 4) && (made_0.with(|rc| *rc.borrow()) == 0))
                && (visits_1.with(|rc| *rc.borrow()) == 2))
                && (!(*(*hit.borrow()).1.borrow()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_15: i32;
        match ({
            let __tmp_14 = counter.as_pointer();
            __tmp_14.with_mut(|__v| {
                __v.prefix_inc();
            });
            __tmp_14
        },)
        {
            (__tmp_13,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_13).clone()),
                                (*{
                                    __tmp_15 = 2;
                                    &mut __tmp_15
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 7) && (made_0.with(|rc| *rc.borrow()) == 1))
                && (*(*inserted.borrow()).1.borrow())
        })
    );
    let assigned: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_19: i32;
        match (match ({ 9 }, counter.as_pointer()) {
            (__tmp_18, __tmp_17) => {
                __tmp_17.write(__tmp_18);
                __tmp_17
            }
        },)
        {
            (__tmp_16,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_16).clone()),
                                (*{
                                    __tmp_19 = 2;
                                    &mut __tmp_19
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 9) && (made_0.with(|rc| *rc.borrow()) == 1))
                && (!(*(*assigned.borrow()).1.borrow()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    let compound: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_23: i32;
        match (match ({ 4 }, counter.as_pointer()) {
            (__tmp_22, __tmp_21) => {
                __tmp_21.with_mut(|__v| *__v = (*__v) + __tmp_22);
                __tmp_21
            }
        },)
        {
            (__tmp_20,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_20).clone()),
                                (*{
                                    __tmp_23 = 2;
                                    &mut __tmp_23
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 15) && (made_0.with(|rc| *rc.borrow()) == 2))
                && (*(*compound.borrow()).1.borrow())
        })
    );
    assert!(
        ({
            (Indirection::indirection(
                ({ (*inserted.borrow()).0.as_pointer() }).bind_lvalue_const(),
            )
            .as_pointer()
            .with(|__s| (*__s.1.borrow()).value)
                == 7)
                && (Indirection::indirection(
                    ({ (*compound.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| (*__s.1.borrow()).value)
                    == 15)
        })
    );
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 0])));
    let mut index: i32 = 0;
    (*key.borrow_mut()).prefix_inc();
    {
        let mut __tmp_26: i32;
        match ({
            let __tmp_25 = array.decay().offset(index.postfix_inc());
            __tmp_25.with_mut(|__v| {
                __v.prefix_inc();
            });
            __tmp_25
        },)
        {
            (__tmp_24,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_24).clone()),
                                (*{
                                    __tmp_26 = 3;
                                    &mut __tmp_26
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    };
    assert!(
        ({
            ((index == 1) && ((*array.borrow())[(0) as usize] == 4))
                && (made_0.with(|rc| *rc.borrow()) == 3)
        })
    );
    (*key.borrow_mut()).prefix_inc();
    {
        let mut __tmp_30: i32;
        match (match ({ 5 }, array.decay().offset(index.postfix_inc())) {
            (__tmp_29, __tmp_28) => {
                __tmp_28.write(__tmp_29);
                __tmp_28
            }
        },)
        {
            (__tmp_27,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_27).clone()),
                                (*{
                                    __tmp_30 = 3;
                                    &mut __tmp_30
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    };
    assert!(
        ({
            ((index == 2) && ((*array.borrow())[(1) as usize] == 8))
                && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        let mut __tmp_34: i32;
        match (
            match ({ ((*counter.borrow()) + 1) }, counter.as_pointer()) {
                (__tmp_33, __tmp_32) => {
                    __tmp_32.write(__tmp_33);
                    __tmp_32
                }
            },
        ) {
            (__tmp_31,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_31).clone()),
                                (*{
                                    __tmp_34 = 3;
                                    &mut __tmp_34
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    };
    assert!(({ ((*counter.borrow()) == 16) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let b: Value<i32> = Rc::new(RefCell::new(0));
    let mut choose: bool = false;
    {
        let mut __tmp_38: i32;
        match (if choose {
            ({
                let __tmp_36 = a.as_pointer();
                __tmp_36.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_36
            })
        } else {
            ({
                let __tmp_37 = b.as_pointer();
                __tmp_37.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_37
            })
        },)
        {
            (__tmp_35,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_35).clone()),
                                (*{
                                    __tmp_38 = 3;
                                    &mut __tmp_38
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 0) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    choose = true;
    {
        let mut __tmp_42: i32;
        match (if choose {
            ({
                let __tmp_40 = a.as_pointer();
                __tmp_40.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_40
            })
        } else {
            ({
                let __tmp_41 = b.as_pointer();
                __tmp_41.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_41
            })
        },)
        {
            (__tmp_39,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_39).clone()),
                                (*{
                                    __tmp_42 = 3;
                                    &mut __tmp_42
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 1) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        let mut __tmp_44: i32;
        match ({
            (*counter.borrow_mut()).postfix_inc();
            counter.as_pointer()
        },)
        {
            (__tmp_43,) => {
                let (__it, __inserted) = Map::emplace(m.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Item> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Item::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_43).clone()),
                                (*{
                                    __tmp_44 = 3;
                                    &mut __tmp_44
                                }),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    };
    assert!(({ ((*counter.borrow()) == 17) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    let unsigned_map: Value<Map<i32, (Value<i32>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    let n: Value<u32> = Rc::new(RefCell::new(!0_u32));
    let wrapped: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (match ({ 1_u32 }, n.as_pointer()) {
            (__tmp_47, __tmp_46) => {
                __tmp_46.with_mut(|__v| *__v = (*__v).wrapping_add(__tmp_47));
                __tmp_46
            }
        },)
        {
            (__tmp_45,) => {
                let (__it, __inserted) =
                    Map::emplace(unsigned_map.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new((__tmp_45.read()))),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    assert!(
        ({
            ((*n.borrow()) == 0_u32)
                && ((*(*Indirection::indirection(
                    ({ (*wrapped.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 0_u32)
        })
    );
    let bytes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([255_u8, 0_u8])));
    index = 0;
    (*key.borrow_mut()).prefix_inc();
    let narrowed: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (match ({ 2 }, bytes.decay().offset(index.postfix_inc())) {
            (__tmp_50, __tmp_49) => {
                __tmp_49.with_mut(|__v| *__v = (((*__v) as i32) + __tmp_50) as u8);
                __tmp_49
            }
        },)
        {
            (__tmp_48,) => {
                let (__it, __inserted) =
                    Map::emplace(unsigned_map.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new(((__tmp_48.read()) as u32))),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    assert!(
        ({
            ((index == 1) && (((*bytes.borrow())[(0) as usize] as i32) == 1))
                && ((*(*Indirection::indirection(
                    ({ (*narrowed.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1_u32)
        })
    );
    let changed: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    ({ (*changed.borrow_mut()).subscript(key.as_pointer(), || 0_i32) }).write(10);
    let effects: Value<i32> = Rc::new(RefCell::new(0));
    let erased: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match ({
            Map::erase_key(changed.as_pointer(), &key.as_pointer());
            {
                let __tmp_52 = effects.as_pointer();
                __tmp_52.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_52
            }
        },)
        {
            (__tmp_51,) => {
                let (__it, __inserted) =
                    Map::emplace(changed.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new((__tmp_51.read()))),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    assert!(
        ({
            (((*effects.borrow()) == 1) && (*(*erased.borrow()).1.borrow()))
                && ((*(*Indirection::indirection(
                    ({ (*erased.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1)
        })
    );
    let updated: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match ({
            ({ (*changed.borrow_mut()).subscript(key.as_pointer(), || 0_i32) }).with_mut(|__v| {
                __v.prefix_inc();
            });
            {
                let __tmp_54 = effects.as_pointer();
                __tmp_54.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_54
            }
        },)
        {
            (__tmp_53,) => {
                let (__it, __inserted) =
                    Map::emplace(changed.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new((__tmp_53.read()))),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    assert!(
        ({
            (((*effects.borrow()) == 2) && (!(*(*updated.borrow()).1.borrow())))
                && ((*(*Indirection::indirection(
                    ({ (*updated.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2)
        })
    );
    let pointers: Value<Map<i32, (Value<i32>, Value<Ptr<i32>>)>> =
        Rc::new(RefCell::new(Map::new()));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(array.decay()));
    let pointer: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Ptr<i32>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (match ({ 1 }, p.as_pointer()) {
            (__tmp_57, __tmp_56) => {
                __tmp_56.with_mut(|__v| *__v = (*__v).offset((__tmp_57 as isize)));
                __tmp_56
            }
        },)
        {
            (__tmp_55,) => {
                let (__it, __inserted) =
                    Map::emplace(pointers.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new((__tmp_55.read()))),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    assert!(
        ({
            ({ (*p.borrow()).clone() } == { array.decay().offset((1) as isize) })
                && ({
                    (*(*Indirection::indirection(
                        ({ (*pointer.borrow()).0.as_pointer() }).bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .borrow())
                    .clone()
                } == { (*p.borrow()).clone() })
        })
    );
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let keys: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    'loop_: for __begin3 in
                        Iterator::new(keys.decay(), keys.decay().offset((6_i64) as isize))
                    {
                        let k: Value<i32> = Rc::new(RefCell::new(((__begin3.read()).read())));
                        ({ (*values.borrow_mut()).subscript(k.as_pointer(), || 0_i32) }).write(42);
                    }
                }
                let moved: Value<i32> = Rc::new(RefCell::new(0));
                let forwarded: Value<i32> = Rc::new(RefCell::new(0));
                let xvalue: Value<i32> = Rc::new(RefCell::new(0));
                let lvalue: Value<i32> = Rc::new(RefCell::new(0));
                let assigned: Value<i32> = Rc::new(RefCell::new(0));
                let nested: Value<i32> = Rc::new(RefCell::new(0));
                let r0: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(
                    match ({
                        let __tmp_59 = moved.as_pointer();
                        __tmp_59.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_59
                    },)
                    {
                        (__tmp_58,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(0), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(0).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_58.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    },
                ));
                let r1: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(
                    match ({
                        let __tmp_61 = forwarded.as_pointer();
                        __tmp_61.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_61
                    },)
                    {
                        (__tmp_60,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(1), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(1).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_60.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    },
                ));
                let r2: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(
                    match ({
                        let __tmp_63 = xvalue.as_pointer();
                        __tmp_63.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_63
                    },)
                    {
                        (__tmp_62,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(2), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(2).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_62.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    },
                ));
                let r3: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(
                    match ({
                        let __tmp_65 = lvalue.as_pointer();
                        __tmp_65.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_65
                    },)
                    {
                        (__tmp_64,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(3), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(3).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_64.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    },
                ));
                let r4: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(
                    match (match ({ 5 }, assigned.as_pointer()) {
                        (__tmp_68, __tmp_67) => {
                            __tmp_67.write(__tmp_68);
                            __tmp_67
                        }
                    },)
                    {
                        (__tmp_66,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(4), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(4).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_66.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    },
                ));
                let r5: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(
                    match (match ({ 1 }, nested.as_pointer()) {
                        (__tmp_71, __tmp_70) => {
                            __tmp_70.with_mut(|__v| *__v = (*__v) + __tmp_71);
                            __tmp_70
                        }
                    },)
                    {
                        (__tmp_69,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(5), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(5).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_69.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    },
                ));
                assert!(
                    ({
                        ((((((*moved.borrow()) == 1) && ((*forwarded.borrow()) == 1))
                            && ((*xvalue.borrow()) == 1))
                            && ((*lvalue.borrow()) == 1))
                            && ((*assigned.borrow()) == 5))
                            && ((*nested.borrow()) == 1)
                    })
                );
                assert!(
                    ({
                        (((((((*(*r0.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*r1.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r2.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r3.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r4.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r5.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                'loop_: for __begin2 in
                    Iterator::new(keys.decay(), keys.decay().offset((6_i64) as isize))
                {
                    let k: Value<i32> = Rc::new(RefCell::new(((__begin2.read()).read())));
                    assert!(
                        ((({ (*values.borrow_mut()).subscript(k.as_pointer(), || 0_i32) }).read())
                            == (if (hit != 0) {
                                42
                            } else {
                                if ((*k.borrow()) == 4) { 5 } else { 1 }
                            }))
                    );
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            let selected: Value<Map<i32, (Value<i32>, Value<Item>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let keys: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::new([0, 1, 2])));
                            if (hit != 0) {
                                'loop_: for __begin4 in Iterator::new(
                                    keys.decay(),
                                    keys.decay().offset((3_i64) as isize),
                                ) {
                                    let k: Value<i32> =
                                        Rc::new(RefCell::new(((__begin4.read()).read())));
                                    field!(
                                        ({
                                            (*selected.borrow_mut())
                                                .subscript(k.as_pointer(), || {
                                                    <Item>::default_constructed()
                                                })
                                        }),
                                        value
                                    )
                                    .write(42);
                                }
                            }
                            let a: Value<i32> = Rc::new(RefCell::new(0));
                            let b: Value<i32> = Rc::new(RefCell::new(0));
                            let c: Value<i32> = Rc::new(RefCell::new(0));
                            let d: Value<i32> = Rc::new(RefCell::new(0));
                            let e: Value<i32> = Rc::new(RefCell::new(0));
                            let f: Value<i32> = Rc::new(RefCell::new(0));
                            let prefix: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                let mut __tmp_75: i32;
                                match (if (choose != 0) {
                                    ({
                                        let __tmp_73 = a.as_pointer();
                                        __tmp_73.with_mut(|__v| {
                                            __v.prefix_inc();
                                        });
                                        __tmp_73
                                    })
                                } else {
                                    ({
                                        let __tmp_74 = b.as_pointer();
                                        __tmp_74.with_mut(|__v| {
                                            __v.prefix_inc();
                                        });
                                        __tmp_74
                                    })
                                },)
                                {
                                    (__tmp_72,) => {
                                        let (__it, __inserted) = Map::emplace(
                                            selected.as_pointer(),
                                            &keys.decay().offset(0),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        keys.decay().offset(0).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new({
                                                        let __v: Value<Item> =
                                                            Rc::new(RefCell::new(
                                                                ZeroInitialization::zero_init(),
                                                            ));
                                                        Item::constructor_2(
                                                            __v.as_pointer(),
                                                            LvalueRef::bind((__tmp_72).clone()),
                                                            (*{
                                                                __tmp_75 = 2;
                                                                &mut __tmp_75
                                                            }),
                                                        );
                                                        Rc::try_unwrap(__v)
                                                            .ok()
                                                            .unwrap()
                                                            .into_inner()
                                                    })),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    }
                                }
                            }));
                            let assignment: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                let mut __tmp_81: i32;
                                match (if (choose != 0) {
                                    (match ({ 5 }, c.as_pointer()) {
                                        (__tmp_78, __tmp_77) => {
                                            __tmp_77.write(__tmp_78);
                                            __tmp_77
                                        }
                                    })
                                } else {
                                    (match ({ 6 }, d.as_pointer()) {
                                        (__tmp_80, __tmp_79) => {
                                            __tmp_79.write(__tmp_80);
                                            __tmp_79
                                        }
                                    })
                                },)
                                {
                                    (__tmp_76,) => {
                                        let (__it, __inserted) = Map::emplace(
                                            selected.as_pointer(),
                                            &keys.decay().offset(1),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        keys.decay().offset(1).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new({
                                                        let __v: Value<Item> =
                                                            Rc::new(RefCell::new(
                                                                ZeroInitialization::zero_init(),
                                                            ));
                                                        Item::constructor_2(
                                                            __v.as_pointer(),
                                                            LvalueRef::bind((__tmp_76).clone()),
                                                            (*{
                                                                __tmp_81 = 2;
                                                                &mut __tmp_81
                                                            }),
                                                        );
                                                        Rc::try_unwrap(__v)
                                                            .ok()
                                                            .unwrap()
                                                            .into_inner()
                                                    })),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    }
                                }
                            }));
                            let compound: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                let mut __tmp_87: i32;
                                match (if (choose != 0) {
                                    (match ({ 1 }, e.as_pointer()) {
                                        (__tmp_84, __tmp_83) => {
                                            __tmp_83.with_mut(|__v| *__v = (*__v) + __tmp_84);
                                            __tmp_83
                                        }
                                    })
                                } else {
                                    (match ({ 2 }, f.as_pointer()) {
                                        (__tmp_86, __tmp_85) => {
                                            __tmp_85.with_mut(|__v| *__v = (*__v) + __tmp_86);
                                            __tmp_85
                                        }
                                    })
                                },)
                                {
                                    (__tmp_82,) => {
                                        let (__it, __inserted) = Map::emplace(
                                            selected.as_pointer(),
                                            &keys.decay().offset(2),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        keys.decay().offset(2).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new({
                                                        let __v: Value<Item> =
                                                            Rc::new(RefCell::new(
                                                                ZeroInitialization::zero_init(),
                                                            ));
                                                        Item::constructor_2(
                                                            __v.as_pointer(),
                                                            LvalueRef::bind((__tmp_82).clone()),
                                                            (*{
                                                                __tmp_87 = 2;
                                                                &mut __tmp_87
                                                            }),
                                                        );
                                                        Rc::try_unwrap(__v)
                                                            .ok()
                                                            .unwrap()
                                                            .into_inner()
                                                    })),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    }
                                }
                            }));
                            assert!(
                                ({
                                    ((*a.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*b.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 1 } else { 3 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*c.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 5 } else { 7 })
                                        } else {
                                            0
                                        }))
                                        && ((*d.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 6 } else { 8 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*e.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*f.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 2 } else { 4 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((((*(*prefix.borrow()).1.borrow()) as i32)
                                        == (!(hit != 0) as i32))
                                        && (((*(*assignment.borrow()).1.borrow()) as i32)
                                            == (!(hit != 0) as i32)))
                                        && (((*(*compound.borrow()).1.borrow()) as i32)
                                            == (!(hit != 0) as i32))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        ({ (*prefix.borrow()).0.as_pointer() }).bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| (*__s.1.borrow()).value)
                                        == (if (hit != 0) { 42 } else { 3 }))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        ({ (*assignment.borrow()).0.as_pointer() })
                                            .bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| (*__s.1.borrow()).value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 7 } else { 8 }
                                        }))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        ({ (*compound.borrow()).0.as_pointer() })
                                            .bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| (*__s.1.borrow()).value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 3 } else { 4 }
                                        }))
                                })
                            );
                        }
                        choose.prefix_inc();
                    }
                }
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let keys: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 1, 2])));
                if (hit != 0) {
                    'loop_: for __begin3 in
                        Iterator::new(keys.decay(), keys.decay().offset((3_i64) as isize))
                    {
                        let k: Value<i32> = Rc::new(RefCell::new(((__begin3.read()).read())));
                        ({ (*values.borrow_mut()).subscript(k.as_pointer(), || 0_i32) }).write(42);
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                let member: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_90: Value<Temporary>;
                    match ((match {
                        __tmp_90 = Rc::new(RefCell::new(({ make_temporary_5() })));
                        __tmp_90.as_pointer()
                    } {
                        __tmp_89 => field_ptr!(__tmp_89, n),
                    }),)
                    {
                        (__tmp_88,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(0), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(0).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_88.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                let nested: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_93: Value<Nested>;
                    match ((match {
                        __tmp_93 = Rc::new(RefCell::new(({ make_nested_6() })));
                        __tmp_93.as_pointer()
                    } {
                        __tmp_92 => field_ptr!(field_ptr!(__tmp_92, inner), n),
                    }),)
                    {
                        (__tmp_91,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(1), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(1).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_91.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                let element: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_96: Value<Temporary>;
                    match ((match {
                        __tmp_96 = Rc::new(RefCell::new(({ make_temporary_5() })));
                        __tmp_96.as_pointer()
                    } {
                        __tmp_95 => array_field_ptr!(__tmp_95, data),
                    })
                    .offset((index.postfix_inc()) as isize),)
                    {
                        (__tmp_94,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(2), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(2).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_94.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                assert!(
                    (temporary_calls_4.with(|rc| *rc.borrow()) == (before + 3)) && (index == 1)
                );
                assert!(
                    ({
                        ((((*(*member.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*nested.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*element.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                assert!(
                    ({
                        (((*(*Indirection::indirection(
                            ({ (*member.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .1
                        .borrow())
                            == (if (hit != 0) { 42 } else { 5 }))
                            && ((*(*Indirection::indirection(
                                ({ (*nested.borrow()).0.as_pointer() }).bind_lvalue_const(),
                            )
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .1
                            .borrow())
                                == (if (hit != 0) { 42 } else { 5 })))
                            && ((*(*Indirection::indirection(
                                ({ (*element.borrow()).0.as_pointer() }).bind_lvalue_const(),
                            )
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .1
                            .borrow())
                                == (if (hit != 0) { 42 } else { 6 }))
                    })
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            let references: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let (__it, __inserted) = Map::emplace(
                                        references.as_pointer(),
                                        &key.as_pointer(),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    key.as_pointer().clone(),
                                                ))),
                                                Rc::new(RefCell::new({
                                                    let __v: Value<Held> = Rc::new(RefCell::new(
                                                        ZeroInitialization::zero_init(),
                                                    ));
                                                    Held::constructor_2(
                                                        __v.as_pointer(),
                                                        LvalueRef::bind(ordinary.as_pointer()),
                                                    );
                                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                                })),
                                            )
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                let mut __tmp_99: Value<Nested>;
                                let mut __tmp_101: Value<Temporary>;
                                {
                                    match (if (choose != 0) {
                                        (match {
                                            __tmp_99 = Rc::new(RefCell::new(({ make_nested_6() })));
                                            __tmp_99.as_pointer()
                                        } {
                                            __tmp_98 => field_ptr!(field_ptr!(__tmp_98, inner), n),
                                        })
                                    } else {
                                        (match {
                                            __tmp_101 =
                                                Rc::new(RefCell::new(({ make_temporary_5() })));
                                            __tmp_101.as_pointer()
                                        } {
                                            __tmp_100 => array_field_ptr!(__tmp_100, data),
                                        })
                                        .offset((index.postfix_inc()) as isize)
                                    },)
                                    {
                                        (__tmp_97,) => {
                                            let (__it, __inserted) = Map::emplace(
                                                references.as_pointer(),
                                                &key.as_pointer(),
                                                || {
                                                    (
                                                        Rc::new(RefCell::new(copy_constructed(
                                                            key.as_pointer().clone(),
                                                        ))),
                                                        Rc::new(RefCell::new({
                                                            let __v: Value<Held> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Held::constructor_2(
                                                                __v.as_pointer(),
                                                                LvalueRef::bind((__tmp_97).clone()),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })),
                                                    )
                                                },
                                            );
                                            (
                                                Rc::new(RefCell::new(__it)),
                                                Rc::new(RefCell::new(__inserted)),
                                            )
                                        }
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript(key.as_pointer(), || {
                                                <Held>::default_constructed()
                                            })
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                (temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 }))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let arrays: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let ordinary_array: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::new([9, 10])));
                            if (hit != 0) {
                                {
                                    let mut __tmp_102: i32;
                                    {
                                        let (__it, __inserted) = Map::emplace(
                                            arrays.as_pointer(),
                                            &key.as_pointer(),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        key.as_pointer().clone(),
                                                    ))),
                                                    Rc::new(RefCell::new({
                                                        let __v: Value<Held> =
                                                            Rc::new(RefCell::new(
                                                                ZeroInitialization::zero_init(),
                                                            ));
                                                        Held::constructor_3(
                                                            __v.as_pointer(),
                                                            ordinary_array.decay(),
                                                            (*{
                                                                __tmp_102 = 0;
                                                                &mut __tmp_102
                                                            }),
                                                        );
                                                        Rc::try_unwrap(__v)
                                                            .ok()
                                                            .unwrap()
                                                            .into_inner()
                                                    })),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    }
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            {
                                let mut __tmp_105: Value<Nested>;
                                let mut __tmp_107: Value<Temporary>;
                                let mut __tmp_108: i32;
                                {
                                    match (if (choose != 0) {
                                        (match {
                                            __tmp_105 =
                                                Rc::new(RefCell::new(({ make_nested_6() })));
                                            __tmp_105.as_pointer()
                                        } {
                                            __tmp_104 => {
                                                array_field_ptr!(field_ptr!(__tmp_104, inner), data)
                                            }
                                        })
                                    } else {
                                        (match {
                                            __tmp_107 =
                                                Rc::new(RefCell::new(({ make_temporary_5() })));
                                            __tmp_107.as_pointer()
                                        } {
                                            __tmp_106 => array_field_ptr!(__tmp_106, data),
                                        })
                                    },)
                                    {
                                        (__tmp_103,) => {
                                            let (__it, __inserted) = Map::emplace(
                                                arrays.as_pointer(),
                                                &key.as_pointer(),
                                                || {
                                                    (
                                                        Rc::new(RefCell::new(copy_constructed(
                                                            key.as_pointer().clone(),
                                                        ))),
                                                        Rc::new(RefCell::new({
                                                            let __v: Value<Held> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Held::constructor_3(
                                                                __v.as_pointer(),
                                                                (__tmp_103).clone(),
                                                                (*{
                                                                    __tmp_108 = 0;
                                                                    &mut __tmp_108
                                                                }),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })),
                                                    )
                                                },
                                            );
                                            (
                                                Rc::new(RefCell::new(__it)),
                                                Rc::new(RefCell::new(__inserted)),
                                            )
                                        }
                                    };
                                    value = (elem!(
                                        ({
                                            (*arrays.borrow_mut())
                                                .subscript(key.as_pointer(), || {
                                                    <Held>::default_constructed()
                                                })
                                        })
                                        .with(|__s| __s.ptr.clone()),
                                        1
                                    )
                                    .read())
                                }
                            };
                            assert!(
                                (temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (value == (if (hit != 0) { 10 } else { 7 }))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let keys: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    'loop_: for __begin3 in
                        Iterator::new(keys.decay(), keys.decay().offset((6_i64) as isize))
                    {
                        let k: Value<i32> = Rc::new(RefCell::new(((__begin3.read()).read())));
                        ({ (*values.borrow_mut()).subscript(k.as_pointer(), || 0_i32) }).write(42);
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                let arrow: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_110: Option<Value<Temporary>>;
                    match (field_ptr!(
                        (*{
                            __tmp_110 = Some(Rc::new(RefCell::new({
                                let __v: Value<Temporary> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Temporary::constructor_1(__v.as_pointer());
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })));
                            &mut __tmp_110
                        })
                        .as_pointer(),
                        n
                    ),)
                    {
                        (__tmp_109,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(0), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(0).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_109.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                let nested: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_112: Option<Value<Nested>>;
                    match (field_ptr!(
                        field_ptr!(
                            (*{
                                __tmp_112 = Some(Rc::new(RefCell::new({
                                    let __v: Value<Nested> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Nested::constructor_1(__v.as_pointer());
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })));
                                &mut __tmp_112
                            })
                            .as_pointer(),
                            inner
                        ),
                        n
                    ),)
                    {
                        (__tmp_111,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(1), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(1).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_111.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                let element: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_114: Option<Value<Temporary>>;
                    match (array_field_ptr!(
                        (*{
                            __tmp_114 = Some(Rc::new(RefCell::new({
                                let __v: Value<Temporary> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Temporary::constructor_1(__v.as_pointer());
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })));
                            &mut __tmp_114
                        })
                        .as_pointer(),
                        data
                    )
                    .offset((index.postfix_inc()) as isize),)
                    {
                        (__tmp_113,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(2), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(2).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_113.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                let get: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_116: Option<Value<Temporary>>;
                    match (field_ptr!(
                        (*{
                            __tmp_116 = Some(Rc::new(RefCell::new({
                                let __v: Value<Temporary> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Temporary::constructor_1(__v.as_pointer());
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })));
                            &mut __tmp_116
                        })
                        .as_pointer(),
                        n
                    ),)
                    {
                        (__tmp_115,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(3), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(3).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_115.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                let deref: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_118: Option<Value<Temporary>>;
                    match (field_ptr!(
                        ((*{
                            __tmp_118 = Some(Rc::new(RefCell::new({
                                let __v: Value<Temporary> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Temporary::constructor_1(__v.as_pointer());
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })));
                            &mut __tmp_118
                        })
                        .as_pointer()),
                        n
                    ),)
                    {
                        (__tmp_117,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(4), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(4).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_117.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                let indirect: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let mut __tmp_120: Option<Value<Option<Value<Temporary>>>>;
                    match (field_ptr!(
                        ((*(*{
                            __tmp_120 = Some(Rc::new(RefCell::new(Some(Rc::new(RefCell::new({
                                let __v: Value<Temporary> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Temporary::constructor_1(__v.as_pointer());
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }))))));
                            &mut __tmp_120
                        })
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .as_pointer()),
                        n
                    ),)
                    {
                        (__tmp_119,) => {
                            let (__it, __inserted) =
                                Map::emplace(values.as_pointer(), &keys.decay().offset(5), || {
                                    (
                                        Rc::new(RefCell::new(copy_constructed(
                                            keys.decay().offset(5).clone(),
                                        ))),
                                        Rc::new(RefCell::new((__tmp_119.read()))),
                                    )
                                });
                            (
                                Rc::new(RefCell::new(__it)),
                                Rc::new(RefCell::new(__inserted)),
                            )
                        }
                    }
                }));
                assert!(
                    (temporary_calls_4.with(|rc| *rc.borrow()) == (before + 6)) && (index == 1)
                );
                assert!(
                    ({
                        (((((((*(*arrow.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*nested.borrow()).1.borrow()) as i32)
                                == (!(hit != 0) as i32)))
                            && (((*(*element.borrow()).1.borrow()) as i32)
                                == (!(hit != 0) as i32)))
                            && (((*(*get.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*deref.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*indirect.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                'loop_: for __begin2 in
                    Iterator::new(keys.decay(), keys.decay().offset((6_i64) as isize))
                {
                    let k: Value<i32> = Rc::new(RefCell::new(((__begin2.read()).read())));
                    assert!(
                        ((({ (*values.borrow_mut()).subscript(k.as_pointer(), || 0_i32) }).read())
                            == (if (hit != 0) {
                                42
                            } else {
                                if ((*k.borrow()) == 2) { 6 } else { 5 }
                            }))
                    );
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            let references: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let (__it, __inserted) = Map::emplace(
                                        references.as_pointer(),
                                        &key.as_pointer(),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    key.as_pointer().clone(),
                                                ))),
                                                Rc::new(RefCell::new({
                                                    let __v: Value<Held> = Rc::new(RefCell::new(
                                                        ZeroInitialization::zero_init(),
                                                    ));
                                                    Held::constructor_2(
                                                        __v.as_pointer(),
                                                        LvalueRef::bind(ordinary.as_pointer()),
                                                    );
                                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                                })),
                                            )
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                let mut __tmp_122: Option<Value<Temporary>>;
                                let mut __tmp_123: Option<Value<Temporary>>;
                                {
                                    match (if (choose != 0) {
                                        (field_ptr!(
                                            (*{
                                                __tmp_122 = Some(Rc::new(RefCell::new({
                                                    let __v: Value<Temporary> =
                                                        Rc::new(RefCell::new(
                                                            ZeroInitialization::zero_init(),
                                                        ));
                                                    Temporary::constructor_1(__v.as_pointer());
                                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                                })));
                                                &mut __tmp_122
                                            })
                                            .as_pointer(),
                                            n
                                        ))
                                    } else {
                                        (array_field_ptr!(
                                            (*{
                                                __tmp_123 = Some(Rc::new(RefCell::new({
                                                    let __v: Value<Temporary> =
                                                        Rc::new(RefCell::new(
                                                            ZeroInitialization::zero_init(),
                                                        ));
                                                    Temporary::constructor_1(__v.as_pointer());
                                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                                })));
                                                &mut __tmp_123
                                            })
                                            .as_pointer(),
                                            data
                                        )
                                        .offset((index.postfix_inc()) as isize))
                                    },)
                                    {
                                        (__tmp_121,) => {
                                            let (__it, __inserted) = Map::emplace(
                                                references.as_pointer(),
                                                &key.as_pointer(),
                                                || {
                                                    (
                                                        Rc::new(RefCell::new(copy_constructed(
                                                            key.as_pointer().clone(),
                                                        ))),
                                                        Rc::new(RefCell::new({
                                                            let __v: Value<Held> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Held::constructor_2(
                                                                __v.as_pointer(),
                                                                LvalueRef::bind(
                                                                    (__tmp_121).clone(),
                                                                ),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })),
                                                    )
                                                },
                                            );
                                            (
                                                Rc::new(RefCell::new(__it)),
                                                Rc::new(RefCell::new(__inserted)),
                                            )
                                        }
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript(key.as_pointer(), || {
                                                <Held>::default_constructed()
                                            })
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                (temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 }))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let owners: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            {
                                let __tmp_125: Value<Owner> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    match (({
                                        Owner::value({
                                            Owner::constructor_1(__tmp_125.as_pointer());
                                            __tmp_125.as_pointer()
                                        })
                                    }),)
                                    {
                                        (__tmp_124,) => {
                                            let (__it, __inserted) = Map::emplace(
                                                owners.as_pointer(),
                                                &key.as_pointer(),
                                                || {
                                                    (
                                                        Rc::new(RefCell::new(copy_constructed(
                                                            key.as_pointer().clone(),
                                                        ))),
                                                        Rc::new(RefCell::new({
                                                            let __v: Value<Held> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Held::constructor_2(
                                                                __v.as_pointer(),
                                                                LvalueRef::bind(
                                                                    (__tmp_124).clone(),
                                                                ),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })),
                                                    )
                                                },
                                            );
                                            (
                                                Rc::new(RefCell::new(__it)),
                                                Rc::new(RefCell::new(__inserted)),
                                            )
                                        }
                                    };
                                    value = (({
                                        (*owners.borrow_mut()).subscript(key.as_pointer(), || {
                                            <Held>::default_constructed()
                                        })
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!((value == 5));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    let move_only: Value<
        Map<
            i32,
            (
                Value<i32>,
                Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
            ),
        >,
    > = Rc::new(RefCell::new(Map::new()));
    let move_new: Value<(
        Value<
            BidirectionalIterator<(
                Value<i32>,
                Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
            )>,
        >,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_127: Value<Option<Value<Noncopy>>>;
        match ({
            __tmp_127 = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
                <Noncopy>::default(),
            )))));
            __tmp_127.as_pointer()
        },)
        {
            (__tmp_126,) => {
                let (__it, __inserted) =
                    Map::emplace(move_only.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new((
                                Rc::new(RefCell::new(
                                    __tmp_126
                                        .with_mut(|__v: &mut Option<Value<Noncopy>>| __v.take()),
                                )),
                                Rc::new(RefCell::new(7)),
                            ))),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    let move_hit: Value<(
        Value<
            BidirectionalIterator<(
                Value<i32>,
                Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
            )>,
        >,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let mut __tmp_129: Value<Option<Value<Noncopy>>>;
        match ({
            __tmp_129 = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
                <Noncopy>::default(),
            )))));
            __tmp_129.as_pointer()
        },)
        {
            (__tmp_128,) => {
                let (__it, __inserted) =
                    Map::emplace(move_only.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new((
                                Rc::new(RefCell::new(
                                    __tmp_128
                                        .with_mut(|__v: &mut Option<Value<Noncopy>>| __v.take()),
                                )),
                                Rc::new(RefCell::new(9)),
                            ))),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    assert!(({ (*(*move_new.borrow()).1.borrow()) && (!(*(*move_hit.borrow()).1.borrow())) }));
    assert!(
        ({
            (({
                (*(*(*Indirection::indirection(
                    ({ (*move_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                .0
                .borrow())
                .as_pointer()
            })
            .with(|__s| __s.n)
                == 5)
                && ((*(*(*Indirection::indirection(
                    ({ (*move_hit.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                .1
                .borrow())
                    == 7)
        })
    );
    let strings: Value<Map<i32, (Value<i32>, Value<Vec<i8>>)>> = Rc::new(RefCell::new(Map::new()));
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"value").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    {
        let (__it, __inserted) = Map::emplace(strings.as_pointer(), &key.as_pointer(), || {
            (
                Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                Rc::new(RefCell::new({
                    let mut __bytes = Ptr::<i8>::from_string_literal(b"original").to_c_bytes();
                    __bytes.push(0);
                    __bytes
                })),
            )
        });
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    let string_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match ({
            (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
            text.as_pointer()
        },)
        {
            (__tmp_130,) => {
                let (__it, __inserted) =
                    Map::emplace(strings.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                (__v.as_pointer()).write(
                                    (__tmp_130)
                                        .clone()
                                        .with_mut(|__v| std::mem::replace(__v, vec![0])),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    assert!(
        ({
            ((visits_1.with(|rc| *rc.borrow()) == 3) && (!(*(*string_hit.borrow()).1.borrow())))
                && (Ptr::<i8>::from_string_literal(b"value").with_c_str(|__s| {
                    (*text.borrow())[..(*text.borrow()).len().saturating_sub(1)] == *__s
                }))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    let string_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match ({
            (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
            text.as_pointer()
        },)
        {
            (__tmp_131,) => {
                let (__it, __inserted) =
                    Map::emplace(strings.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                (__v.as_pointer()).write(
                                    (__tmp_131)
                                        .clone()
                                        .with_mut(|__v| std::mem::replace(__v, vec![0])),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    assert!(
        ({
            ((visits_1.with(|rc| *rc.borrow()) == 4) && (*(*string_new.borrow()).1.borrow()))
                && (match ((*Indirection::indirection(
                    ({ (*string_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .as_pointer(),)
                {
                    (__tmp_132,) => Ptr::<i8>::from_string_literal(b"value").with_c_str(|__s| {
                        (*__tmp_132.upgrade().deref())
                            [..(*__tmp_132.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = made_0.with(|_| ());
    let _ = visits_1.with(|_| ());
    let _ = temporary_calls_4.with(|_| ());
    let _ = global_values_7.with(|_| ());
    let _ = global_key_8.with(|_| ());
    let _ = conditional_key_9.with(|_| ());
    let _ = owned_key_10.with(|_| ());
    let _ = global_a_11.with(|_| ());
    let _ = global_b_12.with(|_| ());
    let _ = global_choose_13.with(|_| ());
    let _ = global_temporary_14.with(|_| ());
    let _ = global_conditional_15.with(|_| ());
    let _ = global_owned_16.with(|_| ());
}
