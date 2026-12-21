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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl Celsius {
    pub fn constructor_1(this: Ptr<Self>, mut d: i32) {
        field!(this, degrees).write(d);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Meters {
    #[offset(0)]
    pub value: i32,
}
impl Meters {
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Label {
    #[offset(0)]
    pub id: i32,
}
impl Label {
    pub fn constructor_1(this: Ptr<Self>, c: LvalueRef<Const<Celsius>>) {
        let c = c.as_pointer();
        field!(this, id).write(c.with(|__s| __s.degrees));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    pub taken: i32,
    #[offset(4)]
    pub copied: i32,
}
impl Owner {
    pub fn constructor_1(this: Ptr<Self>, c: LvalueRef<Const<Celsius>>) {
        let c = c.as_pointer();
        field!(this, taken).write(0);
        field!(this, copied).write(c.with(|__s| __s.degrees));
    }
    pub fn constructor_2(this: Ptr<Self>, c: RvalueRef<Celsius>) {
        let c = c.as_pointer();
        field!(this, taken).write(c.with(|__s| __s.degrees));
        field!(this, copied).write(0);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Holder {
    #[offset(0)]
    pub value: i32,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>, mut c: Celsius) {
        field!(this, value).write(c.degrees);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Fallback {
    #[offset(0)]
    pub value: i32,
}
impl Fallback {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Span {
    #[offset(0)]
    pub total: i32,
}
impl Span {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, total).write((x + y));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Gauge {
    #[offset(0)]
    pub value: i32,
}
impl Gauge {
    pub fn operator_assign_1(this: LvalueRef<Self>, mut v: i32) -> LvalueRef<Gauge> {
        let this = this.as_pointer();
        field!(this, value).write((v * 2));
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Observer {
    #[offset(0)]
    pub seen: i32,
}
impl Observer {
    pub fn constructor_1(this: Ptr<Self>, c: LvalueRef<Counter>) {
        let c = c.as_pointer();
        field!(this, seen).write(c.with(|__s| __s.hits));
        field!(c, hits).with_mut(|__v| __v.postfix_inc());
    }
}
impl Tag {
    pub fn constructor_1_1(this: Ptr<Self>, u: LvalueRef<Const<Celsius>>) {
        let u = u.as_pointer();
        field!(this, code).write((u.with(|__s| __s.degrees) + 100));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Tag {
    #[offset(0)]
    pub code: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Name {
    #[offset(0)]
    pub len: i32,
}
impl Name {
    pub fn constructor_1(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, len).write(0);
        'loop_: while ((elem!(s, this.with(|__s| __s.len)).read()) != 0) {
            field!(this, len).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let widened: Value<(Value<i64>, Value<u32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((-1_i32 as i64))),
        Rc::new(RefCell::new((2_u32))),
    )));
    assert!(
        ((({ (*widened.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == -1_i64)
    );
    assert!(
        ((({ (*widened.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 2_u32)
    );
    let from_ints: Value<(Value<Celsius>, Value<Celsius>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
        Rc::new(RefCell::new(
            ({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 2);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
    )));
    assert!(
        (({ (*from_ints.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.degrees)
            == 1)
    );
    assert!(
        (({ (*from_ints.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.degrees)
            == 2)
    );
    let m: Value<Meters> = Rc::new(RefCell::new(Meters { value: 7 }));
    let from_operators: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({ Meters::to_i32(LvalueRef::bind(m.as_pointer())) }),
        )),
        Rc::new(RefCell::new(
            (({ Meters::to_i32(LvalueRef::bind(m.as_pointer())) }) as i64),
        )),
    )));
    assert!(
        ((({
            (*from_operators.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 7)
    );
    assert!(
        ((({
            (*from_operators.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 7_i64)
    );
    object!(
        from_moved_pair,
        ((Value<i64>, Value<f64>)),
        |from_moved_pair| {
            temporary!(__tmp_1: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_1 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((3))),
                    Rc::new(RefCell::new((4)))
                )))
            ),)
            {
                (__tmp_0,) => {
                    <i64 as Constructor<_>>::construct(
                        (from_moved_pair.clone()).with(|__p| __p.0.as_pointer()),
                        ((*__tmp_0.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                    );
                    <f64 as Constructor<_>>::construct(
                        (from_moved_pair.clone()).with(|__p| __p.1.as_pointer()),
                        ((*__tmp_0.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                    );
                }
            }
        }
    );
    assert!(
        ((({
            (*from_moved_pair.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 3_i64)
    );
    assert!(
        ((({
            (*from_moved_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 4_f64)
    );
    let ints: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((5))),
        Rc::new(RefCell::new((6))),
    )));
    object!(
        from_copied_pair,
        ((Value<Celsius>, Value<i64>)),
        |from_copied_pair| {
            <Celsius as Constructor<_>>::construct(
                (from_copied_pair.clone()).with(|__p| __p.0.as_pointer()),
                ((*ints.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            <i64 as Constructor<_>>::construct(
                (from_copied_pair.clone()).with(|__p| __p.1.as_pointer()),
                ((*ints.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
        }
    );
    assert!(
        (({
            (*from_copied_pair.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.degrees)
            == 5)
    );
    assert!(
        ((({
            (*from_copied_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 6_i64)
    );
    let meters: Value<(Value<Meters>, Value<Meters>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((Meters { value: 8 }))),
        Rc::new(RefCell::new((Meters { value: 9 }))),
    )));
    object!(
        from_operator_pair,
        ((Value<i32>, Value<i32>)),
        |from_operator_pair| {
            <i32 as Constructor<_>>::construct(
                (from_operator_pair.clone()).with(|__p| __p.0.as_pointer()),
                ((*meters.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            <i32 as Constructor<_>>::construct(
                (from_operator_pair.clone()).with(|__p| __p.1.as_pointer()),
                ((*meters.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
        }
    );
    assert!(
        ((({
            (*from_operator_pair.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 8)
    );
    assert!(
        ((({
            (*from_operator_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 9)
    );
    let celsius: Value<(Value<Celsius>, Value<Celsius>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 10);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
        Rc::new(RefCell::new(
            ({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 11);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
    )));
    object!(
        from_record_pair,
        ((Value<Label>, Value<Owner>)),
        |from_record_pair| {
            <Label as Constructor<_>>::construct(
                (from_record_pair.clone()).with(|__p| __p.0.as_pointer()),
                ((*celsius.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            <Owner as Constructor<_>>::construct(
                (from_record_pair.clone()).with(|__p| __p.1.as_pointer()),
                ((*celsius.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
        }
    );
    assert!(
        (({
            (*from_record_pair.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.id)
            == 10)
    );
    assert!(
        (({
            (*from_record_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.copied)
            == 11)
    );
    assert!(
        (({
            (*from_record_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.taken)
            == 0)
    );
    object!(
        from_moved_record_pair,
        ((Value<Label>, Value<Owner>)),
        |from_moved_record_pair| {
            temporary!(__tmp_3: Value<(Value<Celsius>, Value<Celsius>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_3 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(
                        ({
                            let __v: Value<Celsius> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Celsius::constructor_1(__v.as_pointer(), 12);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })
                    )),
                    Rc::new(RefCell::new(
                        ({
                            let __v: Value<Celsius> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Celsius::constructor_1(__v.as_pointer(), 13);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })
                    ))
                )))
            ),)
            {
                (__tmp_2,) => {
                    <Label as Constructor<_>>::construct(
                        (from_moved_record_pair.clone()).with(|__p| __p.0.as_pointer()),
                        ((*__tmp_2.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                    );
                    <Owner as Constructor<_>>::construct(
                        (from_moved_record_pair.clone()).with(|__p| __p.1.as_pointer()),
                        ((*__tmp_2.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                    );
                }
            }
        }
    );
    assert!(
        (({
            (*from_moved_record_pair.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.id)
            == 12)
    );
    assert!(
        (({
            (*from_moved_record_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.taken)
            == 13)
    );
    assert!(
        (({
            (*from_moved_record_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.copied)
            == 0)
    );
    object!(
        from_by_value_pair,
        ((Value<Holder>, Value<Holder>)),
        |from_by_value_pair| {
            <Holder as Constructor<_>>::construct(
                (from_by_value_pair.clone()).with(|__p| __p.0.as_pointer()),
                ((*celsius.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            <Holder as Constructor<_>>::construct(
                (from_by_value_pair.clone()).with(|__p| __p.1.as_pointer()),
                ((*celsius.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
        }
    );
    assert!(
        (({
            (*from_by_value_pair.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.value)
            == 10)
    );
    assert!(
        (({
            (*from_by_value_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.value)
            == 11)
    );
    object!(
        from_moved_by_value_pair,
        ((Value<Holder>, Value<Holder>)),
        |from_moved_by_value_pair| {
            temporary!(__tmp_5: Value<(Value<Celsius>, Value<Celsius>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_5 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(
                        ({
                            let __v: Value<Celsius> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Celsius::constructor_1(__v.as_pointer(), 14);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })
                    )),
                    Rc::new(RefCell::new(
                        ({
                            let __v: Value<Celsius> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Celsius::constructor_1(__v.as_pointer(), 15);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })
                    ))
                )))
            ),)
            {
                (__tmp_4,) => {
                    <Holder as Constructor<_>>::construct(
                        (from_moved_by_value_pair.clone()).with(|__p| __p.0.as_pointer()),
                        ((*__tmp_4.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                    );
                    <Holder as Constructor<_>>::construct(
                        (from_moved_by_value_pair.clone()).with(|__p| __p.1.as_pointer()),
                        ((*__tmp_4.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                    );
                }
            }
        }
    );
    assert!(
        (({
            (*from_moved_by_value_pair.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.value)
            == 14)
    );
    assert!(
        (({
            (*from_moved_by_value_pair.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.value)
            == 15)
    );
    object!(defaulted, Fallback::constructor_1(-1_i32));
    assert!(({ (*defaulted.borrow()).value } == -1_i32));
    object!(
        from_defaulted_ctor,
        ((Value<Fallback>, Value<i64>)),
        |from_defaulted_ctor| {
            <Fallback as Constructor<_>>::construct(
                (from_defaulted_ctor.clone()).with(|__p| __p.0.as_pointer()),
                ((*ints.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            <i64 as Constructor<_>>::construct(
                (from_defaulted_ctor.clone()).with(|__p| __p.1.as_pointer()),
                ((*ints.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
        }
    );
    assert!(
        (({
            (*from_defaulted_ctor.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.value)
            == 5)
    );
    assert!(
        ((({
            (*from_defaulted_ctor.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 6_i64)
    );
    object!(
        from_default_argument,
        ((Value<Span>, Value<i64>)),
        |from_default_argument| {
            <Span as Constructor<_>>::construct(
                (from_default_argument.clone()).with(|__p| __p.0.as_pointer()),
                ((*ints.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            <i64 as Constructor<_>>::construct(
                (from_default_argument.clone()).with(|__p| __p.1.as_pointer()),
                ((*ints.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
        }
    );
    assert!(
        (({
            (*from_default_argument.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.total)
            == 15)
    );
    assert!(
        ((({
            (*from_default_argument.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 6_i64)
    );
    let assigned: Value<(Value<Gauge>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(<Gauge>::default())),
        Rc::new(RefCell::new(0_i64)),
    )));
    ({
        {
            let (__first, __second) =
                (assigned.as_pointer()).with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            <Gauge as AssignableFrom<_>>::assign_from(
                __first.bind_lvalue(),
                (*ints.borrow()).0.as_pointer().bind_lvalue_const(),
            );
            <i64 as AssignableFrom<_>>::assign_from(
                __second.bind_lvalue(),
                (*ints.borrow()).1.as_pointer().bind_lvalue_const(),
            );
            (assigned.as_pointer()).bind_lvalue()
        }
    });
    assert!(
        (({ (*assigned.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.value)
            == 10)
    );
    assert!(
        ((({ (*assigned.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 6_i64)
    );
    {
        temporary!(__tmp_7: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_7 = Rc::new(RefCell::new((
                Rc::new(RefCell::new((7))),
                Rc::new(RefCell::new((8)))
            )))
        ),)
        {
            (__tmp_6,) => {
                ({
                    {
                        let (__first, __second) = (assigned.as_pointer())
                            .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
                        <Gauge as AssignableFrom<_>>::assign_from(
                            __first.bind_lvalue(),
                            (*__tmp_6.upgrade().deref()).0.as_pointer().bind_rvalue(),
                        );
                        <i64 as AssignableFrom<_>>::assign_from(
                            __second.bind_lvalue(),
                            (*__tmp_6.upgrade().deref()).1.as_pointer().bind_rvalue(),
                        );
                        (assigned.as_pointer()).bind_lvalue()
                    }
                })
            }
        }
    };
    assert!(
        (({ (*assigned.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .with(|__s| __s.value)
            == 14)
    );
    assert!(
        ((({ (*assigned.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 8_i64)
    );
    let counter: Value<Counter> = Rc::new(RefCell::new(Counter { hits: 3 }));
    let forwarded_mutable_ref: Value<(Value<Observer>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                let __v: Value<Observer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Observer::constructor_1(__v.as_pointer(), LvalueRef::bind(counter.as_pointer()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
        Rc::new(RefCell::new((0))),
    )));
    assert!(
        (({
            (*forwarded_mutable_ref.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.seen)
            == 3)
    );
    assert!(({ (*counter.borrow()).hits } == 4));
    object!(
        from_template_ctor,
        ((Value<Tag>, Value<Tag>)),
        |from_template_ctor| {
            <Tag as Constructor<_>>::construct(
                (from_template_ctor.clone()).with(|__p| __p.0.as_pointer()),
                ((*celsius.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            <Tag as Constructor<_>>::construct(
                (from_template_ctor.clone()).with(|__p| __p.1.as_pointer()),
                ((*celsius.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
        }
    );
    assert!(
        (({
            (*from_template_ctor.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.code)
            == 110)
    );
    assert!(
        (({
            (*from_template_ctor.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.code)
            == 111)
    );
    object!(lvalue_source, Celsius::constructor_1(16));
    object!(moved_source, Celsius::constructor_1(17));
    let forwarded_records: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                let __v: Value<Label> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Label::constructor_1(
                    __v.as_pointer(),
                    LvalueRef::bind(lvalue_source.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
        Rc::new(RefCell::new(
            ({
                let __v: Value<Owner> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Owner::constructor_2(__v.as_pointer(), RvalueRef::bind(moved_source.as_pointer()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
    )));
    assert!(
        (({
            (*forwarded_records.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.id)
            == 16)
    );
    assert!(
        (({
            (*forwarded_records.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.taken)
            == 17)
    );
    assert!(
        (({
            (*forwarded_records.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.copied)
            == 0)
    );
    let from_string_literals: Value<(Value<Name>, Value<Name>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                let __v: Value<Name> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Name::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"ab"));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
        Rc::new(RefCell::new(
            ({
                let __v: Value<Name> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Name::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"cde"));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
    )));
    assert!(
        (({
            (*from_string_literals.borrow())
                .0
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.len)
            == 2)
    );
    assert!(
        (({
            (*from_string_literals.borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.len)
            == 3)
    );
    return 0;
}
impl Constructor<(LvalueRef<Const<i32>>,)> for Celsius {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Celsius::constructor_1(__return.clone(), (args.read()));
    }
}
impl Constructor<(LvalueRef<Const<Celsius>>,)> for Label {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Celsius>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Label::constructor_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Celsius>>,)> for Owner {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Celsius>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Owner::constructor_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Celsius>,)> for Label {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Celsius>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Label::constructor_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Celsius>,)> for Owner {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Celsius>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Owner::constructor_2(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Celsius>>,)> for Holder {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Celsius>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Holder::constructor_1(__return.clone(), args.read());
    }
}
impl Constructor<(RvalueRef<Celsius>,)> for Holder {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Celsius>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Holder::constructor_1(__return.clone(), args.read());
    }
}
impl Constructor<(LvalueRef<Const<i32>>,)> for Fallback {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Fallback::constructor_1(__return.clone(), (args.read()));
    }
}
impl Constructor<(LvalueRef<Const<i32>>,)> for Span {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Span::constructor_1(__return.clone(), (args.read()), 10);
    }
}
impl AssignableFrom<LvalueRef<Const<i32>>> for Gauge {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Const<i32>>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind(
            ({ Self::operator_assign_1(LvalueRef::bind((lhs).clone()), (rhs.read())) })
                .as_pointer(),
        )
    }
}
impl AssignableFrom<RvalueRef<i32>> for Gauge {
    fn assign_from(lhs: LvalueRef<Self>, rhs: RvalueRef<i32>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind(
            ({ Self::operator_assign_1(LvalueRef::bind((lhs).clone()), (rhs.read())) })
                .as_pointer(),
        )
    }
}
impl Constructor<(LvalueRef<Const<Celsius>>,)> for Tag {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Celsius>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Tag::constructor_1_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl ConversionFunction<i32> for Meters {
    fn convert(__return: Ptr<i32>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_i32(LvalueRef::bind((from).clone())) }));
    }
}
impl Constructor<()> for Gauge {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
