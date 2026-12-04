extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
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
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(to_i32, LvalueRef<Const<Meters >>, i32 )]
#[byte_size(4)]
pub struct Meters {
    #[offset(0)]
    pub value: i32,
}
impl Meters {
    pub fn to_i32(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.value);
    }
}
impl Cpp17EqualityComparable for Meters {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Meters>>,
        __rhs: LvalueRef<Const<Meters>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ Meters::to_i32((__lhs).clone()) }) } == {
                ({ Meters::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_equal(__lhs: LvalueRef<Const<Meters>>, __rhs: LvalueRef<Const<Meters>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ Meters::to_i32((__lhs).clone()) }) } == {
            ({ Meters::to_i32((__rhs).clone()) })
        });
    }
}
impl WeaklyEqualityComparableWith for Meters {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Meters>>,
        __rhs: LvalueRef<Const<Meters>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ Meters::to_i32((__lhs).clone()) }) } != {
                ({ Meters::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Meters>>, __rhs: LvalueRef<Const<Meters>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ Meters::to_i32((__lhs).clone()) }) } != {
            ({ Meters::to_i32((__rhs).clone()) })
        });
    }
}
impl LessThanComparable for Meters {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Meters>>,
        __rhs: LvalueRef<Const<Meters>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ Meters::to_i32((__lhs).clone()) }) } < { ({ Meters::to_i32((__rhs).clone()) }) }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<Meters>>, __rhs: LvalueRef<Const<Meters>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ Meters::to_i32((__lhs).clone()) }) } < {
            ({ Meters::to_i32((__rhs).clone()) })
        });
    }
}
impl PartiallyOrderedWith for Meters {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<Meters>>,
        __rhs: LvalueRef<Const<Meters>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ Meters::to_i32((__lhs).clone()) }) } < { ({ Meters::to_i32((__rhs).clone()) }) }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<Meters>>, __rhs: LvalueRef<Const<Meters>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ Meters::to_i32((__lhs).clone()) }) } < {
            ({ Meters::to_i32((__rhs).clone()) })
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<Meters>>,
        __rhs: LvalueRef<Const<Meters>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ Meters::to_i32((__lhs).clone()) }) } > { ({ Meters::to_i32((__rhs).clone()) }) }),
        );
    }
    fn is_greater(__lhs: LvalueRef<Const<Meters>>, __rhs: LvalueRef<Const<Meters>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ Meters::to_i32((__lhs).clone()) }) } > {
            ({ Meters::to_i32((__rhs).clone()) })
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<Meters>>,
        __rhs: LvalueRef<Const<Meters>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ Meters::to_i32((__lhs).clone()) }) } <= {
                ({ Meters::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less_equal(__lhs: LvalueRef<Const<Meters>>, __rhs: LvalueRef<Const<Meters>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ Meters::to_i32((__lhs).clone()) }) } <= {
            ({ Meters::to_i32((__rhs).clone()) })
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<Meters>>,
        __rhs: LvalueRef<Const<Meters>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ Meters::to_i32((__lhs).clone()) }) } >= {
                ({ Meters::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<Meters>>, __rhs: LvalueRef<Const<Meters>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ Meters::to_i32((__lhs).clone()) }) } >= {
            ({ Meters::to_i32((__rhs).clone()) })
        });
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, LvalueRef<Const<Celsius >>)]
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
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, LvalueRef<Const<Celsius >>)]
#[constructor(constructor_2, RvalueRef<Celsius >)]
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
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, Celsius)]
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
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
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
impl Constructor<()> for Fallback {
    fn constructor(this: Ptr<Self>, _: ()) {
        {
            Fallback::constructor_1(this.clone(), -1_i32);
        }
    }
}
impl Default for Fallback {
    fn default() -> Self {
        {
            {
                let __v: Value<Fallback> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Fallback::constructor_1(__v.as_pointer(), -1_i32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, LvalueRef<Counter >)]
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
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1_1, LvalueRef<Const<Celsius >>)]
#[byte_size(4)]
pub struct Tag {
    #[offset(0)]
    pub code: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, Pointer<Const<i8 >>)]
