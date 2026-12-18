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
    m: LvalueRef<Map<i32, (Value<i32>, Value<Item>)>>,
) -> LvalueRef<Map<i32, (Value<i32>, Value<Item>)>> {
    let m = m.as_pointer();
    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((m).clone());
}
pub fn place_3(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = n.as_pointer();
    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((n).clone());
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
        field!(this, data).write(Box::<[_]>::from([6, 7]));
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
        (field_ptr!(this, ptr)).write(Some(Rc::new(RefCell::new({
            let __v: Value<Temporary> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Temporary::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))));
    }
    pub fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.ptr.clone())).as_pointer(),
            n
        ));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Constructors)]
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
    pub static global_values_7: Value<Map<i32, (Value<i32>, Value<i32>)>> = {
        let __static: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new({
            let __v: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(Map::new());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_values_7.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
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
        temporary!(__tmp_2: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (
                (match temporary!(__tmp_2 = Rc::new(RefCell::new(({ make_temporary_5() })))) {
                    __tmp_1 => field_ptr!(__tmp_1, n),
                }),
            ) {
                (__tmp_0,) => {
                    let (__it, __inserted) = Map::emplace(
                        (global_values_7.with(|v| v.as_pointer()))
                            .bind_lvalue()
                            .as_pointer(),
                        &(global_key_8.with(|v| v.as_pointer())),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (global_key_8.with(|v| v.as_pointer())).clone(),
                                ))),
                                Rc::new(RefCell::new((__tmp_0.read()))),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }));
);
thread_local!(
    pub static global_conditional_15: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __v: Value<(
            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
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
                    (global_values_7.with(|v| v.as_pointer()))
                        .bind_lvalue()
                        .as_pointer(),
                    &(conditional_key_9.with(|v| v.as_pointer())),
                    || {
                        (
                            Rc::new(RefCell::new(copy_constructed(
                                (conditional_key_9.with(|v| v.as_pointer())).clone(),
                            ))),
                            Rc::new(RefCell::new((__tmp_3.read()))),
                        )
                    },
                );
                (__v.as_pointer()).write((
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                ))
            }
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static global_owned_16: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_7: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (field_ptr!(
                (*temporary!(
                    __tmp_7,
                    (__tmp_7.as_pointer()).write(Some(Rc::new(RefCell::new({
                        let __v: Value<Temporary> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Temporary::constructor_1(__v.as_pointer());
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }))))
                )
                .upgrade()
                .deref())
                .as_pointer(),
                n
            ),)
            {
                (__tmp_6,) => {
                    let (__it, __inserted) = Map::emplace(
                        (global_values_7.with(|v| v.as_pointer()))
                            .bind_lvalue()
                            .as_pointer(),
                        &(owned_key_10.with(|v| v.as_pointer())),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (owned_key_10.with(|v| v.as_pointer())).clone(),
                                ))),
                                Rc::new(RefCell::new((__tmp_6.read()))),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
                && ((*(*{
                    let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({
                                (*global_temporary_14.with(Value::clone).borrow())
                                    .0
                                    .as_pointer()
                            })
                            .bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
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
                && ((*(*{
                    let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({
                                (*global_owned_16.with(Value::clone).borrow())
                                    .0
                                    .as_pointer()
                            })
                            .bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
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
                && ((*(*{
                    let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({
                                (*global_conditional_15.with(Value::clone).borrow())
                                    .0
                                    .as_pointer()
                            })
                            .bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1))
                && (global_a_11.with(|rc| *rc.borrow()) == 0))
                && (global_b_12.with(|rc| *rc.borrow()) == 1)
        })
    );
    object!(m, (Map<i32, (Value<i32>, Value<Item>)>), |m| (m.clone())
        .write(Map::new()));
    let key: Value<i32> = Rc::new(RefCell::new(0));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (temporary!(__tmp_9 = Rc::new(RefCell::new(3))),) {
                (__tmp_8,) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind(counter.as_pointer()),
                                        (__tmp_8.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
        }
    };
    made_0.with(|rc| *rc.borrow_mut() = 0);
    object!(
        hit,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |hit| {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                ({ receiver_2(LvalueRef::bind(m.as_pointer())) }).as_pointer(),
                {
                    let __tmp_12 =
                        ({ place_3(LvalueRef::bind(counter.as_pointer())) }).as_pointer();
                    __tmp_12.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_12
                },
                temporary!(__tmp_14 = Rc::new(RefCell::new(2))),
            ) {
                (__tmp_10, __tmp_11, __tmp_13) => {
                    let (__it, __inserted) = Map::emplace(
                        ((__tmp_10).clone()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_11).clone()),
                                        (__tmp_13.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (hit.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            ((((*counter.borrow()) == 4) && (made_0.with(|rc| *rc.borrow()) == 0))
                && (visits_1.with(|rc| *rc.borrow()) == 2))
                && (!(*(*hit.borrow()).1.borrow()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        inserted,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |inserted| {
            temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                {
                    let __tmp_16 = counter.as_pointer();
                    __tmp_16.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_16
                },
                temporary!(__tmp_18 = Rc::new(RefCell::new(2))),
            ) {
                (__tmp_15, __tmp_17) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_15).clone()),
                                        (__tmp_17.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (inserted.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            (((*counter.borrow()) == 7) && (made_0.with(|rc| *rc.borrow()) == 1))
                && (*(*inserted.borrow()).1.borrow())
        })
    );
    object!(
        assigned,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |assigned| {
            temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                match ({ 9 }, counter.as_pointer()) {
                    (__tmp_21, __tmp_20) => {
                        __tmp_20.write(__tmp_21);
                        __tmp_20
                    }
                },
                temporary!(__tmp_23 = Rc::new(RefCell::new(2))),
            ) {
                (__tmp_19, __tmp_22) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_19).clone()),
                                        (__tmp_22.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (assigned.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            (((*counter.borrow()) == 9) && (made_0.with(|rc| *rc.borrow()) == 1))
                && (!(*(*assigned.borrow()).1.borrow()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        compound,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |compound| {
            temporary!(__tmp_28: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                match ({ 4 }, counter.as_pointer()) {
                    (__tmp_26, __tmp_25) => {
                        __tmp_25.with_mut(|__v| *__v = (*__v) + __tmp_26);
                        __tmp_25
                    }
                },
                temporary!(__tmp_28 = Rc::new(RefCell::new(2))),
            ) {
                (__tmp_24, __tmp_27) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_24).clone()),
                                        (__tmp_27.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (compound.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            (((*counter.borrow()) == 15) && (made_0.with(|rc| *rc.borrow()) == 2))
                && (*(*compound.borrow()).1.borrow())
        })
    );
    assert!(
        ({
            ({
                let __v: Value<Ptr<(Value<i32>, Value<Item>)>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        ({ (*inserted.borrow()).0.as_pointer() }).bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .with(|__s| (*(__s).1.borrow()).value)
                == 7)
                && ({
                    let __v: Value<Ptr<(Value<i32>, Value<Item>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*compound.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .with(|__s| (*(__s).1.borrow()).value)
                    == 15)
        })
    );
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    let mut index: i32 = 0;
    (*key.borrow_mut()).prefix_inc();
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (
                {
                    let __tmp_30 = array.decay().offset(index.postfix_inc());
                    __tmp_30.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_30
                },
                temporary!(__tmp_32 = Rc::new(RefCell::new(3))),
            ) {
                (__tmp_29, __tmp_31) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_29).clone()),
                                        (__tmp_31.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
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
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (
                match ({ 5 }, array.decay().offset(index.postfix_inc())) {
                    (__tmp_35, __tmp_34) => {
                        __tmp_34.write(__tmp_35);
                        __tmp_34
                    }
                },
                temporary!(__tmp_37 = Rc::new(RefCell::new(3))),
            ) {
                (__tmp_33, __tmp_36) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_33).clone()),
                                        (__tmp_36.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
        }
    };
    assert!(
        ({
            ((index == 2) && ((*array.borrow())[(1) as usize] == 8))
                && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (
                match ({ ((*counter.borrow()) + 1) }, counter.as_pointer()) {
                    (__tmp_40, __tmp_39) => {
                        __tmp_39.write(__tmp_40);
                        __tmp_39
                    }
                },
                temporary!(__tmp_42 = Rc::new(RefCell::new(3))),
            ) {
                (__tmp_38, __tmp_41) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_38).clone()),
                                        (__tmp_41.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
        }
    };
    assert!(({ ((*counter.borrow()) == 16) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let b: Value<i32> = Rc::new(RefCell::new(0));
    let mut choose: bool = false;
    {
        temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (
                if choose {
                    ({
                        let __tmp_44 = a.as_pointer();
                        __tmp_44.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_44
                    })
                } else {
                    ({
                        let __tmp_45 = b.as_pointer();
                        __tmp_45.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_45
                    })
                },
                temporary!(__tmp_47 = Rc::new(RefCell::new(3))),
            ) {
                (__tmp_43, __tmp_46) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_43).clone()),
                                        (__tmp_46.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 0) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    choose = true;
    {
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (
                if choose {
                    ({
                        let __tmp_49 = a.as_pointer();
                        __tmp_49.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_49
                    })
                } else {
                    ({
                        let __tmp_50 = b.as_pointer();
                        __tmp_50.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_50
                    })
                },
                temporary!(__tmp_52 = Rc::new(RefCell::new(3))),
            ) {
                (__tmp_48, __tmp_51) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_48).clone()),
                                        (__tmp_51.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 1) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (
                {
                    (*counter.borrow_mut()).postfix_inc();
                    counter.as_pointer()
                },
                temporary!(__tmp_55 = Rc::new(RefCell::new(3))),
            ) {
                (__tmp_53, __tmp_54) => {
                    let (__it, __inserted) = Map::emplace(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_53).clone()),
                                        (__tmp_54.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
        }
    };
    assert!(({ ((*counter.borrow()) == 17) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    object!(
        unsigned_map,
        (Map<i32, (Value<i32>, Value<u32>)>),
        |unsigned_map| (unsigned_map.clone()).write(Map::new())
    );
    let n: Value<u32> = Rc::new(RefCell::new(!0_u32));
    object!(
        wrapped,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
                Value<bool>
            )
        ),
        |wrapped| match (match ({ 1_u32 }, n.as_pointer()) {
            (__tmp_58, __tmp_57) => {
                __tmp_57.with_mut(|__v| *__v = (*__v).wrapping_add(__tmp_58));
                __tmp_57
            }
        },)
        {
            (__tmp_56,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (unsigned_map.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new((__tmp_56.read()))),
                            )
                        },
                    );
                    (wrapped.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            ((*n.borrow()) == 0_u32)
                && ((*(*{
                    let __v: Value<Ptr<(Value<i32>, Value<u32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*wrapped.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 0_u32)
        })
    );
    let bytes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([255_u8, 0_u8])));
    index = 0;
    (*key.borrow_mut()).prefix_inc();
    object!(
        narrowed,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
                Value<bool>
            )
        ),
        |narrowed| match (match ({ 2 }, bytes.decay().offset(index.postfix_inc())) {
            (__tmp_61, __tmp_60) => {
                __tmp_60.with_mut(|__v| *__v = (((*__v) as i32) + __tmp_61) as u8);
                __tmp_60
            }
        },)
        {
            (__tmp_59,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (unsigned_map.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new(((__tmp_59.read()) as u32))),
                            )
                        },
                    );
                    (narrowed.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            ((index == 1) && (((*bytes.borrow())[(0) as usize] as i32) == 1))
                && ((*(*{
                    let __v: Value<Ptr<(Value<i32>, Value<u32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*narrowed.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1_u32)
        })
    );
    object!(changed, (Map<i32, (Value<i32>, Value<i32>)>), |changed| {
        (changed.clone()).write(Map::new())
    });
    ({ (*changed.borrow_mut()).subscript((key.as_pointer()), || 0_i32) }).write(10);
    let effects: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        erased,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |erased| match ({
            Map::erase_key((changed.as_pointer()), &(key.as_pointer()));
            {
                let __tmp_63 = effects.as_pointer();
                __tmp_63.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_63
            }
        },)
        {
            (__tmp_62,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (changed.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new((__tmp_62.read()))),
                            )
                        },
                    );
                    (erased.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            (((*effects.borrow()) == 1) && (*(*erased.borrow()).1.borrow()))
                && ((*(*{
                    let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*erased.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1)
        })
    );
    object!(
        updated,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |updated| match ({
            ({ (*changed.borrow_mut()).subscript((key.as_pointer()), || 0_i32) }).with_mut(|__v| {
                __v.prefix_inc();
            });
            {
                let __tmp_65 = effects.as_pointer();
                __tmp_65.with_mut(|__v| {
                    __v.prefix_inc();
                });
                __tmp_65
            }
        },)
        {
            (__tmp_64,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (changed.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new((__tmp_64.read()))),
                            )
                        },
                    );
                    (updated.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            (((*effects.borrow()) == 2) && (!(*(*updated.borrow()).1.borrow())))
                && ((*(*{
                    let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*updated.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2)
        })
    );
    object!(
        pointers,
        (Map<i32, (Value<i32>, Value<Ptr<i32>>)>),
        |pointers| (pointers.clone()).write(Map::new())
    );
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(array.decay()));
    object!(
        pointer,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Ptr<i32>>)>>,
                Value<bool>
            )
        ),
        |pointer| match (match ({ 1 }, p.as_pointer()) {
            (__tmp_68, __tmp_67) => {
                __tmp_67.with_mut(|__v| *__v = (*__v).offset((__tmp_68 as isize)));
                __tmp_67
            }
        },)
        {
            (__tmp_66,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (pointers.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new((__tmp_66.read()))),
                            )
                        },
                    );
                    (pointer.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            ({ (*p.borrow()).clone() } == { array.decay().offset((1) as isize) })
                && ({
                    (*(*{
                        let __v: Value<Ptr<(Value<i32>, Value<Ptr<i32>>)>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(
                            Indirection::indirection(
                                ({ (*pointer.borrow()).0.as_pointer() }).bind_lvalue_const(),
                            )
                            .as_pointer(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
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
                object!(values, (Map<i32, (Value<i32>, Value<i32>)>), |values| {
                    (values.clone()).write(Map::new())
                });
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            ({ (*values.borrow_mut()).subscript((k.as_pointer()), || 0_i32) })
                                .write(42);
                        }
                    }
                }
                let moved: Value<i32> = Rc::new(RefCell::new(0));
                let forwarded: Value<i32> = Rc::new(RefCell::new(0));
                let xvalue: Value<i32> = Rc::new(RefCell::new(0));
                let lvalue: Value<i32> = Rc::new(RefCell::new(0));
                let assigned: Value<i32> = Rc::new(RefCell::new(0));
                let nested: Value<i32> = Rc::new(RefCell::new(0));
                object!(
                    r0,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |r0| match ({
                        let __tmp_70 = moved.as_pointer();
                        __tmp_70.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_70
                    },)
                    {
                        (__tmp_69,) => {
                            {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(0)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(0)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_69.read()))),
                                        )
                                    },
                                );
                                (r0.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    r1,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |r1| match ({
                        let __tmp_72 = forwarded.as_pointer();
                        __tmp_72.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_72
                    },)
                    {
                        (__tmp_71,) => {
                            {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(1)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(1)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_71.read()))),
                                        )
                                    },
                                );
                                (r1.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    r2,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |r2| match ({
                        let __tmp_74 = xvalue.as_pointer();
                        __tmp_74.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_74
                    },)
                    {
                        (__tmp_73,) => {
                            {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(2)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(2)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_73.read()))),
                                        )
                                    },
                                );
                                (r2.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    r3,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |r3| match ({
                        let __tmp_76 = lvalue.as_pointer();
                        __tmp_76.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_76
                    },)
                    {
                        (__tmp_75,) => {
                            {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(3)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(3)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_75.read()))),
                                        )
                                    },
                                );
                                (r3.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    r4,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |r4| match (match ({ 5 }, assigned.as_pointer()) {
                        (__tmp_79, __tmp_78) => {
                            __tmp_78.write(__tmp_79);
                            __tmp_78
                        }
                    },)
                    {
                        (__tmp_77,) => {
                            {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(4)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(4)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_77.read()))),
                                        )
                                    },
                                );
                                (r4.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    r5,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |r5| match (match ({ 1 }, nested.as_pointer()) {
                        (__tmp_82, __tmp_81) => {
                            __tmp_81.with_mut(|__v| *__v = (*__v) + __tmp_82);
                            __tmp_81
                        }
                    },)
                    {
                        (__tmp_80,) => {
                            {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(5)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(5)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_80.read()))),
                                        )
                                    },
                                );
                                (r5.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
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
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                    let __end2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let k: Value<i32> = Rc::new(RefCell::new(((*__begin2.borrow()).read())));
                        assert!(
                            ((({ (*values.borrow_mut()).subscript((k.as_pointer()), || 0_i32) })
                                .read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((*k.borrow()) == 4) { 5 } else { 1 }
                                }))
                        );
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
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(
                                selected,
                                (Map<i32, (Value<i32>, Value<Item>)>),
                                |selected| (selected.clone()).write(Map::new())
                            );
                            let keys: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                            if (hit != 0) {
                                {
                                    let __begin4: Value<Ptr<i32>> =
                                        Rc::new(RefCell::new(keys.decay()));
                                    let __end4: Value<Ptr<i32>> = Rc::new(RefCell::new(
                                        keys.decay().offset((3_i64) as isize),
                                    ));
                                    'loop_: for _ in Iterator::new(
                                        (__begin4.as_pointer()).bind_lvalue(),
                                        (__end4.as_pointer()).bind_lvalue_const(),
                                    ) {
                                        let k: Value<i32> =
                                            Rc::new(RefCell::new(((*__begin4.borrow()).read())));
                                        field!(
                                            ({
                                                (*selected.borrow_mut())
                                                    .subscript((k.as_pointer()), || {
                                                        <Item>::default_constructed()
                                                    })
                                            }),
                                            value
                                        )
                                        .write(42);
                                    }
                                }
                            }
                            let a: Value<i32> = Rc::new(RefCell::new(0));
                            let b: Value<i32> = Rc::new(RefCell::new(0));
                            let c: Value<i32> = Rc::new(RefCell::new(0));
                            let d: Value<i32> = Rc::new(RefCell::new(0));
                            let e: Value<i32> = Rc::new(RefCell::new(0));
                            let f: Value<i32> = Rc::new(RefCell::new(0));
                            object!(
                                prefix,
                                (
                                    (
                                        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                        Value<bool>
                                    )
                                ),
                                |prefix| {
                                    temporary!(__tmp_87: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    match (
                                        if (choose != 0) {
                                            ({
                                                let __tmp_84 = a.as_pointer();
                                                __tmp_84.with_mut(|__v| {
                                                    __v.prefix_inc();
                                                });
                                                __tmp_84
                                            })
                                        } else {
                                            ({
                                                let __tmp_85 = b.as_pointer();
                                                __tmp_85.with_mut(|__v| {
                                                    __v.prefix_inc();
                                                });
                                                __tmp_85
                                            })
                                        },
                                        temporary!(__tmp_87 = Rc::new(RefCell::new(2))),
                                    ) {
                                        (__tmp_83, __tmp_86) => {
                                            let (__it, __inserted) = Map::emplace(
                                                (selected.as_pointer()).bind_lvalue().as_pointer(),
                                                &(keys.decay().offset(0)),
                                                || {
                                                    (
                                                        Rc::new(RefCell::new(copy_constructed(
                                                            (keys.decay().offset(0)).clone(),
                                                        ))),
                                                        Rc::new(RefCell::new({
                                                            let __v: Value<Item> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Item::constructor_2(
                                                                __v.as_pointer(),
                                                                LvalueRef::bind((__tmp_83).clone()),
                                                                (__tmp_86.read()),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })),
                                                    )
                                                },
                                            );
                                            (prefix.clone()).write((
                                                Rc::new(RefCell::new(__it)),
                                                Rc::new(RefCell::new(__inserted)),
                                            ))
                                        }
                                    }
                                }
                            );
                            object!(
                                assignment,
                                (
                                    (
                                        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                        Value<bool>
                                    )
                                ),
                                |assignment| {
                                    temporary!(__tmp_94: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    match (
                                        if (choose != 0) {
                                            (match ({ 5 }, c.as_pointer()) {
                                                (__tmp_90, __tmp_89) => {
                                                    __tmp_89.write(__tmp_90);
                                                    __tmp_89
                                                }
                                            })
                                        } else {
                                            (match ({ 6 }, d.as_pointer()) {
                                                (__tmp_92, __tmp_91) => {
                                                    __tmp_91.write(__tmp_92);
                                                    __tmp_91
                                                }
                                            })
                                        },
                                        temporary!(__tmp_94 = Rc::new(RefCell::new(2))),
                                    ) {
                                        (__tmp_88, __tmp_93) => {
                                            let (__it, __inserted) = Map::emplace(
                                                (selected.as_pointer()).bind_lvalue().as_pointer(),
                                                &(keys.decay().offset(1)),
                                                || {
                                                    (
                                                        Rc::new(RefCell::new(copy_constructed(
                                                            (keys.decay().offset(1)).clone(),
                                                        ))),
                                                        Rc::new(RefCell::new({
                                                            let __v: Value<Item> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Item::constructor_2(
                                                                __v.as_pointer(),
                                                                LvalueRef::bind((__tmp_88).clone()),
                                                                (__tmp_93.read()),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })),
                                                    )
                                                },
                                            );
                                            (assignment.clone()).write((
                                                Rc::new(RefCell::new(__it)),
                                                Rc::new(RefCell::new(__inserted)),
                                            ))
                                        }
                                    }
                                }
                            );
                            object!(
                                compound,
                                (
                                    (
                                        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                        Value<bool>
                                    )
                                ),
                                |compound| {
                                    temporary!(__tmp_101: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    match (
                                        if (choose != 0) {
                                            (match ({ 1 }, e.as_pointer()) {
                                                (__tmp_97, __tmp_96) => {
                                                    __tmp_96
                                                        .with_mut(|__v| *__v = (*__v) + __tmp_97);
                                                    __tmp_96
                                                }
                                            })
                                        } else {
                                            (match ({ 2 }, f.as_pointer()) {
                                                (__tmp_99, __tmp_98) => {
                                                    __tmp_98
                                                        .with_mut(|__v| *__v = (*__v) + __tmp_99);
                                                    __tmp_98
                                                }
                                            })
                                        },
                                        temporary!(__tmp_101 = Rc::new(RefCell::new(2))),
                                    ) {
                                        (__tmp_95, __tmp_100) => {
                                            let (__it, __inserted) = Map::emplace(
                                                (selected.as_pointer()).bind_lvalue().as_pointer(),
                                                &(keys.decay().offset(2)),
                                                || {
                                                    (
                                                        Rc::new(RefCell::new(copy_constructed(
                                                            (keys.decay().offset(2)).clone(),
                                                        ))),
                                                        Rc::new(RefCell::new({
                                                            let __v: Value<Item> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Item::constructor_2(
                                                                __v.as_pointer(),
                                                                LvalueRef::bind((__tmp_95).clone()),
                                                                (__tmp_100.read()),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })),
                                                    )
                                                },
                                            );
                                            (compound.clone()).write((
                                                Rc::new(RefCell::new(__it)),
                                                Rc::new(RefCell::new(__inserted)),
                                            ))
                                        }
                                    }
                                }
                            );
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
                                    ({
                                        let __v: Value<Ptr<(Value<i32>, Value<Item>)>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        (__v.as_pointer()).write(
                                            Indirection::indirection(
                                                ({ (*prefix.borrow()).0.as_pointer() })
                                                    .bind_lvalue_const(),
                                            )
                                            .as_pointer(),
                                        );
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                    .with(|__s| (*(__s).1.borrow()).value)
                                        == (if (hit != 0) { 42 } else { 3 }))
                                })
                            );
                            assert!(
                                ({
                                    ({
                                        let __v: Value<Ptr<(Value<i32>, Value<Item>)>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        (__v.as_pointer()).write(
                                            Indirection::indirection(
                                                ({ (*assignment.borrow()).0.as_pointer() })
                                                    .bind_lvalue_const(),
                                            )
                                            .as_pointer(),
                                        );
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                    .with(|__s| (*(__s).1.borrow()).value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 7 } else { 8 }
                                        }))
                                })
                            );
                            assert!(
                                ({
                                    ({
                                        let __v: Value<Ptr<(Value<i32>, Value<Item>)>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        (__v.as_pointer()).write(
                                            Indirection::indirection(
                                                ({ (*compound.borrow()).0.as_pointer() })
                                                    .bind_lvalue_const(),
                                            )
                                            .as_pointer(),
                                        );
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                    .with(|__s| (*(__s).1.borrow()).value)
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
                object!(values, (Map<i32, (Value<i32>, Value<i32>)>), |values| {
                    (values.clone()).write(Map::new())
                });
                let keys: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((3_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            ({ (*values.borrow_mut()).subscript((k.as_pointer()), || 0_i32) })
                                .write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                object!(
                    member,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |member| {
                        temporary!(__tmp_104: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match ((match temporary!(
                            __tmp_104 = Rc::new(RefCell::new(({ make_temporary_5() })))
                        ) {
                            __tmp_103 => field_ptr!(__tmp_103, n),
                        }),)
                        {
                            (__tmp_102,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(0)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(0)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_102.read()))),
                                        )
                                    },
                                );
                                (member.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    nested,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |nested| {
                        temporary!(__tmp_107: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match ((match temporary!(
                            __tmp_107 = Rc::new(RefCell::new(({ make_nested_6() })))
                        ) {
                            __tmp_106 => field_ptr!(field_ptr!(__tmp_106, inner), n),
                        }),)
                        {
                            (__tmp_105,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(1)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(1)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_105.read()))),
                                        )
                                    },
                                );
                                (nested.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    element,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |element| {
                        temporary!(__tmp_110: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match ((match temporary!(
                            __tmp_110 = Rc::new(RefCell::new(({ make_temporary_5() })))
                        ) {
                            __tmp_109 => array_field_ptr!(__tmp_109, data),
                        })
                        .offset((index.postfix_inc()) as isize),)
                        {
                            (__tmp_108,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(2)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(2)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_108.read()))),
                                        )
                                    },
                                );
                                (element.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                assert!(
                    ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 3)) && (index == 1))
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
                        (((*(*{
                            let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            (__v.as_pointer()).write(
                                Indirection::indirection(
                                    ({ (*member.borrow()).0.as_pointer() }).bind_lvalue_const(),
                                )
                                .as_pointer(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                        .upgrade()
                        .deref())
                        .1
                        .borrow())
                            == (if (hit != 0) { 42 } else { 5 }))
                            && ((*(*{
                                let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                (__v.as_pointer()).write(
                                    Indirection::indirection(
                                        ({ (*nested.borrow()).0.as_pointer() }).bind_lvalue_const(),
                                    )
                                    .as_pointer(),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                            .upgrade()
                            .deref())
                            .1
                            .borrow())
                                == (if (hit != 0) { 42 } else { 5 })))
                            && ((*(*{
                                let __v: Value<Ptr<(Value<i32>, Value<i32>)>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                (__v.as_pointer()).write(
                                    Indirection::indirection(
                                        ({ (*element.borrow()).0.as_pointer() })
                                            .bind_lvalue_const(),
                                    )
                                    .as_pointer(),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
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
                            object!(
                                references,
                                (Map<i32, (Value<i32>, Value<Held>)>),
                                |references| (references.clone()).write(Map::new())
                            );
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __v: Value<(
                                        Value<BidirectionalIterator<(Value<i32>, Value<Held>)>>,
                                        Value<bool>,
                                    )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        let (__it, __inserted) = Map::emplace(
                                            (references.as_pointer()).bind_lvalue().as_pointer(),
                                            &(key.as_pointer()),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        (key.as_pointer()).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new({
                                                        let __v: Value<Held> =
                                                            Rc::new(RefCell::new(
                                                                ZeroInitialization::zero_init(),
                                                            ));
                                                        Held::constructor_2(
                                                            __v.as_pointer(),
                                                            LvalueRef::bind(ordinary.as_pointer()),
                                                        );
                                                        Rc::try_unwrap(__v)
                                                            .ok()
                                                            .unwrap()
                                                            .into_inner()
                                                    })),
                                                )
                                            },
                                        );
                                        (__v.as_pointer()).write((
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        ))
                                    };
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_113: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_115: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(
                                            Value<BidirectionalIterator<(Value<i32>, Value<Held>)>>,
                                            Value<bool>,
                                        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        match (if (choose != 0) {
                                            (match temporary!(
                                                __tmp_113 =
                                                    Rc::new(RefCell::new(({ make_nested_6() })))
                                            ) {
                                                __tmp_112 => {
                                                    field_ptr!(field_ptr!(__tmp_112, inner), n)
                                                }
                                            })
                                        } else {
                                            (match temporary!(
                                                __tmp_115 =
                                                    Rc::new(RefCell::new(({ make_temporary_5() })))
                                            ) {
                                                __tmp_114 => array_field_ptr!(__tmp_114, data),
                                            })
                                            .offset((index.postfix_inc()) as isize)
                                        },)
                                        {
                                            (__tmp_111,) => {
                                                let (__it, __inserted) = Map::emplace(
                                                    (references.as_pointer())
                                                        .bind_lvalue()
                                                        .as_pointer(),
                                                    &(key.as_pointer()),
                                                    || {
                                                        (
                                                            Rc::new(RefCell::new(
                                                                copy_constructed(
                                                                    (key.as_pointer()).clone(),
                                                                ),
                                                            )),
                                                            Rc::new(RefCell::new({
                                                                let __v: Value<Held > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                                                Held::constructor_2(
                                                                    __v.as_pointer(),
                                                                    LvalueRef::bind(
                                                                        (__tmp_111).clone(),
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
                                                (__v.as_pointer()).write((
                                                    Rc::new(RefCell::new(__it)),
                                                    Rc::new(RefCell::new(__inserted)),
                                                ))
                                            }
                                        };
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript((key.as_pointer()), || {
                                                <Held>::default_constructed()
                                            })
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(arrays, (Map<i32, (Value<i32>, Value<Held>)>), |arrays| {
                                (arrays.clone()).write(Map::new())
                            });
                            let ordinary_array: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([9, 10])));
                            if (hit != 0) {
                                {
                                    temporary!(__tmp_117: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        let __v: Value<(
                                            Value<BidirectionalIterator<(Value<i32>, Value<Held>)>>,
                                            Value<bool>,
                                        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        match (temporary!(__tmp_117 = Rc::new(RefCell::new(0))),) {
                                            (__tmp_116,) => {
                                                let (__it, __inserted) = Map::emplace(
                                                    (arrays.as_pointer())
                                                        .bind_lvalue()
                                                        .as_pointer(),
                                                    &(key.as_pointer()),
                                                    || {
                                                        (
                                                            Rc::new(RefCell::new(
                                                                copy_constructed(
                                                                    (key.as_pointer()).clone(),
                                                                ),
                                                            )),
                                                            Rc::new(RefCell::new({
                                                                let __v: Value<Held > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                                                Held::constructor_3(
                                                                    __v.as_pointer(),
                                                                    ordinary_array.decay(),
                                                                    (__tmp_116.read()),
                                                                );
                                                                Rc::try_unwrap(__v)
                                                                    .ok()
                                                                    .unwrap()
                                                                    .into_inner()
                                                            })),
                                                        )
                                                    },
                                                );
                                                (__v.as_pointer()).write((
                                                    Rc::new(RefCell::new(__it)),
                                                    Rc::new(RefCell::new(__inserted)),
                                                ))
                                            }
                                        };
                                    }
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            {
                                temporary!(__tmp_120: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_122: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_124: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(
                                            Value<BidirectionalIterator<(Value<i32>, Value<Held>)>>,
                                            Value<bool>,
                                        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        match (
                                            if (choose != 0) {
                                                (match temporary!(
                                                    __tmp_120 = Rc::new(RefCell::new(
                                                        ({ make_nested_6() })
                                                    ))
                                                ) {
                                                    __tmp_119 => array_field_ptr!(
                                                        field_ptr!(__tmp_119, inner),
                                                        data
                                                    ),
                                                })
                                            } else {
                                                (match temporary!(
                                                    __tmp_122 = Rc::new(RefCell::new(
                                                        ({ make_temporary_5() })
                                                    ))
                                                ) {
                                                    __tmp_121 => array_field_ptr!(__tmp_121, data),
                                                })
                                            },
                                            temporary!(__tmp_124 = Rc::new(RefCell::new(0))),
                                        ) {
                                            (__tmp_118, __tmp_123) => {
                                                let (__it, __inserted) = Map::emplace(
                                                    (arrays.as_pointer())
                                                        .bind_lvalue()
                                                        .as_pointer(),
                                                    &(key.as_pointer()),
                                                    || {
                                                        (
                                                            Rc::new(RefCell::new(
                                                                copy_constructed(
                                                                    (key.as_pointer()).clone(),
                                                                ),
                                                            )),
                                                            Rc::new(RefCell::new({
                                                                let __v: Value<Held > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                                                Held::constructor_3(
                                                                    __v.as_pointer(),
                                                                    (__tmp_118).clone(),
                                                                    (__tmp_123.read()),
                                                                );
                                                                Rc::try_unwrap(__v)
                                                                    .ok()
                                                                    .unwrap()
                                                                    .into_inner()
                                                            })),
                                                        )
                                                    },
                                                );
                                                (__v.as_pointer()).write((
                                                    Rc::new(RefCell::new(__it)),
                                                    Rc::new(RefCell::new(__inserted)),
                                                ))
                                            }
                                        };
                                    };
                                    value = (elem!(
                                        ({
                                            (*arrays.borrow_mut())
                                                .subscript((key.as_pointer()), || {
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
                                ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (value == (if (hit != 0) { 10 } else { 7 })))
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
                object!(values, (Map<i32, (Value<i32>, Value<i32>)>), |values| {
                    (values.clone()).write(Map::new())
                });
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            ({ (*values.borrow_mut()).subscript((k.as_pointer()), || 0_i32) })
                                .write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                object!(
                    arrow,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |arrow| {
                        temporary!(__tmp_126: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (field_ptr!(
                            (*temporary!(
                                __tmp_126,
                                (__tmp_126.as_pointer()).write(Some(Rc::new(RefCell::new({
                                    let __v: Value<Temporary> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Temporary::constructor_1(__v.as_pointer());
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer(),
                            n
                        ),)
                        {
                            (__tmp_125,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(0)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(0)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_125.read()))),
                                        )
                                    },
                                );
                                (arrow.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    nested,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |nested| {
                        temporary!(__tmp_128: Value<Option<Value<Nested>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (field_ptr!(
                            field_ptr!(
                                (*temporary!(
                                    __tmp_128,
                                    (__tmp_128.as_pointer()).write(Some(Rc::new(RefCell::new({
                                        let __v: Value<Nested> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        Nested::constructor_1(__v.as_pointer());
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }))))
                                )
                                .upgrade()
                                .deref())
                                .as_pointer(),
                                inner
                            ),
                            n
                        ),)
                        {
                            (__tmp_127,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(1)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(1)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_127.read()))),
                                        )
                                    },
                                );
                                (nested.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    element,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |element| {
                        temporary!(__tmp_130: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (array_field_ptr!(
                            (*temporary!(
                                __tmp_130,
                                (__tmp_130.as_pointer()).write(Some(Rc::new(RefCell::new({
                                    let __v: Value<Temporary> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Temporary::constructor_1(__v.as_pointer());
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer(),
                            data
                        )
                        .offset((index.postfix_inc()) as isize),)
                        {
                            (__tmp_129,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(2)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(2)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_129.read()))),
                                        )
                                    },
                                );
                                (element.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    get,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |get| {
                        temporary!(__tmp_132: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (field_ptr!(
                            (*temporary!(
                                __tmp_132,
                                (__tmp_132.as_pointer()).write(Some(Rc::new(RefCell::new({
                                    let __v: Value<Temporary> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Temporary::constructor_1(__v.as_pointer());
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer(),
                            n
                        ),)
                        {
                            (__tmp_131,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(3)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(3)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_131.read()))),
                                        )
                                    },
                                );
                                (get.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    deref,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |deref| {
                        temporary!(__tmp_134: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (field_ptr!(
                            ((*temporary!(
                                __tmp_134,
                                (__tmp_134.as_pointer()).write(Some(Rc::new(RefCell::new({
                                    let __v: Value<Temporary> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Temporary::constructor_1(__v.as_pointer());
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer()),
                            n
                        ),)
                        {
                            (__tmp_133,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(4)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(4)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_133.read()))),
                                        )
                                    },
                                );
                                (deref.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                object!(
                    indirect,
                    (
                        (
                            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                            Value<bool>
                        )
                    ),
                    |indirect| {
                        temporary!(__tmp_136: Value<Option<Value<Option<Value<Temporary>>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (field_ptr!(
                            ((*(*temporary!(
                                __tmp_136,
                                (__tmp_136.as_pointer()).write(Some(Rc::new(RefCell::new({
                                    let __v: Value<Option<Value<Temporary>>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    (__v.as_pointer()).write(Some(Rc::new(RefCell::new({
                                        let __v: Value<Temporary> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        Temporary::constructor_1(__v.as_pointer());
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }))));
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .as_pointer()),
                            n
                        ),)
                        {
                            (__tmp_135,) => {
                                let (__it, __inserted) = Map::emplace(
                                    (values.as_pointer()).bind_lvalue().as_pointer(),
                                    &(keys.decay().offset(5)),
                                    || {
                                        (
                                            Rc::new(RefCell::new(copy_constructed(
                                                (keys.decay().offset(5)).clone(),
                                            ))),
                                            Rc::new(RefCell::new((__tmp_135.read()))),
                                        )
                                    },
                                );
                                (indirect.clone()).write((
                                    Rc::new(RefCell::new(__it)),
                                    Rc::new(RefCell::new(__inserted)),
                                ))
                            }
                        }
                    }
                );
                assert!(
                    ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 6)) && (index == 1))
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
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                    let __end2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let k: Value<i32> = Rc::new(RefCell::new(((*__begin2.borrow()).read())));
                        assert!(
                            ((({ (*values.borrow_mut()).subscript((k.as_pointer()), || 0_i32) })
                                .read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((*k.borrow()) == 2) { 6 } else { 5 }
                                }))
                        );
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(
                                references,
                                (Map<i32, (Value<i32>, Value<Held>)>),
                                |references| (references.clone()).write(Map::new())
                            );
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __v: Value<(
                                        Value<BidirectionalIterator<(Value<i32>, Value<Held>)>>,
                                        Value<bool>,
                                    )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        let (__it, __inserted) = Map::emplace(
                                            (references.as_pointer()).bind_lvalue().as_pointer(),
                                            &(key.as_pointer()),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        (key.as_pointer()).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new({
                                                        let __v: Value<Held> =
                                                            Rc::new(RefCell::new(
                                                                ZeroInitialization::zero_init(),
                                                            ));
                                                        Held::constructor_2(
                                                            __v.as_pointer(),
                                                            LvalueRef::bind(ordinary.as_pointer()),
                                                        );
                                                        Rc::try_unwrap(__v)
                                                            .ok()
                                                            .unwrap()
                                                            .into_inner()
                                                    })),
                                                )
                                            },
                                        );
                                        (__v.as_pointer()).write((
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        ))
                                    };
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_138: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_139: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(
                                            Value<BidirectionalIterator<(Value<i32>, Value<Held>)>>,
                                            Value<bool>,
                                        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        match (if (choose != 0) {
                                            (field_ptr!(
                                                (*temporary!(
                                                    __tmp_138,
                                                    (__tmp_138.as_pointer()).write(Some(Rc::new(
                                                        RefCell::new({
                                                            let __v: Value<Temporary> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Temporary::constructor_1(
                                                                __v.as_pointer(),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })
                                                    )))
                                                )
                                                .upgrade()
                                                .deref())
                                                .as_pointer(),
                                                n
                                            ))
                                        } else {
                                            (array_field_ptr!(
                                                (*temporary!(
                                                    __tmp_139,
                                                    (__tmp_139.as_pointer()).write(Some(Rc::new(
                                                        RefCell::new({
                                                            let __v: Value<Temporary> =
                                                                Rc::new(RefCell::new(
                                                                    ZeroInitialization::zero_init(),
                                                                ));
                                                            Temporary::constructor_1(
                                                                __v.as_pointer(),
                                                            );
                                                            Rc::try_unwrap(__v)
                                                                .ok()
                                                                .unwrap()
                                                                .into_inner()
                                                        })
                                                    )))
                                                )
                                                .upgrade()
                                                .deref())
                                                .as_pointer(),
                                                data
                                            )
                                            .offset((index.postfix_inc()) as isize))
                                        },)
                                        {
                                            (__tmp_137,) => {
                                                let (__it, __inserted) = Map::emplace(
                                                    (references.as_pointer())
                                                        .bind_lvalue()
                                                        .as_pointer(),
                                                    &(key.as_pointer()),
                                                    || {
                                                        (
                                                            Rc::new(RefCell::new(
                                                                copy_constructed(
                                                                    (key.as_pointer()).clone(),
                                                                ),
                                                            )),
                                                            Rc::new(RefCell::new({
                                                                let __v: Value<Held > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                                                Held::constructor_2(
                                                                    __v.as_pointer(),
                                                                    LvalueRef::bind(
                                                                        (__tmp_137).clone(),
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
                                                (__v.as_pointer()).write((
                                                    Rc::new(RefCell::new(__it)),
                                                    Rc::new(RefCell::new(__inserted)),
                                                ))
                                            }
                                        };
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript((key.as_pointer()), || {
                                                <Held>::default_constructed()
                                            })
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(owners, (Map<i32, (Value<i32>, Value<Held>)>), |owners| {
                                (owners.clone()).write(Map::new())
                            });
                            {
                                temporary!(__tmp_141: Value<Owner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(
                                            Value<BidirectionalIterator<(Value<i32>, Value<Held>)>>,
                                            Value<bool>,
                                        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        match (({
                                            Owner::value(LvalueRef::bind(temporary!(
                                                __tmp_141,
                                                Owner::constructor_1(__tmp_141.as_pointer())
                                            )))
                                        })
                                        .as_pointer(),)
                                        {
                                            (__tmp_140,) => {
                                                let (__it, __inserted) = Map::emplace(
                                                    (owners.as_pointer())
                                                        .bind_lvalue()
                                                        .as_pointer(),
                                                    &(key.as_pointer()),
                                                    || {
                                                        (
                                                            Rc::new(RefCell::new(
                                                                copy_constructed(
                                                                    (key.as_pointer()).clone(),
                                                                ),
                                                            )),
                                                            Rc::new(RefCell::new({
                                                                let __v: Value<Held > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                                                Held::constructor_2(
                                                                    __v.as_pointer(),
                                                                    LvalueRef::bind(
                                                                        (__tmp_140).clone(),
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
                                                (__v.as_pointer()).write((
                                                    Rc::new(RefCell::new(__it)),
                                                    Rc::new(RefCell::new(__inserted)),
                                                ))
                                            }
                                        };
                                    };
                                    value = (({
                                        (*owners.borrow_mut()).subscript((key.as_pointer()), || {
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
    object!(
        move_only,
        (
            Map<
                i32,
                (
                    Value<i32>,
                    Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>
                ),
            >
        ),
        |move_only| (move_only.clone()).write(Map::new())
    );
    object!(
        move_new,
        (
            (
                Value<
                    BidirectionalIterator<(
                        Value<i32>,
                        Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>
                    )>,
                >,
                Value<bool>
            )
        ),
        |move_new| {
            temporary!(__tmp_143: Value<Option<Value<Noncopy>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_145: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_143,
                    (__tmp_143.as_pointer())
                        .write(Some(Rc::new(RefCell::new(<Noncopy>::default()))))
                ),
                temporary!(__tmp_145 = Rc::new(RefCell::new(7))),
            ) {
                (__tmp_142, __tmp_144) => {
                    let (__it, __inserted) = Map::emplace(
                        (move_only.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<(Value<Option<Value<Noncopy>>>, Value<i32>)> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    (__v.as_pointer()).write((
                                        Rc::new(RefCell::new(
                                            ({
                                                let __v: Value<Option<Value<Noncopy>>> = Rc::new(
                                                    RefCell::new(ZeroInitialization::zero_init()),
                                                );
                                                (__v.as_pointer()).write(__tmp_142.with_mut(
                                                    |__v: &mut Option<Value<Noncopy>>| __v.take(),
                                                ));
                                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                            }),
                                        )),
                                        Rc::new(RefCell::new((cpp_move!(__tmp_144)))),
                                    ));
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (move_new.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    object!(
        move_hit,
        (
            (
                Value<
                    BidirectionalIterator<(
                        Value<i32>,
                        Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>
                    )>,
                >,
                Value<bool>
            )
        ),
        |move_hit| {
            temporary!(__tmp_147: Value<Option<Value<Noncopy>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_149: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_147,
                    (__tmp_147.as_pointer())
                        .write(Some(Rc::new(RefCell::new(<Noncopy>::default()))))
                ),
                temporary!(__tmp_149 = Rc::new(RefCell::new(9))),
            ) {
                (__tmp_146, __tmp_148) => {
                    let (__it, __inserted) = Map::emplace(
                        (move_only.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<(Value<Option<Value<Noncopy>>>, Value<i32>)> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    (__v.as_pointer()).write((
                                        Rc::new(RefCell::new(
                                            ({
                                                let __v: Value<Option<Value<Noncopy>>> = Rc::new(
                                                    RefCell::new(ZeroInitialization::zero_init()),
                                                );
                                                (__v.as_pointer()).write(__tmp_146.with_mut(
                                                    |__v: &mut Option<Value<Noncopy>>| __v.take(),
                                                ));
                                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                            }),
                                        )),
                                        Rc::new(RefCell::new((cpp_move!(__tmp_148)))),
                                    ));
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (move_hit.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(({ (*(*move_new.borrow()).1.borrow()) && (!(*(*move_hit.borrow()).1.borrow())) }));
    assert!(
        ({
            (({
                (*(*(*{
                    let __v: Value<
                        Ptr<(
                            Value<i32>,
                            Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
                        )>,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*move_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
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
                && ((*(*(*{
                    let __v: Value<
                        Ptr<(
                            Value<i32>,
                            Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
                        )>,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*move_hit.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .borrow())
                .1
                .borrow())
                    == 7)
        })
    );
    object!(
        strings,
        (Map<i32, (Value<i32>, Value<Vec<i8>>)>),
        |strings| (strings.clone()).write(Map::new())
    );
    object!(text, (Vec<i8>), |text| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"value")).to_c_bytes();
        __bytes.push(0);
        (text.clone()).write(__bytes)
    });
    {
        let __v: Value<(
            Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let (__it, __inserted) = Map::emplace(
                (strings.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"original")).to_c_bytes();
                                __bytes.push(0);
                                (__v.as_pointer()).write(__bytes)
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                },
            );
            (__v.as_pointer()).write((
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            ))
        };
    };
    object!(
        string_hit,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
                Value<bool>
            )
        ),
        |string_hit| match ({
            (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
            text.as_pointer()
        },)
        {
            (__tmp_150,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (strings.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Vec<i8>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    (__v.as_pointer()).write(
                                        ((__tmp_150).clone())
                                            .with_mut(|__v| std::mem::replace(__v, vec![0])),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (string_hit.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            ((visits_1.with(|rc| *rc.borrow()) == 3) && (!(*(*string_hit.borrow()).1.borrow())))
                && ((Ptr::<i8>::from_string_literal(b"value")).with_c_str(|__s| {
                    (*text.borrow())[..(*text.borrow()).len().saturating_sub(1)] == *__s
                }))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        string_new,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
                Value<bool>
            )
        ),
        |string_new| match ({
            (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
            text.as_pointer()
        },)
        {
            (__tmp_151,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (strings.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Vec<i8>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    (__v.as_pointer()).write(
                                        ((__tmp_151).clone())
                                            .with_mut(|__v| std::mem::replace(__v, vec![0])),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (string_new.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    assert!(
        ({
            ((visits_1.with(|rc| *rc.borrow()) == 4) && (*(*string_new.borrow()).1.borrow()))
                && (match ((*{
                    let __v: Value<Ptr<(Value<i32>, Value<Vec<i8>>)>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*string_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
                .upgrade()
                .deref())
                .1
                .as_pointer(),)
                {
                    (__tmp_152,) => (Ptr::<i8>::from_string_literal(b"value")).with_c_str(|__s| {
                        (*__tmp_152.upgrade().deref())
                            [..(*__tmp_152.upgrade().deref()).len().saturating_sub(1)]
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
