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
        Tracked::constructor_1(__return.clone(), this.with(|__s| __s.id));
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
            let __tmp_0: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_1: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                ({ Source::to_Tracked((__lhs).clone(), __tmp_0.as_pointer()) });
                ({ Source::to_Tracked((__rhs).clone(), __tmp_1.as_pointer()) });
                operator_lt_5(__tmp_0.as_pointer(), __tmp_1.as_pointer())
            })
        }
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write({
            let __tmp_2: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_3: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                ({ Source::to_Tracked((__lhs).clone(), __tmp_2.as_pointer()) });
                ({ Source::to_Tracked((__rhs).clone(), __tmp_3.as_pointer()) });
                operator_add_6(__tmp_2.as_pointer(), __tmp_3.as_pointer())
            })
        });
    },
);
pub fn operator_lt_5(left: Ptr<Tracked>, right: Ptr<Tracked>) -> bool {
    return ({ left.with(|__s| __s.id) } < { right.with(|__s| __s.id) });
}
pub fn operator_add_6(left: Ptr<Tracked>, right: Ptr<Tracked>) -> i32 {
    return ({ left.with(|__s| __s.id) } + { right.with(|__s| __s.id) });
}
pub fn make_7(__return: Ptr<Tracked>, mut id: i32) {
    Tracked::constructor_1(__return.clone(), id);
    return;
}
pub fn id_of_8(tracked: Ptr<Tracked>) -> i32 {
    return tracked.with(|__s| __s.id);
}
pub fn identity_9(tracked: Ptr<Tracked>) -> Ptr<Tracked> {
    return (tracked).clone();
}
pub fn same_10(value: Ptr<i32>) -> Ptr<i32> {
    return (value).clone();
}
pub fn test_11() {
    ({ reset_3() });
    let mut seen: i32 = {
        let mut __tmp_4: Value<i32>;
        (({
            __tmp_4 = Rc::new(RefCell::new(5));
            same_10(__tmp_4.as_pointer())
        })
        .read())
    };
    assert!((seen == 5));
    {
        let mut __tmp_5: Value<i32>;
        seen = (({
            __tmp_5 = Rc::new(RefCell::new((2.5_f64 as i32)));
            same_10(__tmp_5.as_pointer())
        })
        .read())
    };
    assert!((seen == 2));
    let mut alive: bool = ({
        let __tmp_6: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_6.as_pointer(), 1);
            id_of_8(__tmp_6.as_pointer())
        }) == 1)
    }) && (({ count_4() }) == 0);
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
        alive = ({
            let mut __tmp_7: Value<Tracked>;
            (({
                __tmp_7 = Rc::new(RefCell::new((*local.borrow()).clone()));
                id_of_8(__tmp_7.as_pointer())
            }) == 7)
        }) && (({ count_4() }) == 1);
        assert!(
            ((alive) && (({ count_4() }) == 2))
                && (({
                    let __idx0 = (1) as usize;
                    destroyed_0.with(|rc| rc.borrow()[__idx0])
                }) == 7)
        );
    }
}
pub fn test_12() {
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_8: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            Tracked::constructor_1(__tmp_8.as_pointer(), 1);
            __tmp_8.as_pointer()
        }
        .with(|__s| __s.id)
    };
    assert!((id == 1) && (({ count_4() }) == 1));
    let mut alive: bool = ({
        let __tmp_9: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::get({
                ({ make_7(__tmp_9.as_pointer(), 2) });
                __tmp_9.as_pointer()
            })
        }) == 2)
    }) && (({ count_4() }) == 1);
    assert!(alive);
    assert!(
        (({ count_4() }) == 2)
            && (({
                let __idx0 = (1) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
    let mut bumped: i32 = {
        let __tmp_10: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            Tracked::bump({
                ({ make_7(__tmp_10.as_pointer(), 3) });
                __tmp_10.as_pointer()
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
}
pub fn test_13() {
    ({ reset_3() });
    let mut id: i32 = {
        {
            let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
            ));
            {
                Tracked::constructor_1(__v.as_pointer().decay().offset(0), 1);
                Tracked::constructor_1(__v.as_pointer().decay().offset(1), 2);
            };
            *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                .ok()
                .unwrap()
        }
        [(1) as usize].id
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
    let mut alive: bool = ({
        let __tmp_11: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        (({
            {
                Tracked::constructor_1(__tmp_11.as_pointer().decay().offset(0), 3);
                Tracked::constructor_1(__tmp_11.as_pointer().decay().offset(1), 4);
            };
            __tmp_11.decay()
        }
        .decay()
        .offset((1) as isize))
        .with(|__s| __s.id)
            == 4)
    }) && (({ count_4() }) == 2);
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
pub fn sum_of_14(list: ParameterObject<CxxInitializerList<Tracked>>) -> i32 {
    let list = list.as_pointer();
    let mut sum: i32 = 0;
    'loop_: for __begin1 in Iterator::new(
        ({ (*list.upgrade().deref()).begin() }),
        ({ (*list.upgrade().deref()).end() }),
    ) {
        let tracked: Ptr<Tracked> = (__begin1.read());
        sum += tracked.with(|__s| __s.id);
    }
    return sum;
}
pub fn test_15() {
    ({ reset_3() });
    let mut alive: bool = ({
        let mut __tmp_12: Value<CxxInitializerList<Tracked>>;
        (({
            __tmp_12 = Rc::new(RefCell::new(CxxInitializerList::new({
                let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                ));
                {
                    Tracked::constructor_1(__v.as_pointer().decay().offset(0), 1);
                    Tracked::constructor_1(__v.as_pointer().decay().offset(1), 2);
                };
                *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                    .ok()
                    .unwrap()
            })));
            sum_of_14(ParameterObject::bind(__tmp_12.as_pointer()))
        }) == 3)
    }) && (({ count_4() }) == 0);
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
pub fn test_16() {
    ({ reset_3() });
    assert!((4usize == 4usize));
    object!(declared, Tracked, |declared| ({
        make_7(declared.clone(), 4)
    }));
    assert!(
        (({ (*declared.borrow()).id } == 4) && (constructions_2.with(|rc| *rc.borrow()) == 1))
            && (({ count_4() }) == 0)
    );
}
pub fn test_17() {
    ({ reset_3() });
    {
        let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Tracked::constructor_1(__v.as_pointer(), 1);
    };
    assert!((({ count_4() }) == 1));
    {
        let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({ make_7(__v.as_pointer(), 2) });
    };
    assert!((({ count_4() }) == 2));
    &({
        let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({ make_7(__v.as_pointer(), 3) });
    });
    assert!(
        (({ count_4() }) == 3)
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 3)
    );
}
pub fn by_value_18(tracked: ParameterObject<Tracked>) -> i32 {
    let tracked = tracked.as_pointer();
    return tracked.with(|__s| __s.id);
}
pub fn test_19() {
    ({ reset_3() });
    {
        object!(first, Tracked::constructor_1(1));
        object!(second, Tracked, |second| ({ make_7(second.clone(), 2,) }));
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
        let __tmp_13: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            Tracked::constructor_1(__tmp_13.as_pointer(), 3);
            by_value_18(ParameterObject::bind(__tmp_13.as_pointer()))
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
pub fn data_of_20(text: Ptr<p4_pointer_into_argument_temporary_Text>) -> Ptr<i8> {
    return ({ p4_pointer_into_argument_temporary_Text::data((text).clone()) });
}
pub fn make_21(__return: Ptr<p4_pointer_into_argument_temporary_Text>) {
    p4_pointer_into_argument_temporary_Text::constructor_1(
        __return.clone(),
        Pointer::bind(Ptr::<i8>::from_string_literal(b"hello")),
    );
    return;
}
pub fn test_22() {
    let mut first: i8 = {
        let __tmp_14: Value<p4_pointer_into_argument_temporary_Text> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            ({ make_21(__tmp_14.as_pointer()) });
            data_of_20(__tmp_14.as_pointer())
        })
        .read())
    };
    assert!(((first as i32) == (('h' as i8) as i32)));
}
pub fn test_23() {
    ({ reset_3() });
    let mut alive: bool = ({
        let __tmp_15: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_15.as_pointer(), 1);
            id_of_8(__tmp_15.as_pointer())
        }) == 1)
    }) && (({ count_4() }) == 0);
    assert!(alive);
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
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
pub fn data_of_24(text: Ptr<p4_pointer_into_conditional_temporary_Text>) -> Ptr<i8> {
    return ({ p4_pointer_into_conditional_temporary_Text::data((text).clone()) });
}
pub fn make_25(__return: Ptr<p4_pointer_into_conditional_temporary_Text>, mut first: i8) {
    p4_pointer_into_conditional_temporary_Text::constructor_1(__return.clone(), first);
    return;
}
pub fn test_26(mut flag: bool) {
    let mut other: Ptr<i8> = Ptr::<i8>::from_string_literal(b"x");
    let mut first: i8 = {
        let __tmp_16: Value<p4_pointer_into_conditional_temporary_Text> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ((if flag {
            ({
                ({ make_25(__tmp_16.as_pointer(), ('h' as i8)) });
                data_of_24(__tmp_16.as_pointer())
            })
        } else {
            (other).clone()
        })
        .read())
    };
    assert!(((first as i32) == (('h' as i8) as i32)));
}
pub fn test_27(mut flag: bool) {
    ({ reset_3() });
    let mut alive: bool = ({
        let __tmp_17: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ((if flag {
            ({
                Tracked::constructor_1(__tmp_17.as_pointer(), 1);
                id_of_8(__tmp_17.as_pointer())
            })
        } else {
            0
        }) == 1)
    }) && (({ count_4() }) == 0);
    assert!(alive);
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_28(mut flag: bool) {
    ({ reset_3() });
    let mut taken: bool = (flag)
        && ({
            let __tmp_18: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (({
                Tracked::constructor_1(__tmp_18.as_pointer(), 1);
                id_of_8(__tmp_18.as_pointer())
            }) == 1)
        });
    assert!((!(taken)) && (({ count_4() }) == 0));
    let mut seen: i32 = {
        let __tmp_19: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_20: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        if flag {
            ({
                Tracked::constructor_1(__tmp_19.as_pointer(), 2);
                id_of_8(__tmp_19.as_pointer())
            })
        } else {
            ({
                Tracked::constructor_1(__tmp_20.as_pointer(), 3);
                id_of_8(__tmp_20.as_pointer())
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
    let mut skipped: bool = (!(flag))
        || ({
            let __tmp_21: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (({
                Tracked::constructor_1(__tmp_21.as_pointer(), 4);
                id_of_8(__tmp_21.as_pointer())
            }) == 4)
        });
    assert!(
        ((skipped) && (({ count_4() }) == 1)) && (constructions_2.with(|rc| *rc.borrow()) == 1)
    );
}
pub fn test_29() {
    ({ reset_3() });
    let mut seen: i32 = {
        let __tmp_22: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            &({
                Tracked::constructor_1(__tmp_22.as_pointer(), 1);
                id_of_8(__tmp_22.as_pointer())
            });
            ({ count_4() })
        }
    };
    assert!((seen == 0) && (({ count_4() }) == 1));
}
pub fn test_30() {
    ({ reset_3() });
    let mut iterations: i32 = 0;
    'loop_: while {
        let __tmp_23: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_23.as_pointer(), iterations);
            id_of_8(__tmp_23.as_pointer())
        }) < 3)
    } {
        assert!((({ count_4() }) == (iterations + 1)));
        iterations.prefix_inc();
    }
    assert!((iterations == 3) && (({ count_4() }) == 4));
}
pub fn test_31() {
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_24: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            Tracked::constructor_1(__tmp_24.as_pointer(), 1);
            id_of_8(__tmp_24.as_pointer())
        })
    };
    let mut seen: i32 = ({ count_4() });
    assert!((id == 1) && (seen == 1));
}
pub fn test_32() {
    ({ reset_3() });
    if {
        let __tmp_25: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_25.as_pointer(), 1);
            id_of_8(__tmp_25.as_pointer())
        }) == 1)
    } {
        assert!((({ count_4() }) == 1));
    } else {
        assert!(false);
    }
}
pub fn test_33() {
    ({ reset_3() });
    {
        let mut i: i32 = {
            let __tmp_26: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                Tracked::constructor_1(__tmp_26.as_pointer(), 0);
                id_of_8(__tmp_26.as_pointer())
            })
        };
        'loop_: while {
            let __tmp_27: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (i < ({
                Tracked::constructor_1(__tmp_27.as_pointer(), 2);
                id_of_8(__tmp_27.as_pointer())
            }))
        } {
            'for_body: {
                assert!((({ count_4() }) == ((2 * i) + 2)));
            }
            {
                let __tmp_28: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                i += ({
                    Tracked::constructor_1(__tmp_28.as_pointer(), 1);
                    id_of_8(__tmp_28.as_pointer())
                })
            };
        }
    }
    assert!((({ count_4() }) == 6));
}
pub fn alive_in_return_34() -> bool {
    return ({
        let __tmp_29: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_29.as_pointer(), 1);
            id_of_8(__tmp_29.as_pointer())
        }) == 1)
    }) && (({ count_4() }) == 0);
}
pub fn test_35() {
    ({ reset_3() });
    assert!(({ alive_in_return_34() }));
    assert!((({ count_4() }) == 1));
}
pub fn seen_by_36(tracked: Ptr<Tracked>) -> i32 {
    return ({ count_4() });
}
pub fn test_37() {
    ({ reset_3() });
    let mut alive: bool = ({
        let __tmp_30: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_30.as_pointer(), 1);
            seen_by_36(__tmp_30.as_pointer())
        }) == 0)
    }) && (({ count_4() }) == 0);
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
                    let __tmp_31: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        Tracked::constructor_1(__tmp_31.as_pointer(), 1);
                        id_of_8(__tmp_31.as_pointer())
                    })
                },
                seen: ({ count_4() }),
            }
        }
    }
}
pub fn test_38() {
    ({ reset_3() });
    let mut wrapper: p4_mem_initializer_Wrapper = <p4_mem_initializer_Wrapper>::default();
    assert!((wrapper.id == 1) && (wrapper.seen == 1));
}
pub fn test_39() {
    ({ reset_3() });
    switch!(match {
        let __tmp_32: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            Tracked::constructor_1(__tmp_32.as_pointer(), 1);
            id_of_8(__tmp_32.as_pointer())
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
            let __tmp_33: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                Tracked::constructor_1(__tmp_33.as_pointer(), 2);
                id_of_8(__tmp_33.as_pointer())
            })
        };
        if (id != 0) {
            assert!((id == 2) && (({ count_4() }) == 2));
        }
    }
    {
        let mut id: i32 = {
            let __tmp_34: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                Tracked::constructor_1(__tmp_34.as_pointer(), 3);
                id_of_8(__tmp_34.as_pointer())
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
            let __tmp_35: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (({
                Tracked::constructor_1(__tmp_35.as_pointer(), iterations);
                id_of_8(__tmp_35.as_pointer())
            }) < 2)
        })
    {
        __do_while = false;
        iterations.prefix_inc();
    }
    assert!((iterations == 2) && (({ count_4() }) == 5));
}
pub fn test_40() {
    let mut round: i32 = 0_i32;
    goto_block!({
        '__entry: {
            ({ reset_3() });
            round = 0;
        }
        'again: {
            let mut alive: bool = ({
                let __tmp_36: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (({
                    Tracked::constructor_1(__tmp_36.as_pointer(), round);
                    id_of_8(__tmp_36.as_pointer())
                }) == round)
            }) && (({ count_4() }) == round);
            assert!(alive);
            if ((*round.prefix_inc()) < 2) {
                goto!('again);
            }
            assert!((({ count_4() }) == 2));
        }
    });
}
pub fn test_41() {
    ({ reset_3() });
    let mut values: [i32; 2] = {
        let __tmp_37: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        [
            ({
                Tracked::constructor_1(__tmp_37.as_pointer(), 1);
                id_of_8(__tmp_37.as_pointer())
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
pub struct p4_default_member_initializer_of_aggregate_Aggregate {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub seen: i32,
}
impl p4_default_member_initializer_of_aggregate_Aggregate {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p4_default_member_initializer_of_aggregate_Aggregate {
    fn default() -> Self {
        {
            p4_default_member_initializer_of_aggregate_Aggregate {
                id: {
                    let __tmp_38: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        Tracked::constructor_1(__tmp_38.as_pointer(), 1);
                        id_of_8(__tmp_38.as_pointer())
                    })
                },
                seen: ({ count_4() }),
            }
        }
    }
}
pub fn test_42() {
    ({ reset_3() });
    let mut aggregate: p4_default_member_initializer_of_aggregate_Aggregate =
        p4_default_member_initializer_of_aggregate_Aggregate {
            id: {
                let __tmp_39: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    Tracked::constructor_1(__tmp_39.as_pointer(), 1);
                    id_of_8(__tmp_39.as_pointer())
                })
            },
            seen: ({ count_4() }),
        };
    assert!(((aggregate.id == 1) && (aggregate.seen == 0)) && (({ count_4() }) == 1));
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
                    let __tmp_40: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        Tracked::constructor_1(__tmp_40.as_pointer(), 1);
                        id_of_8(__tmp_40.as_pointer())
                    })
                },
                seen: ({ count_4() }),
            }
        }
    }
}
pub fn test_43() {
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
            let __tmp_41: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p4_array_initializer_default_arguments_Element::constructor_1(
                this.clone(),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_41.as_pointer(), 1);
                    __tmp_41.as_pointer()
                }),
            )
        };
    }
}
pub fn test_44() {
    ({ reset_3() });
    let elements: Value<Box<[p4_array_initializer_default_arguments_Element]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        let __tmp_42: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_43: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            p4_array_initializer_default_arguments_Element::constructor_1(
                elements.as_pointer().decay().offset(0),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_42.as_pointer(), 1);
                    __tmp_42.as_pointer()
                }),
            );
            p4_array_initializer_default_arguments_Element::constructor_1(
                elements.as_pointer().decay().offset(1),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_43.as_pointer(), 1);
                    __tmp_43.as_pointer()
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
pub fn test_45() {
    ({ reset_3() });
    object!(direct, p4_constructor_argument_Wrapper, |direct| {
        let __tmp_44: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        p4_constructor_argument_Wrapper::constructor_1(
            direct.clone(),
            LvalueRef::bind({
                Tracked::constructor_1(__tmp_44.as_pointer(), 1);
                __tmp_44.as_pointer()
            }),
        )
    });
    assert!(
        (({ (*direct.borrow()).id } == 1) && ({ (*direct.borrow()).seen } == 0))
            && (({ count_4() }) == 1)
    );
    object!(copied, p4_constructor_argument_Wrapper, |copied| {
        let __tmp_45: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        p4_constructor_argument_Wrapper::constructor_1(
            copied.clone(),
            LvalueRef::bind({
                Tracked::constructor_1(__tmp_45.as_pointer(), 2);
                __tmp_45.as_pointer()
            }),
        )
    });
    assert!(
        (({ (*copied.borrow()).id } == 2) && ({ (*copied.borrow()).seen } == 1))
            && (({ count_4() }) == 2)
    );
}
pub fn test_46() {
    ({ reset_3() });
    let run: Value<FnPtr<fn() -> bool>> =
        Rc::new(RefCell::new(FnPtr::<fn() -> bool>::new(|| -> bool {
            {
                return ({
                    let __tmp_46: Value<Tracked> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (({
                        Tracked::constructor_1(__tmp_46.as_pointer(), 1);
                        id_of_8(__tmp_46.as_pointer())
                    }) == 1)
                }) && (({ count_4() }) == 0);
            }
        })));
    let mut inner: bool = ({ (*run.borrow()).call() }) && (({ count_4() }) == 1);
    assert!(inner);
}
pub fn test_47() {
    ({ reset_3() });
    let id: Value<FnPtr<fn(Ptr<Tracked>) -> i32>> =
        Rc::new(RefCell::new(FnPtr::<fn(Ptr<Tracked>) -> i32>::new(
            |tracked: Ptr<Tracked>| -> i32 {
                {
                    return tracked.with(|__s| __s.id);
                }
            },
        )));
    let mut alive: bool = ({
        let __tmp_47: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_47.as_pointer(), 1);
            (*id.borrow()).call(__tmp_47.as_pointer())
        }) == 1)
    }) && (({ count_4() }) == 0);
    assert!(alive);
    assert!((({ count_4() }) == 1));
}
pub fn test_48() {
    ({ reset_3() });
    let mut sum: i32 = {
        let __tmp_48: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_49: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            Tracked::constructor_1(__tmp_48.as_pointer(), 1);
            Tracked::constructor_1(__tmp_49.as_pointer(), 2);
            operator_add_6(__tmp_48.as_pointer(), __tmp_49.as_pointer())
        })
    };
    assert!((sum == 3) && (({ count_4() }) == 2));
    ({ reset_3() });
    let mut alive: bool = ({
        let __tmp_51: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_53: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (match (
            {
                Tracked::constructor_1(__tmp_51.as_pointer(), 1);
                __tmp_51.as_pointer()
            },
            {
                Tracked::constructor_1(__tmp_53.as_pointer(), 2);
                __tmp_53.as_pointer()
            },
        ) {
            (__tmp_50, __tmp_52) => {
                if LessThanComparable::is_less(
                    (__tmp_50).clone().clone().bind_lvalue_const(),
                    (__tmp_52).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_52).clone()
                } else {
                    (__tmp_50).clone()
                }
            }
        }
        .with(|__s| __s.id)
            == 2)
    }) && (({ count_4() }) == 0);
    assert!(alive);
    assert!((({ count_4() }) == 2));
    ({ reset_3() });
    {
        object!(values, CxxVector<Tracked>, |values| {
            DefaultConstructible::default_constructor((values.clone()))
        });
        CxxVector::reserve((values.as_pointer()).bind_lvalue(), 1_usize);
        {
            let __tmp_54: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::push_back_rvalue(
                (values.as_pointer()).bind_lvalue(),
                ({
                    Tracked::constructor_1(__tmp_54.as_pointer(), 3);
                    __tmp_54.as_pointer()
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
            let mut __tmp_55: Value<i32>;
            CxxVector::push_back_rvalue(
                (numbers.as_pointer()).bind_lvalue(),
                ({
                    __tmp_55 = Rc::new(RefCell::new(5));
                    __tmp_55.as_pointer()
                })
                .bind_rvalue(),
            )
        };
        assert!(((CxxVector::element((numbers.as_pointer()).bind_lvalue(), 0_usize).read()) == 5));
    }
    assert!((({ count_4() }) == 2));
}
pub fn test_49(mut flag: bool) {
    ({ reset_3() });
    let mut late: bool = ((constructions_2.with(|rc| *rc.borrow()) == 0)
        && ({
            let __tmp_56: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (({
                Tracked::constructor_1(__tmp_56.as_pointer(), 1);
                id_of_8(__tmp_56.as_pointer())
            }) == 1)
        }))
        && (constructions_2.with(|rc| *rc.borrow()) == 1);
    assert!(late);
    let mut seen: i32 = {
        let __tmp_57: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        if flag {
            ({
                Tracked::constructor_1(__tmp_57.as_pointer(), 2);
                id_of_8(__tmp_57.as_pointer())
            })
        } else {
            constructions_2.with(|rc| *rc.borrow())
        }
    };
    assert!(
        ((seen == 1) && (constructions_2.with(|rc| *rc.borrow()) == 1)) && (({ count_4() }) == 1)
    );
}
pub fn test_50(mut flag: bool) {
    ({ reset_3() });
    let mut id: i32 = {
        let __tmp_58: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            if flag {
                ({ make_7(__tmp_58.as_pointer(), 1) });
            } else {
                ({ make_7(__tmp_58.as_pointer(), 2) });
            };
            __tmp_58.as_pointer()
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
pub fn test_51() {
    ({ reset_3() });
    let receiver: Value<p4_member_function_and_pointer_arguments_Receiver> = Rc::new(RefCell::new(
        <p4_member_function_and_pointer_arguments_Receiver>::default(),
    ));
    let mut alive: bool = ({
        let __tmp_59: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_59.as_pointer(), 1);
            p4_member_function_and_pointer_arguments_Receiver::id_of(
                receiver.as_pointer(),
                __tmp_59.as_pointer(),
            )
        }) == 1)
    }) && (({ count_4() }) == 0);
    assert!((alive) && (({ count_4() }) == 1));
    let mut pointer: FnPtr<fn(Ptr<Tracked>) -> i32> =
        FnPtr::<fn(Ptr<Tracked>) -> i32>::new(id_of_8);
    alive = ({
        let __tmp_60: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_60.as_pointer(), 2);
            pointer.call(__tmp_60.as_pointer())
        }) == 2)
    }) && (({ count_4() }) == 1);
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
pub fn test_52() {
    ({ reset_3() });
    let mut wrapper: Ptr<p4_new_expression_argument_Wrapper> = {
        let __p = Ptr::alloc(<p4_new_expression_argument_Wrapper>::zero_init());
        {
            let __tmp_61: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p4_new_expression_argument_Wrapper::constructor_1(
                __p.clone(),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_61.as_pointer(), 1);
                    __tmp_61.as_pointer()
                }),
            )
        };
        __p
    };
    assert!((wrapper.with(|__s| __s.seen) == 0) && (({ count_4() }) == 1));
    wrapper.delete();
}
pub fn once_53() -> bool {
    return alive_54.with(|rc| *rc.borrow());
}
pub fn test_55() {
    ({ reset_3() });
    assert!(({ once_53() }) && (({ count_4() }) == 1));
    assert!(
        (({ once_53() }) && (({ count_4() }) == 1))
            && (constructions_2.with(|rc| *rc.borrow()) == 1)
    );
}
thread_local!(
    static alive_54: Value<bool> = Rc::new(RefCell::new(
        ({
            let __tmp_62: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (({
                Tracked::constructor_1(__tmp_62.as_pointer(), 1);
                id_of_8(__tmp_62.as_pointer())
            }) == 1)
        }) && (({ count_4() }) == 0),
    ));
);
thread_local!(
    pub static alive_56: Value<bool> = Rc::new(RefCell::new(
        ({
            let __tmp_63: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (({
                Tracked::constructor_1(__tmp_63.as_pointer(), 1);
                id_of_8(__tmp_63.as_pointer())
            }) == 1)
        }) && (({ count_4() }) == 0),
    ));
);
thread_local!(
    pub static seen_57: Value<i32> = Rc::new(RefCell::new(({ count_4() })));
);
pub fn test_58() {
    assert!((alive_56.with(|rc| *rc.borrow())) && (seen_57.with(|rc| *rc.borrow()) == 1));
}
pub fn test_59() {
    ({ reset_3() });
    let mut alive: bool = ({
        let __tmp_64: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            ({
                Source::to_Tracked(
                    Rc::new(RefCell::new(Source { id: 1 })).as_pointer(),
                    __tmp_64.as_pointer(),
                )
            });
            id_of_8(__tmp_64.as_pointer())
        }) == 1)
    }) && (({ count_4() }) == 0);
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
    alive = ({
        let __tmp_65: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_65.as_pointer(), 2);
            id_of_8(__tmp_65.as_pointer())
        }) == 2)
    }) && (({ count_4() }) == 2);
    assert!(
        ((alive) && (({ count_4() }) == 3))
            && (({
                let __idx0 = (2) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 2)
    );
}
pub fn test_60() {
    ({ reset_3() });
    object!(target, Tracked::constructor_1(0));
    {
        let __tmp_66: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            ({ make_7(__tmp_66.as_pointer(), 1) });
            assign!(target = __tmp_66)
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
        let __tmp_67: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            Tracked::constructor_1(__tmp_67.as_pointer(), 2);
            assign!(target = __tmp_67)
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
pub fn build_61() -> p4_return_order_Snapshot {
    object!(local, Tracked::constructor_1(1));
    return {
        let __tmp_68: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __v: Value<p4_return_order_Snapshot> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p4_return_order_Snapshot::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_68.as_pointer(), 2);
                    __tmp_68.as_pointer()
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn test_62() {
    ({ reset_3() });
    let mut snapshot: p4_return_order_Snapshot = ({ build_61() });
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
pub fn test_63() {
    ({ reset_3() });
    if {
        let __tmp_69: Value<p4_contextual_conversion_Truthy> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            p4_contextual_conversion_Truthy::to_bool({
                {
                    Tracked::constructor_1(field_ptr!(__tmp_69.as_pointer(), tracked), 1);
                };
                __tmp_69.as_pointer()
            })
        })
    } {
        assert!((({ count_4() }) == 1));
    } else {
        assert!(false);
    }
}
pub fn test_64() {
    ({ reset_3() });
    let mut id: i32 = ({
        lambda!(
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
        )
        .call()
    });
    assert!((id == 1) && (({ count_4() }) == 1));
    let mut alive: bool = ({
        lambda!(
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
        )
        .call()
    }) && (({ count_4() }) == 1);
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
            let __tmp_70: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p5_default_argument_of_array_element_Element::constructor_1(
                this.clone(),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_70.as_pointer(), 1);
                    __tmp_70.as_pointer()
                }),
            )
        };
    }
}
pub fn test_65() {
    ({ reset_3() });
    let elements: Value<Box<[p5_default_argument_of_array_element_Element]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        let __tmp_72: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        for __tmp_71 in 0..2 {
            p5_default_argument_of_array_element_Element::constructor_1(
                elements.as_pointer().decay().offset(__tmp_71),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_72.as_pointer(), 1);
                    __tmp_72.as_pointer()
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
#[derive(
    TypeTraits, CppRecord, Destructible, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p5_default_argument_of_array_copy_Element >>, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct p5_default_argument_of_array_copy_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p5_default_argument_of_array_copy_Element {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p5_default_argument_of_array_copy_Element>>,
        tracked: LvalueRef<Const<Tracked>>,
    ) {
        let other = other.as_pointer();
        let tracked = tracked.as_pointer();
        field!(this, seen).write(({ count_4() }));
    }
}
impl Default for p5_default_argument_of_array_copy_Element {
    fn default() -> Self {
        { p5_default_argument_of_array_copy_Element { seen: -1_i32 } }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct p5_default_argument_of_array_copy_Box {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub elements: Box<[p5_default_argument_of_array_copy_Element]>,
}
impl p5_default_argument_of_array_copy_Box {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p5_default_argument_of_array_copy_Box {
    fn default() -> Self {
        {
            p5_default_argument_of_array_copy_Box {
                elements: (0..2)
                    .map(|_| <p5_default_argument_of_array_copy_Element>::default())
                    .collect::<Box<[p5_default_argument_of_array_copy_Element]>>(),
            }
        }
    }
}
pub fn test_66() {
    let box_: Value<p5_default_argument_of_array_copy_Box> = Rc::new(RefCell::new(
        <p5_default_argument_of_array_copy_Box>::default(),
    ));
    ({ reset_3() });
    object!(copy, p5_default_argument_of_array_copy_Box, |copy| {
        <p5_default_argument_of_array_copy_Box as CopyConstructible>::copy_constructor(
            copy.clone(),
            LvalueRef::bind(box_.as_pointer()),
        )
    });
    assert!(
        (array_elem!(copy.as_pointer(), elements, 0).with(|__s| __s.seen) == 0)
            && (array_elem!(copy.as_pointer(), elements, 1).with(|__s| __s.seen) == 1)
    );
    assert!((({ count_4() }) == 2));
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
            let __tmp_73: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p5_default_argument_of_new_array_Element::constructor_1(
                this.clone(),
                LvalueRef::bind({
                    Tracked::constructor_1(__tmp_73.as_pointer(), 1);
                    __tmp_73.as_pointer()
                }),
            )
        };
    }
}
pub fn test_67() {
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
                let __tmp_74: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                p5_default_argument_of_new_array_Element::constructor_1(
                    __p.offset(__i),
                    LvalueRef::bind({
                        Tracked::constructor_1(__tmp_74.as_pointer(), 1);
                        __tmp_74.as_pointer()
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
#[derive(
    TypeTraits, CppRecord, Destructible, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p5_default_argument_of_array_capture_Element >>, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct p5_default_argument_of_array_capture_Element {
    #[offset(0)]
    pub seen: i32,
}
impl p5_default_argument_of_array_capture_Element {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p5_default_argument_of_array_capture_Element>>,
        tracked: LvalueRef<Const<Tracked>>,
    ) {
        let other = other.as_pointer();
        let tracked = tracked.as_pointer();
        field!(this, seen).write(({ count_4() }));
    }
}
impl Default for p5_default_argument_of_array_capture_Element {
    fn default() -> Self {
        { p5_default_argument_of_array_capture_Element { seen: -1_i32 } }
    }
}
pub fn test_68() {
    let elements: Value<Box<[p5_default_argument_of_array_capture_Element]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <p5_default_argument_of_array_capture_Element>::default())
                .collect::<Box<[p5_default_argument_of_array_capture_Element]>>(),
        ));
    ({ reset_3() });
    let capture: Value<FnPtr<fn() -> i32>> = {
        let __tmp_76: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Rc::new(RefCell::new(lambda!(
            {
                let elements: Value<Box<[p5_default_argument_of_array_capture_Element]>> =
                    Rc::new(RefCell::new({
                        let __v: Value<Box<[p5_default_argument_of_array_capture_Element]>> =
                            Rc::new(RefCell::new(
                                (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                            ));
                        for __tmp_75 in 0..2 {
                            p5_default_argument_of_array_capture_Element::constructor_2(
                                __v.as_pointer().decay().offset(__tmp_75),
                                LvalueRef::bind(elements.decay().offset(__tmp_75)),
                                LvalueRef::bind({
                                    Tracked::constructor_1(__tmp_76.as_pointer(), 1);
                                    __tmp_76.as_pointer()
                                }),
                            );
                        }
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }));
            },
            || -> i32 {
                return (({ (*elements.borrow())[(0) as usize].seen } * 10) + {
                    (*elements.borrow())[(1) as usize].seen
                });
            }
        )))
    };
    assert!(({ (({ (*capture.borrow()).call() }) == 1) && (({ count_4() }) == 2) }));
}
pub fn test_69() {
    ({ reset_3() });
    {
        let __tmp_77: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let bound: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_77.as_pointer(), 1);
            __tmp_77.as_pointer()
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultInitializable, Copyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p6_base_subobject_extends_Derived {}
impl p6_base_subobject_extends_Derived {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {}
}
operators!(
    p6_base_subobject_extends_Derived,
    is_less = |__lhs, __rhs| { ({ operator_lt_5((__lhs).clone(), (__rhs).clone(),) }) },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ operator_add_6((__lhs).clone(), (__rhs).clone()) }));
    },
);
pub fn test_70() {
    ({ reset_3() });
    {
        let __tmp_78: Value<p6_base_subobject_extends_Derived> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let base: Ptr<Tracked> = {
            p6_base_subobject_extends_Derived::constructor_1(__tmp_78.as_pointer(), 1);
            __tmp_78.as_pointer()
        };
        assert!((({ count_4() }) == 0) && (base.with(|__s| __s.id) == 1));
    }
    assert!((({ count_4() }) == 1));
}
pub fn test_71() {
    ({ reset_3() });
    {
        let __tmp_79: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let constant: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_79.as_pointer(), 1);
            __tmp_79.as_pointer()
        };
        let __tmp_80: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let dynamic: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_80.as_pointer(), 2);
            __tmp_80.as_pointer()
        };
        let __tmp_81: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let reinterpreted: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_81.as_pointer(), 3);
            __tmp_81.as_pointer()
        };
        let __tmp_82: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let explicit_conversion: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_82.as_pointer(), 4);
            __tmp_82.as_pointer()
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
pub fn test_72() {
    ({ reset_3() });
    {
        let list: Value<CxxInitializerList<Tracked>> =
            Rc::new(RefCell::new(CxxInitializerList::new({
                let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                ));
                {
                    Tracked::constructor_1(__v.as_pointer().decay().offset(0), 1);
                    Tracked::constructor_1(__v.as_pointer().decay().offset(1), 2);
                };
                *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                    .ok()
                    .unwrap()
            })));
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
pub fn test_73() {
    ({ reset_3() });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let __tmp_83: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let bound: Ptr<Tracked> = {
                    Tracked::constructor_1(__tmp_83.as_pointer(), i);
                    __tmp_83.as_pointer()
                };
                assert!((({ count_4() }) == i) && ({ bound.with(|__s| __s.id) } == { i }));
            }
            i.prefix_inc();
        }
    }
    assert!((({ count_4() }) == 2));
}
pub fn leave_early_74() -> i32 {
    let __tmp_84: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    let bound: Ptr<Tracked> = {
        Tracked::constructor_1(__tmp_84.as_pointer(), 2);
        __tmp_84.as_pointer()
    };
    if (bound.with(|__s| __s.id) == 2) {
        return ({ count_4() });
    }
    return -1_i32;
}
pub fn test_75() {
    goto_block!({
        '__entry: {
            ({ reset_3() });
            'loop_: while true {
                let __tmp_85: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let bound: Ptr<Tracked> = {
                    Tracked::constructor_1(__tmp_85.as_pointer(), 1);
                    __tmp_85.as_pointer()
                };
                if (bound.with(|__s| __s.id) == 1) {
                    break;
                };
            }
            assert!((({ count_4() }) == 1));
            assert!((({ leave_early_74() }) == 1) && (({ count_4() }) == 2));
            {
                let __tmp_86: Value<Tracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let bound: Ptr<Tracked> = {
                    Tracked::constructor_1(__tmp_86.as_pointer(), 3);
                    __tmp_86.as_pointer()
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
pub fn test_76() {
    ({ reset_3() });
    {
        let __tmp_87: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let bound: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_87.as_pointer(), 1);
            __tmp_87.as_pointer()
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
pub fn test_77() {
    ({ reset_3() });
    {
        let __tmp_88: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let converted: Ptr<Tracked> = {
            ({
                Source::to_Tracked(
                    Rc::new(RefCell::new(Source { id: 1 })).as_pointer(),
                    __tmp_88.as_pointer(),
                )
            });
            __tmp_88.as_pointer()
        };
        assert!(
            ((({ count_4() }) == 1)
                && (({
                    let __idx0 = (0) as usize;
                    destroyed_0.with(|rc| rc.borrow()[__idx0])
                }) == -1_i32))
                && (converted.with(|__s| __s.id) == 1)
        );
        let __tmp_89: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let constructed: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_89.as_pointer(), 2);
            __tmp_89.as_pointer()
        };
        let __tmp_90: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let listed: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_90.as_pointer(), 3);
            __tmp_90.as_pointer()
        };
        let mut __tmp_91: Value<f64>;
        let widened: Ptr<f64> = {
            __tmp_91 = Rc::new(RefCell::new(4_f64));
            __tmp_91.as_pointer()
        };
        let mut narrow: i32 = 5;
        let mut __tmp_92: Value<i64>;
        let copied: Ptr<i64> = {
            __tmp_92 = Rc::new(RefCell::new((narrow as i64)));
            __tmp_92.as_pointer()
        };
        narrow = 6;
        let mut bits: p6_1_converted_initializer_Bits =
            p6_1_converted_initializer_Bits { field: 7 };
        let mut __tmp_93: Value<i32>;
        let field: Ptr<i32> = {
            __tmp_93 = Rc::new(RefCell::new(bits.field));
            __tmp_93.as_pointer()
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
pub fn test_78() {
    ({ reset_3() });
    {
        let __tmp_94: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __decomp_79: Ptr<Tracked> = {
            ({ make_7(__tmp_94.as_pointer(), 1) });
            __tmp_94.as_pointer()
        };
        object!(__decomp_80, Tracked, |__decomp_80| ({
            make_7(__decomp_80.clone(), 2)
        }));
        assert!(
            ((({ count_4() }) == 0) && (__decomp_79.with(|__s| __s.id) == 1))
                && ({ (*__decomp_80.borrow()).id } == 2)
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
pub fn test_81() {
    ({ reset_3() });
    {
        let __tmp_95: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let id: Ptr<i32> = field_ptr!(
            {
                Tracked::constructor_1(__tmp_95.as_pointer(), 1);
                __tmp_95.as_pointer()
            },
            id
        );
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
pub fn test_82(mut flag: bool) {
    ({ reset_3() });
    {
        let __tmp_96: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let parenthesized: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_96.as_pointer(), 1);
            __tmp_96.as_pointer()
        };
        let element: Ptr<Tracked> = {
            let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
            ));
            {
                Tracked::constructor_1(__v.as_pointer().decay().offset(0), 2);
                Tracked::constructor_1(__v.as_pointer().decay().offset(1), 3);
            };
            *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                .ok()
                .unwrap()
        }
        .decay()
        .offset(0);
        let __tmp_97: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let member: Ptr<i32> = ({
            Tracked::constructor_1(__tmp_97.as_pointer(), 4);
            __tmp_97.as_pointer()
        })
        .member::<i32>((DataMemberPointer::from_offset(offset_of_field!(Tracked, id) as isize)));
        let __tmp_98: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let cast: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_98.as_pointer(), 5);
            __tmp_98.as_pointer()
        };
        let __tmp_99: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_100: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let chosen: Ptr<Tracked> = if flag {
            {
                Tracked::constructor_1(__tmp_99.as_pointer(), 6);
                __tmp_99.as_pointer()
            }
        } else {
            {
                Tracked::constructor_1(__tmp_100.as_pointer(), 7);
                __tmp_100.as_pointer()
            }
        };
        let __tmp_101: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let last: Ptr<Tracked> = {
            0;
            {
                Tracked::constructor_1(__tmp_101.as_pointer(), 8);
                __tmp_101.as_pointer()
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
pub fn test_83() {
    ({ reset_3() });
    {
        let __tmp_103: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_102: Value<p6_recursive_extension_Holder>;
        let holder: Ptr<p6_recursive_extension_Holder> = {
            __tmp_102 = Rc::new(RefCell::new(p6_recursive_extension_Holder {
                tracked: {
                    Tracked::constructor_1(__tmp_103.as_pointer(), 1);
                    __tmp_103.as_pointer()
                },
            }));
            __tmp_102.as_pointer()
        };
        assert!(
            (({ count_4() }) == 0)
                && (holder.with(|__s| __s.tracked.clone()).with(|__s| __s.id) == 1)
        );
    }
    assert!((({ count_4() }) == 1));
}
pub fn test_84() {
    ({ reset_3() });
    let mut alive: bool = ({
        let __tmp_104: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_104.as_pointer(), 1);
            identity_9(__tmp_104.as_pointer())
        })
        .with(|__s| __s.id)
            == 1)
    }) && (({ count_4() }) == 0);
    assert!(alive);
    assert!(
        (({ count_4() }) == 1)
            && (({
                let __idx0 = (0) as usize;
                destroyed_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn take_85(tracked: Ptr<Tracked>) -> i32 {
    return tracked.with(|__s| __s.id);
}
pub fn test_86() {
    ({ reset_3() });
    let mut alive: bool = ({
        let __tmp_105: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_105.as_pointer(), 1);
            take_85(__tmp_105.as_pointer())
        }) == 1)
    }) && (({ count_4() }) == 0);
    assert!((alive) && (({ count_4() }) == 1));
    alive = ({
        let __tmp_106: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            take_85({
                Tracked::constructor_1(__tmp_106.as_pointer(), 2);
                __tmp_106.as_pointer()
            })
        }) == 2)
    }) && (({ count_4() }) == 1);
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
pub fn test_87() {
    ({ reset_3() });
    {
        let mut __tmp_107: Value<p6_10_parenthesized_aggregate_Holder>;
        let holder: Ptr<p6_10_parenthesized_aggregate_Holder> = {
            __tmp_107 = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Tracked::constructor_1(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            __tmp_107.as_pointer()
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
pub fn test_88() {
    ({ reset_3() });
    let mut holder: Ptr<p6_12_new_initializer_Holder> = {
        let __tmp_108: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Ptr::alloc(p6_12_new_initializer_Holder {
            id: 1,
            tracked: {
                Tracked::constructor_1(__tmp_108.as_pointer(), 2);
                __tmp_108.as_pointer()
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
pub fn test_89() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let __range1: Ptr<i32> = {
        let __tmp_109: Value<p7_range_initializer_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        array_field_ptr!(
            ({
                p7_range_initializer_Holder::self_({
                    {
                        Tracked::constructor_1(field_ptr!(__tmp_109.as_pointer(), tracked), 1);
                        (field_ptr!(__tmp_109.as_pointer(), values)).write(Box::new([2, 3]));
                    };
                    __tmp_109.as_pointer()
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
pub fn values_in_90(holder: Ptr<p7_reference_argument_extended_Holder>) -> Ptr<i32> {
    return array_field_ptr!(holder, values);
}
pub fn test_91() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let __range1: Ptr<i32> = {
        let __tmp_110: Value<p7_reference_argument_extended_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            {
                Tracked::constructor_1(field_ptr!(__tmp_110.as_pointer(), tracked), 1);
                (field_ptr!(__tmp_110.as_pointer(), values)).write(Box::new([2, 3]));
            };
            values_in_90(__tmp_110.as_pointer())
        })
    };
    'loop_: for __begin1 in Iterator::new((__range1).clone(), __range1.offset((2_i64) as isize)) {
        let mut value: i32 = ((__begin1.read()).read());
        assert!((({ count_4() }) == 0));
        sum += value;
    }
    assert!((sum == 5) && (({ count_4() }) == 1));
}
pub fn test_92() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let mut __tmp_111: Value<CxxInitializerList<Tracked>>;
    let __range1: Ptr<CxxInitializerList<Tracked>> = {
        __tmp_111 = Rc::new(RefCell::new(CxxInitializerList::new({
            let __v: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
                (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
            ));
            {
                Tracked::constructor_1(__v.as_pointer().decay().offset(0), 1);
                Tracked::constructor_1(__v.as_pointer().decay().offset(1), 2);
            };
            *Box::<[_; 2]>::try_from(Rc::try_unwrap(__v).ok().unwrap().into_inner())
                .ok()
                .unwrap()
        })));
        __tmp_111.as_pointer()
    };
    'loop_: for __begin1 in Iterator::new(
        ({ (*__range1.upgrade().deref()).begin() }),
        ({ (*__range1.upgrade().deref()).end() }),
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
pub fn values_of_93(holder: ParameterObject<p7_parameter_object_not_extended_Holder>) -> Ptr<i32> {
    let holder = holder.as_pointer();
    return values_94.with(|v| v.decay());
}
pub fn test_95() {
    ({ reset_3() });
    let mut sum: i32 = 0;
    let __range1: Ptr<i32> = {
        let __tmp_112: Value<p7_parameter_object_not_extended_Holder> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            {
                Tracked::constructor_1(field_ptr!(__tmp_112.as_pointer(), tracked), 1);
            };
            values_of_93(ParameterObject::bind(__tmp_112.as_pointer()))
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
    static values_94: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([2, 3])));
);
pub fn test_96() {
    ({ reset_3() });
    let mut seen: i32 = {
        let __tmp_113: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_114: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            Tracked::constructor_1(
                __tmp_113.as_pointer(),
                (({
                    Tracked::constructor_1(__tmp_114.as_pointer(), 1);
                    id_of_8(__tmp_114.as_pointer())
                }) + 1),
            );
            id_of_8(__tmp_113.as_pointer())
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
pub fn test_97(mut flag: bool) {
    ({ reset_3() });
    let mut both: bool = ({
        let __tmp_115: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (({
            Tracked::constructor_1(__tmp_115.as_pointer(), 1);
            id_of_8(__tmp_115.as_pointer())
        }) == 1)
    }) && ({
        let __tmp_116: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ((if flag {
            ({
                Tracked::constructor_1(__tmp_116.as_pointer(), 2);
                id_of_8(__tmp_116.as_pointer())
            })
        } else {
            0
        }) == 2)
    });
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
pub fn test_98() {
    ({ reset_3() });
    {
        object!(first, Tracked::constructor_1(1));
        let __tmp_117: Value<Tracked> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let bound: Ptr<Tracked> = {
            Tracked::constructor_1(__tmp_117.as_pointer(), 2);
            __tmp_117.as_pointer()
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
    pub static order_99: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static next_100: Value<i32> = Rc::new(RefCell::new(0_i32));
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
        (*order_99.with(Value::clone).borrow_mut())
            [((*next_100.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
        if (this.with(|__s| __s.id) == 1) {
            assert!(
                ((next_100.with(|rc| *rc.borrow()) == 3)
                    && (({
                        let __idx0 = (0) as usize;
                        order_99.with(|rc| rc.borrow()[__idx0])
                    }) == 3))
                    && (({
                        let __idx0 = (1) as usize;
                        order_99.with(|rc| rc.borrow()[__idx0])
                    }) == 2)
            );
        }
    }
}
thread_local!(
    pub static first_101: Value<p8_extended_order_with_statics_Static> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(first_101.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    static __tmp_118: Value<p8_extended_order_with_statics_Static> = Rc::new(RefCell::new({
        let __v: Value<p8_extended_order_with_statics_Static> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 2);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    pub static bound_102: Ptr<p8_extended_order_with_statics_Static> =
        __tmp_118.with(Value::as_pointer);
);
thread_local!(
    pub static last_103: Value<p8_extended_order_with_statics_Static> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<p8_extended_order_with_statics_Static> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p8_extended_order_with_statics_Static::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(last_103.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn test_104() {
    assert!(
        ((({ (*first_101.with(Value::clone).borrow()).id } == 1)
            && (bound_102.with(Ptr::clone).with(|__s| __s.id) == 2))
            && ({ (*last_103.with(Value::clone).borrow()).id } == 3))
            && (next_100.with(|rc| *rc.borrow()) == 0)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_11() });
    ({ test_12() });
    ({ test_13() });
    ({ test_15() });
    ({ test_16() });
    ({ test_17() });
    ({ test_19() });
    ({ test_22() });
    ({ test_23() });
    ({ test_26(true) });
    ({ test_27(true) });
    ({ test_28(false) });
    ({ test_29() });
    ({ test_30() });
    ({ test_31() });
    ({ test_32() });
    ({ test_33() });
    ({ test_35() });
    ({ test_37() });
    ({ test_38() });
    ({ test_39() });
    ({ test_40() });
    ({ test_41() });
    ({ test_42() });
    ({ test_43() });
    ({ test_44() });
    ({ test_45() });
    ({ test_46() });
    ({ test_47() });
    ({ test_48() });
    ({ test_49(false) });
    ({ test_50(true) });
    ({ test_51() });
    ({ test_52() });
    ({ test_55() });
    ({ test_58() });
    ({ test_59() });
    ({ test_60() });
    ({ test_62() });
    ({ test_63() });
    ({ test_64() });
    ({ test_65() });
    ({ test_66() });
    ({ test_67() });
    ({ test_68() });
    ({ test_69() });
    ({ test_70() });
    ({ test_71() });
    ({ test_72() });
    ({ test_73() });
    ({ test_75() });
    ({ test_76() });
    ({ test_77() });
    ({ test_78() });
    ({ test_81() });
    ({ test_82(true) });
    ({ test_83() });
    ({ test_84() });
    ({ test_86() });
    ({ test_87() });
    ({ test_88() });
    ({ test_89() });
    ({ test_91() });
    ({ test_92() });
    ({ test_95() });
    ({ test_96() });
    ({ test_97(true) });
    ({ test_98() });
    ({ test_104() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_0.with(|_| ());
    let _ = destructions_1.with(|_| ());
    let _ = constructions_2.with(|_| ());
    let _ = alive_56.with(|_| ());
    let _ = seen_57.with(|_| ());
    let _ = order_99.with(|_| ());
    let _ = next_100.with(|_| ());
    let _ = first_101.with(|_| ());
    let _ = bound_102.with(|_| ());
    let _ = last_103.with(|_| ());
}
