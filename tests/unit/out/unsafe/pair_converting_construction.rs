extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
pub struct Celsius {
    pub degrees: i32,
}
impl Celsius {
    pub unsafe fn constructor_1(this: *mut Self, mut d: i32) {
        (&raw mut (*this).degrees).write(d);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(to_i32, LvalueRefUnsafe<Const<Meters >>, i32 )]
pub struct Meters {
    pub value: i32,
}
impl Meters {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).value;
    }
}
impl Cpp17EqualityComparableUnsafe for Meters {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        __return.write(
            ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
                == (unsafe { Meters::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        return ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
            == (unsafe { Meters::to_i32(&raw const (*__rhs)) }));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Meters {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        __return.write(
            ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
                != (unsafe { Meters::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        return ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
            != (unsafe { Meters::to_i32(&raw const (*__rhs)) }));
    }
}
impl LessThanComparableUnsafe for Meters {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        __return.write(
            ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
                < (unsafe { Meters::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        return ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
            < (unsafe { Meters::to_i32(&raw const (*__rhs)) }));
    }
}
impl PartiallyOrderedWithUnsafe for Meters {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        __return.write(
            ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
                < (unsafe { Meters::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        return ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
            < (unsafe { Meters::to_i32(&raw const (*__rhs)) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        __return.write(
            ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
                > (unsafe { Meters::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        return ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
            > (unsafe { Meters::to_i32(&raw const (*__rhs)) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        __return.write(
            ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
                <= (unsafe { Meters::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        return ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
            <= (unsafe { Meters::to_i32(&raw const (*__rhs)) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        __return.write(
            ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
                >= (unsafe { Meters::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Meters>>,
        __rhs: LvalueRefUnsafe<Const<Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Meters);
        let __rhs = (__rhs.as_ptr() as *const Meters);
        return ((unsafe { Meters::to_i32(&raw const (*__lhs)) })
            >= (unsafe { Meters::to_i32(&raw const (*__rhs)) }));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, LvalueRefUnsafe<Const<Celsius >>)]
pub struct Label {
    pub id: i32,
}
impl Label {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRefUnsafe<Const<Celsius>>) {
        let c = (c.as_ptr() as *const Celsius);
        (&raw mut (*this).id).write((*c).degrees);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, LvalueRefUnsafe<Const<Celsius >>)]
#[constructor(constructor_2, RvalueRefUnsafe<Celsius >)]
pub struct Owner {
    pub taken: i32,
    pub copied: i32,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRefUnsafe<Const<Celsius>>) {
        let c = (c.as_ptr() as *const Celsius);
        (&raw mut (*this).taken).write(0);
        (&raw mut (*this).copied).write((*c).degrees);
    }
    pub unsafe fn constructor_2(this: *mut Self, c: RvalueRefUnsafe<Celsius>) {
        let c = (c.as_ptr() as *mut Celsius);
        (&raw mut (*this).taken).write((*c).degrees);
        (&raw mut (*this).copied).write(0);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, Celsius)]
pub struct Holder {
    pub value: i32,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self, mut c: Celsius) {
        (&raw mut (*this).value).write(c.degrees);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
pub struct Fallback {
    pub value: i32,
}
impl Fallback {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConstructorUnsafe<()> for Fallback {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            Fallback::constructor_1(this, -1_i32);
        }
    }
}
impl Default for Fallback {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Fallback = ZeroInitializationUnsafe::zero_init();
                Fallback::constructor_1(&raw mut __v, -1_i32);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Counter {
    pub hits: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, LvalueRefUnsafe<Counter >)]
pub struct Observer {
    pub seen: i32,
}
impl Observer {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRefUnsafe<Counter>) {
        let c = (c.as_ptr() as *mut Counter);
        (&raw mut (*this).seen).write((*c).hits);
        (*c).hits.postfix_inc();
    }
}
impl Tag {
    pub unsafe fn constructor_1_1(this: *mut Self, u: LvalueRefUnsafe<Const<Celsius>>) {
        let u = (u.as_ptr() as *const Celsius);
        (&raw mut (*this).code).write((((*u).degrees) + (100)));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1_1, LvalueRefUnsafe<Const<Celsius >>)]
pub struct Tag {
    pub code: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, PointerUnsafe<Const<libc::c_char >>)]
pub struct Name {
    pub len: i32,
}
impl Name {
    pub unsafe fn constructor_1(this: *mut Self, s: PointerUnsafe<Const<libc::c_char>>) {
        let mut s = (s.as_ptr() as *const libc::c_char);
        (&raw mut (*this).len).write(0);
        'loop_: while ((*s.offset(((*this).len) as isize)) != 0) {
            (*this).len.prefix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut widened: (i64, u32) = ((-1_i32 as i64), 2_u32);
    assert!(((widened.0) == (-1_i64)));
    assert!(((widened.1) == (2_u32)));
    let mut from_ints: (Celsius, Celsius) = (
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 1);
            __v
        },
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 2);
            __v
        },
    );
    assert!(((from_ints.0.degrees) == (1)));
    assert!(((from_ints.1.degrees) == (2)));
    let mut m: Meters = Meters { value: 7 };
    let mut from_operators: (i32, i64) = (
        (unsafe { Meters::to_i32(&raw const m) }),
        ((unsafe { Meters::to_i32(&raw const m) }) as i64),
    );
    assert!(((from_operators.0) == (7)));
    assert!(((from_operators.1) == (7_i64)));
    let mut from_moved_pair: (i64, f64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_0,) => {
            object_unsafe!(__first, i64, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),)
            ));
            object_unsafe!(__second, f64, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).1),)
            ));
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!(((from_moved_pair.0) == (3_i64)));
    assert!(((from_moved_pair.1) == (4_f64)));
    let mut ints: (i32, i32) = (5, 6);
    let mut from_copied_pair: (Celsius, i64) = {
        object_unsafe!(__first, Celsius, |__this| {
            ConstructibleFromUnsafe::construct(
                __this,
                (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.0),),
            )
        });
        object_unsafe!(__second, i64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.1),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_copied_pair.0.degrees) == (5)));
    assert!(((from_copied_pair.1) == (6_i64)));
    let mut meters: (Meters, Meters) = ((Meters { value: 8 }), (Meters { value: 9 }));
    let mut from_operator_pair: (i32, i32) = {
        object_unsafe!(__first, i32, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<Meters>>::bind(&raw const meters.0),)
        ));
        object_unsafe!(__second, i32, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<Meters>>::bind(&raw const meters.1),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_operator_pair.0) == (8)));
    assert!(((from_operator_pair.1) == (9)));
    let mut celsius: (Celsius, Celsius) = (
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 10);
            __v
        },
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 11);
            __v
        },
    );
    let mut from_record_pair: (Label, Owner) = {
        object_unsafe!(__first, Label, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0
            ),)
        ));
        object_unsafe!(
            __second,
            Owner,
            |__this| ConstructibleFromUnsafe::construct(
                __this,
                (LvalueRefUnsafe::<Const<Celsius>>::bind(
                    &raw const celsius.1
                ),)
            )
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_record_pair.0.id) == (10)));
    assert!(((from_record_pair.1.copied) == (11)));
    assert!(((from_record_pair.1.taken) == (0)));
    let mut from_moved_record_pair: (Label, Owner) = match ((&mut (
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 12);
            __v
        },
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 13);
            __v
        },
    ) as *mut (Celsius, Celsius)),)
    {
        (__tmp_1,) => {
            object_unsafe!(__first, Label, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_1).0),)
            ));
            object_unsafe!(
                __second,
                Owner,
                |__this| ConstructibleFromUnsafe::construct(
                    __this,
                    (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_1).1),)
                )
            );
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!(((from_moved_record_pair.0.id) == (12)));
    assert!(((from_moved_record_pair.1.taken) == (13)));
    assert!(((from_moved_record_pair.1.copied) == (0)));
    let mut from_by_value_pair: (Holder, Holder) = {
        object_unsafe!(
            __first,
            Holder,
            |__this| ConstructibleFromUnsafe::construct(
                __this,
                (LvalueRefUnsafe::<Const<Celsius>>::bind(
                    &raw const celsius.0
                ),)
            )
        );
        object_unsafe!(__second, Holder, |__this| {
            ConstructibleFromUnsafe::construct(
                __this,
                (LvalueRefUnsafe::<Const<Celsius>>::bind(
                    &raw const celsius.1,
                ),),
            )
        });
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_by_value_pair.0.value) == (10)));
    assert!(((from_by_value_pair.1.value) == (11)));
    let mut from_moved_by_value_pair: (Holder, Holder) = match ((&mut (
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 14);
            __v
        },
        {
            let mut __v: Celsius = ZeroInitializationUnsafe::zero_init();
            Celsius::constructor_1(&raw mut __v, 15);
            __v
        },
    ) as *mut (Celsius, Celsius)),)
    {
        (__tmp_2,) => {
            object_unsafe!(
                __first,
                Holder,
                |__this| ConstructibleFromUnsafe::construct(
                    __this,
                    (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_2).0),)
                )
            );
            object_unsafe!(__second, Holder, |__this| {
                ConstructibleFromUnsafe::construct(
                    __this,
                    (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_2).1),),
                )
            });
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!(((from_moved_by_value_pair.0.value) == (14)));
    assert!(((from_moved_by_value_pair.1.value) == (15)));
    object_unsafe!(defaulted, Fallback::constructor_1(-1_i32));
    assert!(((defaulted.value) == (-1_i32)));
    let mut from_defaulted_ctor: (Fallback, i64) = {
        object_unsafe!(__first, Fallback, |__this| {
            ConstructibleFromUnsafe::construct(
                __this,
                (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.0),),
            )
        });
        object_unsafe!(__second, i64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.1),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_defaulted_ctor.0.value) == (5)));
    assert!(((from_defaulted_ctor.1) == (6_i64)));
    let mut counter: Counter = Counter { hits: 3 };
    let mut forwarded_mutable_ref: (Observer, i32) = (
        {
            let mut __v: Observer = ZeroInitializationUnsafe::zero_init();
            Observer::constructor_1(&raw mut __v, LvalueRefUnsafe::bind(&mut counter));
            __v
        },
        0,
    );
    assert!(((forwarded_mutable_ref.0.seen) == (3)));
    assert!(((counter.hits) == (4)));
    let mut from_template_ctor: (Tag, Tag) = {
        object_unsafe!(__first, Tag, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0
            ),)
        ));
        object_unsafe!(__second, Tag, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.1
            ),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_template_ctor.0.code) == (110)));
    assert!(((from_template_ctor.1.code) == (111)));
    object_unsafe!(lvalue_source, Celsius::constructor_1(16));
    object_unsafe!(moved_source, Celsius::constructor_1(17));
    let mut forwarded_records: (Label, Owner) = (
        {
            let mut __v: Label = ZeroInitializationUnsafe::zero_init();
            Label::constructor_1(&raw mut __v, LvalueRefUnsafe::bind(&lvalue_source));
            __v
        },
        {
            let mut __v: Owner = ZeroInitializationUnsafe::zero_init();
            Owner::constructor_2(&raw mut __v, RvalueRefUnsafe::bind(&mut moved_source));
            __v
        },
    );
    assert!(((forwarded_records.0.id) == (16)));
    assert!(((forwarded_records.1.taken) == (17)));
    assert!(((forwarded_records.1.copied) == (0)));
    let mut from_string_literals: (Name, Name) = (
        {
            let mut __v: Name = ZeroInitializationUnsafe::zero_init();
            Name::constructor_1(&raw mut __v, PointerUnsafe::bind(c"ab".as_ptr()));
            __v
        },
        {
            let mut __v: Name = ZeroInitializationUnsafe::zero_init();
            Name::constructor_1(&raw mut __v, PointerUnsafe::bind(c"cde".as_ptr()));
            __v
        },
    );
    assert!(((from_string_literals.0.len) == (2)));
    assert!(((from_string_literals.1.len) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
