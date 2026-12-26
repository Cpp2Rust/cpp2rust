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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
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
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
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
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Option<Value<Temporary>>,
}
impl Owner {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(Some(new_object::<Temporary, _, _>(())));
    }
    pub fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.ptr.clone())).as_pointer(),
            n
        ));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_pointer();
        field!(this, ptr)
            .write(field!(_a0, ptr).with_mut(|__v: &mut Option<Value<Temporary>>| __v.take()));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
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
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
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
        let __static: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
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
        let __args = { ({ make_temporary_5() }).n };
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
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        i32,
                        CxxAllocator<(Value<i32>, Value<i32>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
);
thread_local!(
    pub static global_conditional_15: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            if global_choose_13.with(|rc| *rc.borrow()) {
                (*(*global_a_11.with(Value::clone).borrow_mut()).prefix_inc())
            } else {
                (*(*global_b_12.with(Value::clone).borrow_mut()).prefix_inc())
            }
        };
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
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        i32,
                        CxxAllocator<(Value<i32>, Value<i32>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
);
thread_local!(
    pub static global_owned_16: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = {
                (*temporary!(
                    __tmp_0 = Rc::new(RefCell::new(Some(new_object::<Temporary, _, _>(()))))
                )
                .upgrade()
                .deref())
                .as_pointer()
                .with(|__s| __s.n)
            };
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
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            i32,
                            CxxAllocator<(Value<i32>, Value<i32>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        ((({
            (*global_temporary_14.with(Value::clone).borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            && ((({
                (*Indirection::indirection(
                    (({
                        (*global_temporary_14.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                            .bind_lvalue_const()
                    })
                    .as_pointer())
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 5))
    );
    assert!(
        ((({
            (*global_owned_16.with(Value::clone).borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            && ((({
                (*Indirection::indirection(
                    (({
                        (*global_owned_16.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                            .bind_lvalue_const()
                    })
                    .as_pointer())
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 5))
    );
    assert!(
        ((((({
            (*global_conditional_15.with(Value::clone).borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            && ((({
                (*Indirection::indirection(
                    (({
                        (*global_conditional_15.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                            .bind_lvalue_const()
                    })
                    .as_pointer())
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 1))
            && (global_a_11.with(|rc| *rc.borrow()) == 0))
            && (global_b_12.with(|rc| *rc.borrow()) == 1))
    );
    let m: Value<Map<i32, (Value<i32>, Value<Item>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    let key: Value<i32> = Rc::new(RefCell::new(0));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(counter.as_pointer()),
                <RvalueRef<i32>>::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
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
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    let __tmp_2 = ({ place_3(LvalueRef::bind(counter.as_pointer())) }).as_pointer();
                    __tmp_2.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_2
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) = Map::emplace(
                (({ receiver_2(LvalueRef::bind(m.as_pointer())) }).as_pointer())
                    .bind_lvalue()
                    .as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            ((((*counter.borrow()) == 4) && (made_0.with(|rc| *rc.borrow()) == 0))
                && (visits_1.with(|rc| *rc.borrow()) == 2))
                && (!(({ (*hit.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    let __tmp_4 = counter.as_pointer();
                    __tmp_4.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_4
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 7) && (made_0.with(|rc| *rc.borrow()) == 1))
                && (({ (*inserted.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())
        })
    );
    let assigned: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 9 }, counter.as_pointer()) {
                    (__tmp_7, __tmp_6) => {
                        __tmp_6.write(__tmp_7);
                        __tmp_6
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 9) && (made_0.with(|rc| *rc.borrow()) == 1))
                && (!(({ (*assigned.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    let compound: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 4 }, counter.as_pointer()) {
                    (__tmp_10, __tmp_9) => {
                        __tmp_9.with_mut(|__v| *__v = (*__v) + __tmp_10);
                        __tmp_9
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 15) && (made_0.with(|rc| *rc.borrow()) == 2))
                && (({ (*compound.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())
        })
    );
    assert!(
        ({
            (Indirection::indirection(
                (({ (*inserted.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                    .bind_lvalue_const(),
            )
            .as_pointer()
            .with(|__s| {
                (*((__s).1.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .value
            }) == 7)
                && (Indirection::indirection(
                    (({ (*compound.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                        .bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                }) == 15)
        })
    );
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    let mut index: i32 = 0;
    (*key.borrow_mut()).prefix_inc();
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    let __tmp_12 = array.decay().offset(index.postfix_inc());
                    __tmp_12.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_12
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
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
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 5 }, array.decay().offset(index.postfix_inc())) {
                    (__tmp_15, __tmp_14) => {
                        __tmp_14.write(__tmp_15);
                        __tmp_14
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        ({
            ((index == 2) && ((*array.borrow())[(1) as usize] == 8))
                && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    match ({ ((*counter.borrow()) + 1) }, counter.as_pointer()) {
                        (__tmp_18, __tmp_17) => {
                            __tmp_17.write(__tmp_18);
                            __tmp_17
                        }
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*counter.borrow()) == 16) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let b: Value<i32> = Rc::new(RefCell::new(0));
    let mut choose: bool = false;
    {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    ({
                        let __tmp_20 = a.as_pointer();
                        __tmp_20.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_20
                    })
                } else {
                    ({
                        let __tmp_21 = b.as_pointer();
                        __tmp_21.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_21
                    })
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 0) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    choose = true;
    {
        temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    ({
                        let __tmp_23 = a.as_pointer();
                        __tmp_23.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_23
                    })
                } else {
                    ({
                        let __tmp_24 = b.as_pointer();
                        __tmp_24.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_24
                    })
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 1) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    {
                        (*counter.borrow_mut()).postfix_inc();
                        counter.as_pointer()
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) = Map::emplace(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*counter.borrow()) == 17) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    let unsigned_map: Value<Map<i32, (Value<i32>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_unsigned_map = DestroyGuard::new(&unsigned_map);
    let n: Value<u32> = Rc::new(RefCell::new(!0_u32));
    let wrapped: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            {
                (*n.borrow_mut()) = { (*n.borrow()).wrapping_add(1_u32) };
                (*n.borrow())
            }
        };
        let (__it, __inserted) = Map::emplace(
            (unsigned_map.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        u32,
                        CxxAllocator<(Value<i32>, Value<u32>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((*n.borrow()) == 0_u32)
                && ((({
                    (*Indirection::indirection(
                        (({ (*wrapped.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                            .bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer()
                .read())
                    == 0_u32)
        })
    );
    let bytes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([255_u8, 0_u8])));
    index = 0;
    (*key.borrow_mut()).prefix_inc();
    let narrowed: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = ({
            match ({ 2 }, { bytes.decay().offset(index.postfix_inc()) }) {
                (__tmp_27, __tmp_28) => __tmp_28.with_mut(|__tmp_28| {
                    (*__tmp_28) = (((*__tmp_28) as i32) + __tmp_27) as u8;
                    (*__tmp_28)
                }),
            }
        } as u32);
        let (__it, __inserted) = Map::emplace(
            (unsigned_map.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        u32,
                        CxxAllocator<(Value<i32>, Value<u32>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((index == 1) && (((*bytes.borrow())[(0) as usize] as i32) == 1))
                && ((({
                    (*Indirection::indirection(
                        (({ (*narrowed.borrow()).0.as_pointer().bind_lvalue_const() })
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer()
                .read())
                    == 1_u32)
        })
    );
    let changed: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_changed = DestroyGuard::new(&changed);
    ({ (*changed.borrow_mut()).subscript((key.as_pointer()), || 0_i32) })
        .as_pointer()
        .write(10);
    let effects: Value<i32> = Rc::new(RefCell::new(0));
    let erased: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            {
                Map::erase_key((changed.as_pointer()), &(key.as_pointer()));
                (*(*effects.borrow_mut()).prefix_inc())
            }
        };
        let (__it, __inserted) = Map::emplace(
            (changed.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        i32,
                        CxxAllocator<(Value<i32>, Value<i32>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            (((*effects.borrow()) == 1)
                && (({ (*erased.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read()))
                && ((({
                    (*Indirection::indirection(
                        (({ (*erased.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                            .bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer()
                .read())
                    == 1)
        })
    );
    let updated: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            {
                ({ (*changed.borrow_mut()).subscript((key.as_pointer()), || 0_i32) })
                    .as_pointer()
                    .with_mut(|__v| {
                        __v.prefix_inc();
                    });
                (*(*effects.borrow_mut()).prefix_inc())
            }
        };
        let (__it, __inserted) = Map::emplace(
            (changed.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        i32,
                        CxxAllocator<(Value<i32>, Value<i32>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            (((*effects.borrow()) == 2)
                && (!(({ (*updated.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())))
                && ((({
                    (*Indirection::indirection(
                        (({ (*updated.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                            .bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer()
                .read())
                    == 2)
        })
    );
    let pointers: Value<Map<i32, (Value<i32>, Value<Ptr<i32>>)>> =
        Rc::new(RefCell::new(Map::new()));
    let _dtor_pointers = DestroyGuard::new(&pointers);
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(array.decay()));
    let pointer: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Ptr<i32>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            {
                (*p.borrow_mut()) += 1;
                (*p.borrow()).clone()
            }
        };
        let (__it, __inserted) = Map::emplace(
            (pointers.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Ptr<i32>,
                        CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ({ (*p.borrow()).clone() } == { array.decay().offset((1) as isize) })
                && ({
                    (({
                        (*Indirection::indirection(
                            (({ (*pointer.borrow()).0.as_pointer().bind_lvalue_const() })
                                .as_pointer())
                            .bind_lvalue_const(),
                        )
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .1
                        .as_pointer()
                        .bind_lvalue_const()
                    })
                    .as_pointer()
                    .read())
                } == { (*p.borrow()).clone() })
        })
    );
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let _dtor_values = DestroyGuard::new(&values);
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
                                .as_pointer()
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
                let r0: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { (*(*moved.borrow_mut()).prefix_inc()) };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(0)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(0)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r1: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { (*(*forwarded.borrow_mut()).prefix_inc()) };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(1)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(1)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r2: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { (*(*xvalue.borrow_mut()).prefix_inc()) };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(2)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(2)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r3: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { (*(*lvalue.borrow_mut()).prefix_inc()) };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(3)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(3)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r4: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = {
                        {
                            (*assigned.borrow_mut()) = 5;
                            (*assigned.borrow())
                        }
                    };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(4)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(4)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r5: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = {
                        {
                            (*nested.borrow_mut()) += 1;
                            (*nested.borrow())
                        }
                    };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(5)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(5)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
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
                    ((((((((({ (*r0.borrow()).1.as_pointer().bind_lvalue_const() })
                        .as_pointer()
                        .read()) as i32)
                        == (!(hit != 0) as i32))
                        && (((({ (*r1.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*r2.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*r3.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*r4.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*r5.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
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
                            let selected: Value<Map<i32, (Value<i32>, Value<Item>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_selected = DestroyGuard::new(&selected);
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
                                            })
                                            .as_pointer(),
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
                            let prefix: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            ({
                                                let __tmp_29 = a.as_pointer();
                                                __tmp_29.with_mut(|__v| {
                                                    __v.prefix_inc();
                                                });
                                                __tmp_29
                                            })
                                        } else {
                                            ({
                                                let __tmp_30 = b.as_pointer();
                                                __tmp_30.with_mut(|__v| {
                                                    __v.prefix_inc();
                                                });
                                                __tmp_30
                                            })
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(
                                            __tmp_31 = Rc::new(RefCell::new(2))
                                        )),
                                    );
                                    let (__it, __inserted) = Map::emplace(
                                        (selected.as_pointer()).bind_lvalue().as_pointer(),
                                        &(keys.decay().offset(0)),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    (keys.decay().offset(0)).clone(),
                                                ))),
                                                Rc::new(RefCell::new(map_emplace_constructed::<
                                                    Item,
                                                    CxxAllocator<(Value<i32>, Value<Item>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ))),
                                            )
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                }
                            }));
                            let assignment: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (match ({ 5 }, c.as_pointer()) {
                                                (__tmp_33, __tmp_32) => {
                                                    __tmp_32.write(__tmp_33);
                                                    __tmp_32
                                                }
                                            })
                                        } else {
                                            (match ({ 6 }, d.as_pointer()) {
                                                (__tmp_35, __tmp_34) => {
                                                    __tmp_34.write(__tmp_35);
                                                    __tmp_34
                                                }
                                            })
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(
                                            __tmp_36 = Rc::new(RefCell::new(2))
                                        )),
                                    );
                                    let (__it, __inserted) = Map::emplace(
                                        (selected.as_pointer()).bind_lvalue().as_pointer(),
                                        &(keys.decay().offset(1)),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    (keys.decay().offset(1)).clone(),
                                                ))),
                                                Rc::new(RefCell::new(map_emplace_constructed::<
                                                    Item,
                                                    CxxAllocator<(Value<i32>, Value<Item>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ))),
                                            )
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                }
                            }));
                            let compound: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                temporary!(__tmp_41: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (match ({ 1 }, e.as_pointer()) {
                                                (__tmp_38, __tmp_37) => {
                                                    __tmp_37
                                                        .with_mut(|__v| *__v = (*__v) + __tmp_38);
                                                    __tmp_37
                                                }
                                            })
                                        } else {
                                            (match ({ 2 }, f.as_pointer()) {
                                                (__tmp_40, __tmp_39) => {
                                                    __tmp_39
                                                        .with_mut(|__v| *__v = (*__v) + __tmp_40);
                                                    __tmp_39
                                                }
                                            })
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(
                                            __tmp_41 = Rc::new(RefCell::new(2))
                                        )),
                                    );
                                    let (__it, __inserted) = Map::emplace(
                                        (selected.as_pointer()).bind_lvalue().as_pointer(),
                                        &(keys.decay().offset(2)),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    (keys.decay().offset(2)).clone(),
                                                ))),
                                                Rc::new(RefCell::new(map_emplace_constructed::<
                                                    Item,
                                                    CxxAllocator<(Value<i32>, Value<Item>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ))),
                                            )
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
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
                                (((((({ (*prefix.borrow()).1.as_pointer().bind_lvalue_const() })
                                    .as_pointer()
                                    .read()) as i32)
                                    == (!(hit != 0) as i32))
                                    && (((({
                                        (*assignment.borrow()).1.as_pointer().bind_lvalue_const()
                                    })
                                    .as_pointer()
                                    .read()) as i32)
                                        == (!(hit != 0) as i32)))
                                    && (((({
                                        (*compound.borrow()).1.as_pointer().bind_lvalue_const()
                                    })
                                    .as_pointer()
                                    .read()) as i32)
                                        == (!(hit != 0) as i32)))
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        (({
                                            (*prefix.borrow()).0.as_pointer().bind_lvalue_const()
                                        })
                                        .as_pointer())
                                        .bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| {
                                        (*((__s).1.as_pointer().bind_lvalue_const())
                                            .as_pointer()
                                            .upgrade()
                                            .deref())
                                        .value
                                    }) == (if (hit != 0) { 42 } else { 3 }))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        (({
                                            (*assignment.borrow())
                                                .0
                                                .as_pointer()
                                                .bind_lvalue_const()
                                        })
                                        .as_pointer())
                                        .bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| {
                                        (*((__s).1.as_pointer().bind_lvalue_const())
                                            .as_pointer()
                                            .upgrade()
                                            .deref())
                                        .value
                                    }) == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 7 } else { 8 }
                                    }))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        (({
                                            (*compound.borrow()).0.as_pointer().bind_lvalue_const()
                                        })
                                        .as_pointer())
                                        .bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| {
                                        (*((__s).1.as_pointer().bind_lvalue_const())
                                            .as_pointer()
                                            .upgrade()
                                            .deref())
                                        .value
                                    }) == (if (hit != 0) {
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
                let _dtor_values = DestroyGuard::new(&values);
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
                                .as_pointer()
                                .write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                let member: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { ({ make_temporary_5() }).n };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(0)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(0)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let nested: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { ({ make_nested_6() }).inner.n };
                    let (__it, __inserted) = Map::emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        &(keys.decay().offset(1)),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed(
                                    (keys.decay().offset(1)).clone(),
                                ))),
                                Rc::new(RefCell::new(map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args))),
                            )
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let element: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_42: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = (array_elem!(
                            temporary!(__tmp_42 = Rc::new(RefCell::new(({ make_temporary_5() })))),
                            data,
                            index.postfix_inc()
                        )
                        .read());
                        let (__it, __inserted) = Map::emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            &(keys.decay().offset(2)),
                            || {
                                (
                                    Rc::new(RefCell::new(copy_constructed(
                                        (keys.decay().offset(2)).clone(),
                                    ))),
                                    Rc::new(RefCell::new(map_emplace_constructed::<
                                        i32,
                                        CxxAllocator<(Value<i32>, Value<i32>)>,
                                        _,
                                        _,
                                    >(
                                        __args
                                    ))),
                                )
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                assert!(
                    ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 3)) && (index == 1))
                );
                assert!(
                    (((((({ (*member.borrow()).1.as_pointer().bind_lvalue_const() })
                        .as_pointer()
                        .read()) as i32)
                        == (!(hit != 0) as i32))
                        && (((({ (*nested.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*element.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                );
                assert!(
                    ((((({
                        (*Indirection::indirection(
                            (({ (*member.borrow()).0.as_pointer().bind_lvalue_const() })
                                .as_pointer())
                            .bind_lvalue_const(),
                        )
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .1
                        .as_pointer()
                        .bind_lvalue_const()
                    })
                    .as_pointer()
                    .read())
                        == (if (hit != 0) { 42 } else { 5 }))
                        && ((({
                            (*Indirection::indirection(
                                (({ (*nested.borrow()).0.as_pointer().bind_lvalue_const() })
                                    .as_pointer())
                                .bind_lvalue_const(),
                            )
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .1
                            .as_pointer()
                            .bind_lvalue_const()
                        })
                        .as_pointer()
                        .read())
                            == (if (hit != 0) { 42 } else { 5 })))
                        && ((({
                            (*Indirection::indirection(
                                (({ (*element.borrow()).0.as_pointer().bind_lvalue_const() })
                                    .as_pointer())
                                .bind_lvalue_const(),
                            )
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .1
                            .as_pointer()
                            .bind_lvalue_const()
                        })
                        .as_pointer()
                        .read())
                            == (if (hit != 0) { 42 } else { 6 })))
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            let references: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_references = DestroyGuard::new(&references);
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(ordinary.as_pointer()),);
                                    let (__it, __inserted) = Map::emplace(
                                        (references.as_pointer()).bind_lvalue().as_pointer(),
                                        &(key.as_pointer()),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    (key.as_pointer()).clone(),
                                                ))),
                                                Rc::new(RefCell::new(map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<(Value<i32>, Value<Held>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ))),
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
                                temporary!(__tmp_44: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_46: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (<RvalueRef<i32>>::bind(if (choose != 0) {
                                            (match temporary!(
                                                __tmp_44 =
                                                    Rc::new(RefCell::new(({ make_nested_6() })))
                                            ) {
                                                __tmp_43 => {
                                                    field_ptr!(field_ptr!(__tmp_43, inner), n)
                                                }
                                            })
                                        } else {
                                            (match temporary!(
                                                __tmp_46 =
                                                    Rc::new(RefCell::new(({ make_temporary_5() })))
                                            ) {
                                                __tmp_45 => array_field_ptr!(__tmp_45, data),
                                            })
                                            .offset((index.postfix_inc()) as isize)
                                        }),);
                                        let (__it, __inserted) = Map::emplace(
                                            (references.as_pointer()).bind_lvalue().as_pointer(),
                                            &(key.as_pointer()),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        (key.as_pointer()).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new(
                                                        map_emplace_constructed::<
                                                            Held,
                                                            CxxAllocator<(Value<i32>, Value<Held>)>,
                                                            _,
                                                            _,
                                                        >(
                                                            __args
                                                        ),
                                                    )),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript((key.as_pointer()), || {
                                                <Held>::default_constructed()
                                            })
                                    })
                                    .as_pointer()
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
                            let arrays: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_arrays = DestroyGuard::new(&arrays);
                            let ordinary_array: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([9, 10])));
                            if (hit != 0) {
                                {
                                    let __args = {
                                        let __v: Value<Held> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        Held::constructor_3(
                                            __v.as_pointer(),
                                            ordinary_array.decay(),
                                            0,
                                        );
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    };
                                    let (__it, __inserted) = Map::emplace(
                                        (arrays.as_pointer()).bind_lvalue().as_pointer(),
                                        &(key.as_pointer()),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    (key.as_pointer()).clone(),
                                                ))),
                                                Rc::new(RefCell::new(map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<(Value<i32>, Value<Held>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ))),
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
                            {
                                temporary!(__tmp_48: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_50: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (
                                            if (choose != 0) {
                                                (match temporary!(
                                                    __tmp_48 = Rc::new(RefCell::new(
                                                        ({ make_nested_6() })
                                                    ))
                                                ) {
                                                    __tmp_47 => array_field_ptr!(
                                                        field_ptr!(__tmp_47, inner),
                                                        data
                                                    ),
                                                })
                                            } else {
                                                (match temporary!(
                                                    __tmp_50 = Rc::new(RefCell::new(
                                                        ({ make_temporary_5() })
                                                    ))
                                                ) {
                                                    __tmp_49 => array_field_ptr!(__tmp_49, data),
                                                })
                                            },
                                            <RvalueRef<i32>>::bind(temporary!(
                                                __tmp_51 = Rc::new(RefCell::new(0))
                                            )),
                                        );
                                        let (__it, __inserted) = Map::emplace(
                                            (arrays.as_pointer()).bind_lvalue().as_pointer(),
                                            &(key.as_pointer()),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        (key.as_pointer()).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new(
                                                        map_emplace_constructed::<
                                                            Held,
                                                            CxxAllocator<(Value<i32>, Value<Held>)>,
                                                            _,
                                                            _,
                                                        >(
                                                            __args
                                                        ),
                                                    )),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (elem!(
                                        ({
                                            (*arrays.borrow_mut())
                                                .subscript((key.as_pointer()), || {
                                                    <Held>::default_constructed()
                                                })
                                        })
                                        .as_pointer()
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
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let _dtor_values = DestroyGuard::new(&values);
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
                                .as_pointer()
                                .write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                let arrow: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_52: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = {
                            (*temporary!(
                                __tmp_52 =
                                    Rc::new(RefCell::new(Some(new_object::<Temporary, _, _>(()))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer()
                            .with(|__s| __s.n)
                        };
                        let (__it, __inserted) = Map::emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            &(keys.decay().offset(0)),
                            || {
                                (
                                    Rc::new(RefCell::new(copy_constructed(
                                        (keys.decay().offset(0)).clone(),
                                    ))),
                                    Rc::new(RefCell::new(map_emplace_constructed::<
                                        i32,
                                        CxxAllocator<(Value<i32>, Value<i32>)>,
                                        _,
                                        _,
                                    >(
                                        __args
                                    ))),
                                )
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let nested: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_53: Value<Option<Value<Nested>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = {
                            (*temporary!(
                                __tmp_53 =
                                    Rc::new(RefCell::new(Some(new_object::<Nested, _, _>(()))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer()
                            .with(|__s| __s.inner.n)
                        };
                        let (__it, __inserted) = Map::emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            &(keys.decay().offset(1)),
                            || {
                                (
                                    Rc::new(RefCell::new(copy_constructed(
                                        (keys.decay().offset(1)).clone(),
                                    ))),
                                    Rc::new(RefCell::new(map_emplace_constructed::<
                                        i32,
                                        CxxAllocator<(Value<i32>, Value<i32>)>,
                                        _,
                                        _,
                                    >(
                                        __args
                                    ))),
                                )
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let element: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_54: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = {
                            (array_elem!(
                                (*temporary!(
                                    __tmp_54 =
                                        Rc::new(RefCell::new(Some(new_object::<Temporary, _, _>(
                                            ()
                                        ))))
                                )
                                .upgrade()
                                .deref())
                                .as_pointer(),
                                data,
                                index.postfix_inc()
                            )
                            .read())
                        };
                        let (__it, __inserted) = Map::emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            &(keys.decay().offset(2)),
                            || {
                                (
                                    Rc::new(RefCell::new(copy_constructed(
                                        (keys.decay().offset(2)).clone(),
                                    ))),
                                    Rc::new(RefCell::new(map_emplace_constructed::<
                                        i32,
                                        CxxAllocator<(Value<i32>, Value<i32>)>,
                                        _,
                                        _,
                                    >(
                                        __args
                                    ))),
                                )
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let get: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_55: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = {
                            (*temporary!(
                                __tmp_55 =
                                    Rc::new(RefCell::new(Some(new_object::<Temporary, _, _>(()))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer()
                            .with(|__s| __s.n)
                        };
                        let (__it, __inserted) = Map::emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            &(keys.decay().offset(3)),
                            || {
                                (
                                    Rc::new(RefCell::new(copy_constructed(
                                        (keys.decay().offset(3)).clone(),
                                    ))),
                                    Rc::new(RefCell::new(map_emplace_constructed::<
                                        i32,
                                        CxxAllocator<(Value<i32>, Value<i32>)>,
                                        _,
                                        _,
                                    >(
                                        __args
                                    ))),
                                )
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let deref: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_56: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = {
                            ((*temporary!(
                                __tmp_56 =
                                    Rc::new(RefCell::new(Some(new_object::<Temporary, _, _>(()))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer()
                            .bind_lvalue())
                            .as_pointer()
                            .with(|__s| (__s).n)
                        };
                        let (__it, __inserted) = Map::emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            &(keys.decay().offset(4)),
                            || {
                                (
                                    Rc::new(RefCell::new(copy_constructed(
                                        (keys.decay().offset(4)).clone(),
                                    ))),
                                    Rc::new(RefCell::new(map_emplace_constructed::<
                                        i32,
                                        CxxAllocator<(Value<i32>, Value<i32>)>,
                                        _,
                                        _,
                                    >(
                                        __args
                                    ))),
                                )
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let indirect: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_58: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_57: Value<Option<Value<Option<Value<Temporary>>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = {
                            ((*((*temporary!(
                                __tmp_57 = Rc::new(RefCell::new(Some(new_object::<
                                    Option<Value<Temporary>>,
                                    _,
                                    _,
                                >(
                                    (
                                    <RvalueRef<Option<Value<Temporary>>>>::bind(temporary!(
                                        __tmp_58 = Rc::new(RefCell::new(Some(new_object::<
                                            Temporary,
                                            _,
                                            _,
                                        >(
                                            ()
                                        ))))
                                    )),
                                )
                                ))))
                            )
                            .upgrade()
                            .deref())
                            .as_pointer()
                            .bind_lvalue())
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .as_pointer()
                            .bind_lvalue())
                            .as_pointer()
                            .with(|__s| (__s).n)
                        };
                        let (__it, __inserted) = Map::emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            &(keys.decay().offset(5)),
                            || {
                                (
                                    Rc::new(RefCell::new(copy_constructed(
                                        (keys.decay().offset(5)).clone(),
                                    ))),
                                    Rc::new(RefCell::new(map_emplace_constructed::<
                                        i32,
                                        CxxAllocator<(Value<i32>, Value<i32>)>,
                                        _,
                                        _,
                                    >(
                                        __args
                                    ))),
                                )
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                assert!(
                    ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 6)) && (index == 1))
                );
                assert!(
                    ((((((((({ (*arrow.borrow()).1.as_pointer().bind_lvalue_const() })
                        .as_pointer()
                        .read()) as i32)
                        == (!(hit != 0) as i32))
                        && (((({ (*nested.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*element.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*get.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*deref.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
                        && (((({ (*indirect.borrow()).1.as_pointer().bind_lvalue_const() })
                            .as_pointer()
                            .read()) as i32)
                            == (!(hit != 0) as i32)))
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
                            let references: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_references = DestroyGuard::new(&references);
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(ordinary.as_pointer()),);
                                    let (__it, __inserted) = Map::emplace(
                                        (references.as_pointer()).bind_lvalue().as_pointer(),
                                        &(key.as_pointer()),
                                        || {
                                            (
                                                Rc::new(RefCell::new(copy_constructed(
                                                    (key.as_pointer()).clone(),
                                                ))),
                                                Rc::new(RefCell::new(map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<(Value<i32>, Value<Held>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ))),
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
                                temporary!(__tmp_59: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_60: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (<LvalueRef<i32>>::bind({
                                            if (choose != 0) {
                                                (field_ptr!(
                                                    (*temporary!(
                                                        __tmp_59 = Rc::new(RefCell::new(Some(
                                                            new_object::<Temporary, _, _>(())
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
                                                        __tmp_60 = Rc::new(RefCell::new(Some(
                                                            new_object::<Temporary, _, _>(())
                                                        )))
                                                    )
                                                    .upgrade()
                                                    .deref())
                                                    .as_pointer(),
                                                    data
                                                )
                                                .offset((index.postfix_inc()) as isize))
                                            }
                                        }),);
                                        let (__it, __inserted) = Map::emplace(
                                            (references.as_pointer()).bind_lvalue().as_pointer(),
                                            &(key.as_pointer()),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        (key.as_pointer()).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new(
                                                        map_emplace_constructed::<
                                                            Held,
                                                            CxxAllocator<(Value<i32>, Value<Held>)>,
                                                            _,
                                                            _,
                                                        >(
                                                            __args
                                                        ),
                                                    )),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript((key.as_pointer()), || {
                                                <Held>::default_constructed()
                                            })
                                    })
                                    .as_pointer()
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
                            let owners: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_owners = DestroyGuard::new(&owners);
                            {
                                temporary!(__tmp_61: Value<Owner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (<LvalueRef<Const<i32>>>::bind(
                                            ({
                                                Owner::value(LvalueRef::bind(temporary!(
                                                    __tmp_61,
                                                    Owner::constructor_1(__tmp_61.as_pointer())
                                                )))
                                            })
                                            .as_pointer(),
                                        ),);
                                        let (__it, __inserted) = Map::emplace(
                                            (owners.as_pointer()).bind_lvalue().as_pointer(),
                                            &(key.as_pointer()),
                                            || {
                                                (
                                                    Rc::new(RefCell::new(copy_constructed(
                                                        (key.as_pointer()).clone(),
                                                    ))),
                                                    Rc::new(RefCell::new(
                                                        map_emplace_constructed::<
                                                            Held,
                                                            CxxAllocator<(Value<i32>, Value<Held>)>,
                                                            _,
                                                            _,
                                                        >(
                                                            __args
                                                        ),
                                                    )),
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (({
                                        (*owners.borrow_mut()).subscript((key.as_pointer()), || {
                                            <Held>::default_constructed()
                                        })
                                    })
                                    .as_pointer()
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
    let _dtor_move_only = DestroyGuard::new(&move_only);
    let move_new: Value<(
        Value<
            BidirectionalIterator<(
                Value<i32>,
                Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
            )>,
        >,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_62: Value<Option<Value<Noncopy>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <RvalueRef<Option<Value<Noncopy>>>>::bind(temporary!(
                    __tmp_62 = Rc::new(RefCell::new(Some(new_object::<Noncopy, _, _>(()))))
                )),
                <RvalueRef<i32>>::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(7)))),
            );
            let (__it, __inserted) = Map::emplace(
                (move_only.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            (Value<Option<Value<Noncopy>>>, Value<i32>),
                            CxxAllocator<(
                                Value<i32>,
                                Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
                            )>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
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
        temporary!(__tmp_64: Value<Option<Value<Noncopy>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <RvalueRef<Option<Value<Noncopy>>>>::bind(temporary!(
                    __tmp_64 = Rc::new(RefCell::new(Some(new_object::<Noncopy, _, _>(()))))
                )),
                <RvalueRef<i32>>::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(9)))),
            );
            let (__it, __inserted) = Map::emplace(
                (move_only.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            (Value<Option<Value<Noncopy>>>, Value<i32>),
                            CxxAllocator<(
                                Value<i32>,
                                Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
                            )>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ((({ (*move_new.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            && (!(({ (*move_hit.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())))
    );
    assert!(
        ((({
            (*({
                (*({
                    (*Indirection::indirection(
                        (({ (*move_new.borrow()).0.as_pointer().bind_lvalue_const() })
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer()
                .upgrade()
                .deref())
                .0
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .upgrade()
            .deref())
            .as_pointer()
        })
        .with(|__s| __s.n)
            == 5)
            && ((({
                (*({
                    (*Indirection::indirection(
                        (({ (*move_hit.borrow()).0.as_pointer().bind_lvalue_const() })
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 7))
    );
    let strings: Value<Map<i32, (Value<i32>, Value<Vec<i8>>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_strings = DestroyGuard::new(&strings);
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"value")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let __args = (Ptr::<i8>::from_string_literal(b"original"),);
        let (__it, __inserted) = Map::emplace(
            (strings.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Vec<i8>,
                        CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    let string_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = (<RvalueRef<Vec<i8>>>::bind({
            {
                (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
                text.as_pointer()
            }
        }),);
        let (__it, __inserted) = Map::emplace(
            (strings.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Vec<i8>,
                        CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((visits_1.with(|rc| *rc.borrow()) == 3)
                && (!(({ (*string_hit.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())))
                && ((Ptr::<i8>::from_string_literal(b"value")).with_c_str(|__s| {
                    (*text.borrow())[..(*text.borrow()).len().saturating_sub(1)] == *__s
                }))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    let string_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = (<RvalueRef<Vec<i8>>>::bind({
            {
                (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
                text.as_pointer()
            }
        }),);
        let (__it, __inserted) = Map::emplace(
            (strings.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Vec<i8>,
                        CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((visits_1.with(|rc| *rc.borrow()) == 4)
                && (({ (*string_new.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read()))
                && (match (({
                    (*Indirection::indirection(
                        (({ (*string_new.borrow()).0.as_pointer().bind_lvalue_const() })
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer(),)
                {
                    (__tmp_66,) => (Ptr::<i8>::from_string_literal(b"value")).with_c_str(|__s| {
                        (*__tmp_66.upgrade().deref())
                            [..(*__tmp_66.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })
        })
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(), OrphanRuleMarker> for Temporary {
    fn construct_from(p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Temporary::constructor_1(__p.clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Item
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Item::constructor_2(
                __p.clone(),
                LvalueRef::bind((args_2).clone()),
                (args_3.read()),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<i32>,),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (RvalueRef<i32>,),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (Ptr<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (Ptr<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_3(__p.clone(), (args_2).clone(), (args_3.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Nested {
    fn construct_from(p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Nested::constructor_1(__p.clone());
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Option<Value<Temporary>>>,), OrphanRuleMarker>
    for Option<Value<Temporary>>
{
    fn construct_from(
        p: Ptr<Option<Value<Temporary>>>,
        __args: (RvalueRef<Option<Value<Temporary>>>,),
    ) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Option<Value<Temporary>>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Option<Value<Temporary>>| __v.take()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<Const<i32>>,),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(
            Value<i32>,
            Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
        )>,
        (RvalueRef<Option<Value<Noncopy>>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<Option<Value<Noncopy>>>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<
            CxxAllocator<(
                Value<i32>,
                Value<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
            )>,
        >,
        p: Ptr<(Value<Option<Value<Noncopy>>>, Value<i32>)>,
        __args: (RvalueRef<Option<Value<Noncopy>>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p =
                ((p).to_any()).reinterpret_cast::<(Value<Option<Value<Noncopy>>>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((cpp_move!(args_2)))),
                Rc::new(RefCell::new((cpp_move!(args_3)))),
            ));
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Noncopy {
    fn construct_from(p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(<Self>::default());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
        (Ptr<i8>,),
        OrphanRuleMarker,
    > for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
        p: Ptr<Vec<i8>>,
        __args: (Ptr<i8>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
        (RvalueRef<Vec<i8>>,),
        OrphanRuleMarker,
    > for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(((args).clone()).with_mut(|__v| std::mem::replace(__v, vec![0])));
            __p
        });
    }
}
impl Constructor<()> for Item {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Held {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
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