#[byte_size(4)]
pub struct Name {
    #[offset(0)]
    pub len: i32,
}
impl Name {
    pub fn constructor_1(this: Ptr<Self>, s: Pointer<Const<i8>>) {
        let mut s = s.as_pointer();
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
        Rc::new(RefCell::new(2_u32)),
    )));
    assert!(({ ((*(*widened.borrow()).0.borrow()) == -1_i64) }));
    assert!(({ ((*(*widened.borrow()).1.borrow()) == 2_u32) }));
    let from_ints: Value<(Value<Celsius>, Value<Celsius>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Celsius::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Celsius::constructor_1(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*from_ints.borrow()).0.borrow()).degrees } == 1));
    assert!(({ (*(*from_ints.borrow()).1.borrow()).degrees } == 2));
    let m: Value<Meters> = Rc::new(RefCell::new(Meters { value: 7 }));
    let from_operators: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ Meters::to_i32(m.as_pointer()) }))),
        Rc::new(RefCell::new((({ Meters::to_i32(m.as_pointer()) }) as i64))),
    )));
    assert!(({ ((*(*from_operators.borrow()).0.borrow()) == 7) }));
    assert!(({ ((*(*from_operators.borrow()).1.borrow()) == 7_i64) }));
    let from_moved_pair: Value<(Value<i64>, Value<f64>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(3)),
            Rc::new(RefCell::new(4)),
        )))
        .as_pointer(),)
        {
            (__tmp_0,) => {
                object!(__first, i64, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).0.as_pointer()
                    ),)
                ));
                object!(__second, f64, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer()
                    ),)
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(({ ((*(*from_moved_pair.borrow()).0.borrow()) == 3_i64) }));
    assert!(({ ((*(*from_moved_pair.borrow()).1.borrow()) == 4_f64) }));
    let ints: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(5)),
        Rc::new(RefCell::new(6)),
    )));
    let from_copied_pair: Value<(Value<Celsius>, Value<i64>)> = Rc::new(RefCell::new({
        object!(__first, Celsius, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).0.as_pointer()
            ),)
        ));
        object!(__second, i64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).1.as_pointer()
            ),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_copied_pair.borrow()).0.borrow()).degrees } == 5));
    assert!(({ ((*(*from_copied_pair.borrow()).1.borrow()) == 6_i64) }));
    let meters: Value<(Value<Meters>, Value<Meters>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((Meters { value: 8 }))),
        Rc::new(RefCell::new((Meters { value: 9 }))),
    )));
    let from_operator_pair: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new({
        object!(__first, i32, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Meters>>::bind(
                (*meters.borrow()).0.as_pointer()
            ),)
        ));
        object!(__second, i32, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Meters>>::bind(
                (*meters.borrow()).1.as_pointer()
            ),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ ((*(*from_operator_pair.borrow()).0.borrow()) == 8) }));
    assert!(({ ((*(*from_operator_pair.borrow()).1.borrow()) == 9) }));
    let celsius: Value<(Value<Celsius>, Value<Celsius>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Celsius::constructor_1(__v.as_pointer(), 10);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Celsius::constructor_1(__v.as_pointer(), 11);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    let from_record_pair: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new({
        object!(__first, Label, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).0.as_pointer()
            ),)
        ));
        object!(__second, Owner, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).1.as_pointer()
            ),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_record_pair.borrow()).0.borrow()).id } == 10));
    assert!(({ (*(*from_record_pair.borrow()).1.borrow()).copied } == 11));
    assert!(({ (*(*from_record_pair.borrow()).1.borrow()).taken } == 0));
    let from_moved_record_pair: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 12);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 13);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
        )))
        .as_pointer(),)
        {
            (__tmp_1,) => {
                object!(__first, Label, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_1.upgrade().deref()).0.as_pointer()
                    ),)
                ));
                object!(__second, Owner, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_1.upgrade().deref()).1.as_pointer()
                    ),)
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(({ (*(*from_moved_record_pair.borrow()).0.borrow()).id } == 12));
    assert!(({ (*(*from_moved_record_pair.borrow()).1.borrow()).taken } == 13));
    assert!(({ (*(*from_moved_record_pair.borrow()).1.borrow()).copied } == 0));
    let from_by_value_pair: Value<(Value<Holder>, Value<Holder>)> = Rc::new(RefCell::new({
        object!(__first, Holder, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).0.as_pointer()
            ),)
        ));
        object!(__second, Holder, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).1.as_pointer()
            ),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_by_value_pair.borrow()).0.borrow()).value } == 10));
    assert!(({ (*(*from_by_value_pair.borrow()).1.borrow()).value } == 11));
    let from_moved_by_value_pair: Value<(Value<Holder>, Value<Holder>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 14);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Celsius::constructor_1(__v.as_pointer(), 15);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
        )))
        .as_pointer(),)
        {
            (__tmp_2,) => {
                object!(__first, Holder, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_2.upgrade().deref()).0.as_pointer()
                    ),)
                ));
                object!(__second, Holder, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_2.upgrade().deref()).1.as_pointer()
                    ),)
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(({ (*(*from_moved_by_value_pair.borrow()).0.borrow()).value } == 14));
    assert!(({ (*(*from_moved_by_value_pair.borrow()).1.borrow()).value } == 15));
    object!(defaulted, Fallback::constructor_1(-1_i32));
    assert!(({ (*defaulted.borrow()).value } == -1_i32));
    let from_defaulted_ctor: Value<(Value<Fallback>, Value<i64>)> = Rc::new(RefCell::new({
        object!(__first, Fallback, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).0.as_pointer()
            ),)
        ));
        object!(__second, i64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).1.as_pointer()
            ),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_defaulted_ctor.borrow()).0.borrow()).value } == 5));
    assert!(({ ((*(*from_defaulted_ctor.borrow()).1.borrow()) == 6_i64) }));
    let counter: Value<Counter> = Rc::new(RefCell::new(Counter { hits: 3 }));
    let forwarded_mutable_ref: Value<(Value<Observer>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Observer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Observer::constructor_1(__v.as_pointer(), LvalueRef::bind(counter.as_pointer()));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new(0)),
    )));
    assert!(({ (*(*forwarded_mutable_ref.borrow()).0.borrow()).seen } == 3));
    assert!(({ (*counter.borrow()).hits } == 4));
    let from_template_ctor: Value<(Value<Tag>, Value<Tag>)> = Rc::new(RefCell::new({
        object!(__first, Tag, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).0.as_pointer()
            ),)
        ));
        object!(__second, Tag, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).1.as_pointer()
            ),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_template_ctor.borrow()).0.borrow()).code } == 110));
    assert!(({ (*(*from_template_ctor.borrow()).1.borrow()).code } == 111));
    object!(lvalue_source, Celsius::constructor_1(16));
    object!(moved_source, Celsius::constructor_1(17));
    let forwarded_records: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Label> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Label::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(lvalue_source.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Owner> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Owner::constructor_2(__v.as_pointer(), RvalueRef::bind(moved_source.as_pointer()));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*forwarded_records.borrow()).0.borrow()).id } == 16));
    assert!(({ (*(*forwarded_records.borrow()).1.borrow()).taken } == 17));
    assert!(({ (*(*forwarded_records.borrow()).1.borrow()).copied } == 0));
    let from_string_literals: Value<(Value<Name>, Value<Name>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Name> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Name::constructor_1(
                __v.as_pointer(),
                Pointer::bind(Ptr::<i8>::from_string_literal(b"ab")),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Name> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Name::constructor_1(
                __v.as_pointer(),
                Pointer::bind(Ptr::<i8>::from_string_literal(b"cde")),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*from_string_literals.borrow()).0.borrow()).len } == 2));
    assert!(({ (*(*from_string_literals.borrow()).1.borrow()).len } == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
