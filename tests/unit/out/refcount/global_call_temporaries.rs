extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn read_0(value: Ptr<i32>) -> i32 {
    return (value.read());
}
thread_local!(
    pub static selected_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new({
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                read_0(
                    ({
                        temporary!(__tmp_0 = Rc::new(RefCell::new(0)));
                        temporary!(__tmp_1 = Rc::new(RefCell::new(0)));
                        if LessThanComparable::is_less(
                            __tmp_0.as_pointer().clone().bind_lvalue_const(),
                            __tmp_1.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            __tmp_0.as_pointer()
                        } else {
                            __tmp_1.as_pointer()
                        }
                    }),
                )
            })
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(selected_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static x_2: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(x_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static y_3: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(y_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static assigned_4: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new({
            temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                {
                    let __rhs = {
                        temporary!(__tmp_2 = Rc::new(RefCell::new(6)));
                        temporary!(__tmp_3 = Rc::new(RefCell::new(5)));
                        (if LessThanComparable::is_less(
                            __tmp_2.as_pointer().clone().bind_lvalue_const(),
                            __tmp_3.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            __tmp_2.as_pointer()
                        } else {
                            __tmp_3.as_pointer()
                        }
                        .read())
                    };
                    x_2.with(|rc| *rc.borrow_mut() = __rhs)
                };
                x_2.with(|rc| *rc.borrow())
            })
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(assigned_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static accumulated_5: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new({
            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                {
                    let __rhs = {
                        temporary!(__tmp_4 = Rc::new(RefCell::new(1)));
                        temporary!(__tmp_5 = Rc::new(RefCell::new(2)));
                        (if LessThanComparable::is_less(
                            __tmp_4.as_pointer().clone().bind_lvalue_const(),
                            __tmp_5.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            __tmp_5.as_pointer()
                        } else {
                            __tmp_4.as_pointer()
                        }
                        .read())
                    };
                    y_3.with(|rc| *rc.borrow_mut() += __rhs)
                };
                y_3.with(|rc| *rc.borrow())
            })
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(accumulated_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static call_assigned_6: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new({
            temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __rhs = ({
                    temporary!(__tmp_6 = Rc::new(RefCell::new(5)));
                    read_0(__tmp_6.as_pointer())
                });
                {
                    let __rhs = __rhs;
                    x_2.with(|rc| *rc.borrow_mut() = __rhs)
                };
                x_2.with(|rc| *rc.borrow())
            })
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(call_assigned_6.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
pub fn read_array_7(value: Ptr<i32>) -> i32 {
    return (elem!(value, 0).read());
}
pub fn read_record_8(value: Ptr<Item>) -> i32 {
    return value.with(|__s| __s.value);
}
thread_local!(
    pub static aggregate_selected_9: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new({
            temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(Box::new([{
                        temporary!(__tmp_8 = Rc::new(RefCell::new(4)));
                        temporary!(__tmp_9 = Rc::new(RefCell::new(3)));
                        (if LessThanComparable::is_less(
                            __tmp_8.as_pointer().clone().bind_lvalue_const(),
                            __tmp_9.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            __tmp_8.as_pointer()
                        } else {
                            __tmp_9.as_pointer()
                        }
                        .read())
                    },])))
                );
                read_array_7(__tmp_7.decay())
            }) + ({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new(Item {
                        value: {
                            temporary!(__tmp_11 = Rc::new(RefCell::new(5)));
                            temporary!(__tmp_12 = Rc::new(RefCell::new(6)));
                            (if LessThanComparable::is_less(
                                __tmp_11.as_pointer().clone().bind_lvalue_const(),
                                __tmp_12.as_pointer().clone().bind_lvalue_const(),
                            ) {
                                __tmp_12.as_pointer()
                            } else {
                                __tmp_11.as_pointer()
                            }
                            .read())
                        },
                    }))
                );
                read_record_8(__tmp_10.as_pointer())
            }))
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(aggregate_selected_9.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static left_10: Value<u64> = {
        let __static: Value<u64> = Rc::new(RefCell::new(3_u64));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(left_10.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static right_11: Value<usize> = {
        let __static: Value<usize> = Rc::new(RefCell::new(7_usize));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(right_11.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static mapped_selected_12: Value<usize> = {
        temporary!(__tmp_13: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __static: Value<usize> = Rc::new(RefCell::new(
                (({
                    temporary!(
                        __tmp_13 = Rc::new(RefCell::new((right_11.with(|rc| *rc.borrow()) as u64)))
                    );
                    (if LessThanComparable::is_less(
                        __tmp_13.as_pointer().clone().bind_lvalue_const(),
                        left_10.with(|v| v.as_pointer()).clone().bind_lvalue_const(),
                    ) {
                        __tmp_13.as_pointer()
                    } else {
                        left_10.with(|v| v.as_pointer())
                    }
                    .read())
                }) as usize),
            ));
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(mapped_selected_12.with(Value::clone).as_pointer())
            });
            __static
        }
    };
);
pub fn get_13() -> usize {
    return value_14.with(|rc| *rc.borrow());
}
thread_local!(
    static value_14: Value<usize> = {
        temporary!(__tmp_14: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __static: Value<usize> = Rc::new(RefCell::new(
                (({
                    temporary!(
                        __tmp_14 = Rc::new(RefCell::new((right_11.with(|rc| *rc.borrow()) as u64)))
                    );
                    (if LessThanComparable::is_less(
                        left_10.with(|v| v.as_pointer()).clone().bind_lvalue_const(),
                        __tmp_14.as_pointer().clone().bind_lvalue_const(),
                    ) {
                        __tmp_14.as_pointer()
                    } else {
                        left_10.with(|v| v.as_pointer())
                    }
                    .read())
                }) as usize),
            ));
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(value_14.with(Value::clone).as_pointer())
            });
            __static
        }
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((selected_1.with(|rc| *rc.borrow()) == 0));
    assert!((assigned_4.with(|rc| *rc.borrow()) == 5));
    assert!((accumulated_5.with(|rc| *rc.borrow()) == 2));
    assert!((call_assigned_6.with(|rc| *rc.borrow()) == 5));
    assert!((aggregate_selected_9.with(|rc| *rc.borrow()) == 9));
    assert!((aggregate_static_15.with(|rc| *rc.borrow()) == 17));
    assert!((mapped_selected_12.with(|rc| *rc.borrow()) == 3_usize));
    assert!((({ get_13() }) == 7_usize));
    return 0;
}
thread_local!(
    static aggregate_static_15: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new({
            temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                temporary!(
                    __tmp_15 = Rc::new(RefCell::new(Box::new([(match (
                        temporary!(__tmp_17 = Rc::new(RefCell::new(7))),
                        temporary!(__tmp_19 = Rc::new(RefCell::new(8))),
                    ) {
                        (__tmp_16, __tmp_18) => {
                            if LessThanComparable::is_less(
                                (__tmp_16).clone().clone().bind_lvalue_const(),
                                (__tmp_18).clone().clone().bind_lvalue_const(),
                            ) {
                                (__tmp_18).clone()
                            } else {
                                (__tmp_16).clone()
                            }
                        }
                    }
                    .read()),])))
                );
                read_array_7(__tmp_15.decay())
            }) + ({
                temporary!(
                    __tmp_20 = Rc::new(RefCell::new(Item {
                        value: (match (
                            temporary!(__tmp_22 = Rc::new(RefCell::new(9))),
                            temporary!(__tmp_24 = Rc::new(RefCell::new(10))),
                        ) {
                            (__tmp_21, __tmp_23) => {
                                if LessThanComparable::is_less(
                                    (__tmp_23).clone().clone().bind_lvalue_const(),
                                    (__tmp_21).clone().clone().bind_lvalue_const(),
                                ) {
                                    (__tmp_23).clone()
                                } else {
                                    (__tmp_21).clone()
                                }
                            }
                        }
                        .read()),
                    }))
                );
                read_record_8(__tmp_20.as_pointer())
            }))
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(aggregate_static_15.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn __cpp2rust_init_globals() {
    let _ = selected_1.with(|_| ());
    let _ = x_2.with(|_| ());
    let _ = y_3.with(|_| ());
    let _ = assigned_4.with(|_| ());
    let _ = accumulated_5.with(|_| ());
    let _ = call_assigned_6.with(|_| ());
    let _ = aggregate_selected_9.with(|_| ());
    let _ = left_10.with(|_| ());
    let _ = right_11.with(|_| ());
    let _ = mapped_selected_12.with(|_| ());
}
