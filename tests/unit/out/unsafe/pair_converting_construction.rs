#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Meters {
    pub value: i32,
}
impl Meters {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Meters);
        return (*this).value;
    }
}
operators!(
    Meters,
    is_equal = |__lhs, __rhs| {
        ((Meters::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            == (Meters::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_not_equal = |__lhs, __rhs| {
        ((Meters::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            != (Meters::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_less = |__lhs, __rhs| {
        ((Meters::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            < (Meters::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_greater = |__lhs, __rhs| {
        ((Meters::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            > (Meters::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_less_equal = |__lhs, __rhs| {
        ((Meters::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            <= (Meters::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((Meters::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            >= (Meters::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Celsius >>)]
pub struct Label {
    pub id: i32,
}
impl Label {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRef<Const<Celsius>>) {
        let c = (c.as_ptr() as *const Celsius);
        (&raw mut (*this).id).write((*c).degrees);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<Celsius >>)]
#[constructor(constructor_2, RvalueRef<Celsius >)]
pub struct Owner {
    pub taken: i32,
    pub copied: i32,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRef<Const<Celsius>>) {
        let c = (c.as_ptr() as *const Celsius);
        (&raw mut (*this).taken).write(0);
        (&raw mut (*this).copied).write((*c).degrees);
    }
    pub unsafe fn constructor_2(this: *mut Self, c: RvalueRef<Celsius>) {
        let c = (c.as_ptr() as *mut Celsius);
        (&raw mut (*this).taken).write((*c).degrees);
        (&raw mut (*this).copied).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Fallback {
    pub value: i32,
}
impl Fallback {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
impl Constructor<()> for Fallback {
    unsafe fn constructor(this: *mut Self, _: ()) {
        Fallback::constructor_1(this, -1_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32, i32)]
pub struct Span {
    pub total: i32,
}
impl Span {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).total).write(((x) + (y)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Gauge {
    pub value: i32,
}
impl Gauge {
    pub unsafe fn operator_assign_1(this: LvalueRef<Self>, mut v: i32) -> LvalueRef<Gauge> {
        let this = (this.as_ptr() as *mut Gauge);
        (*this).value = ((v) * (2));
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub hits: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Counter >)]
pub struct Observer {
    pub seen: i32,
}
impl Observer {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRef<Counter>) {
        let c = (c.as_ptr() as *mut Counter);
        (&raw mut (*this).seen).write((*c).hits);
        (*c).hits.postfix_inc();
    }
}
impl Tag {
    pub unsafe fn constructor_1_1(this: *mut Self, u: LvalueRef<Const<Celsius>>) {
        let u = (u.as_ptr() as *const Celsius);
        (&raw mut (*this).code).write((((*u).degrees) + (100)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1_1, LvalueRef<Const<Celsius >>)]
pub struct Tag {
    pub code: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, *const libc::c_char )]
pub struct Name {
    pub len: i32,
}
impl Name {
    pub unsafe fn constructor_1(this: *mut Self, mut s: *const libc::c_char) {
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
    let mut widened: (i64, u32) = ((-1_i32 as i64), (2_u32));
    assert!(
        ((*(((&raw const (*(&mut widened as *const (i64, u32))).0).bind_lvalue_const()).as_ptr()
            as *mut i64))
            == (-1_i64))
    );
    assert!(
        ((*(((&raw const (*(&mut widened as *const (i64, u32))).1).bind_lvalue_const()).as_ptr()
            as *mut u32))
            == (2_u32))
    );
    let mut from_ints: (Celsius, Celsius) = (
        ({
            let mut __v: Celsius = ZeroInitialization::zero_init();
            Celsius::constructor_1(&raw mut __v, 1);
            __v
        }),
        ({
            let mut __v: Celsius = ZeroInitialization::zero_init();
            Celsius::constructor_1(&raw mut __v, 2);
            __v
        }),
    );
    assert!(
        (((*(((&raw const (*(&mut from_ints as *const (Celsius, Celsius))).0).bind_lvalue_const())
            .as_ptr() as *mut Celsius))
            .degrees) == (1))
    );
    assert!(
        (((*(((&raw const (*(&mut from_ints as *const (Celsius, Celsius))).1).bind_lvalue_const())
            .as_ptr() as *mut Celsius))
            .degrees) == (2))
    );
    let mut m: Meters = Meters { value: 7 };
    let mut from_operators: (i32, i64) = (
        (Meters::to_i32(LvalueRef::bind(&raw const m))),
        (Meters::to_i32(LvalueRef::bind(&raw const m)) as i64),
    );
    assert!(
        ((*(((&raw const (*(&mut from_operators as *const (i32, i64))).0).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (7))
    );
    assert!(
        ((*(((&raw const (*(&mut from_operators as *const (i32, i64))).1).bind_lvalue_const())
            .as_ptr() as *mut i64))
            == (7_i64))
    );
    object!(from_moved_pair, ((i64, f64)), |from_moved_pair| {
        temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_1 = ((3), (4))) as *mut (i32, i32)),) {
            (__tmp_0,) => {
                {
                    let (__return, (__arg0,)) = (
                        &raw mut (*(from_moved_pair)).0,
                        ((&mut (*__tmp_0).0).bind_rvalue(),),
                    );
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write(((*__arg0) as i64));
                };
                {
                    let (__return, (__arg0,)) = (
                        &raw mut (*(from_moved_pair)).1,
                        ((&mut (*__tmp_0).1).bind_rvalue(),),
                    );
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write(((*__arg0) as f64));
                };
            }
        }
    });
    assert!(
        ((*(((&raw const (*(&mut from_moved_pair as *const (i64, f64))).0).bind_lvalue_const())
            .as_ptr() as *mut i64))
            == (3_i64))
    );
    assert!(
        ((*(((&raw const (*(&mut from_moved_pair as *const (i64, f64))).1).bind_lvalue_const())
            .as_ptr() as *mut f64))
            == (4_f64))
    );
    let mut ints: (i32, i32) = ((5), (6));
    object!(from_copied_pair, ((Celsius, i64)), |from_copied_pair| {
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_copied_pair)).0,
                ((&(ints).0).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const i32);
            Celsius::constructor_1(__return, (*__arg0));
        };
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_copied_pair)).1,
                ((&(ints).1).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const i32);
            __return.write(((*__arg0) as i64));
        };
    });
    assert!(
        (((*(((&raw const (*(&mut from_copied_pair as *const (Celsius, i64))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Celsius))
            .degrees)
            == (5))
    );
    assert!(
        ((*(((&raw const (*(&mut from_copied_pair as *const (Celsius, i64))).1).bind_lvalue_const())
            .as_ptr() as *mut i64))
            == (6_i64))
    );
    let mut meters: (Meters, Meters) = ((Meters { value: 8 }), (Meters { value: 9 }));
    object!(from_operator_pair, ((i32, i32)), |from_operator_pair| {
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_operator_pair)).0,
                ((&(meters).0).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const Meters);
            __return.write(Meters::to_i32(LvalueRef::bind(&raw const (*__arg0))));
        };
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_operator_pair)).1,
                ((&(meters).1).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const Meters);
            __return.write(Meters::to_i32(LvalueRef::bind(&raw const (*__arg0))));
        };
    });
    assert!(
        ((*(((&raw const (*(&mut from_operator_pair as *const (i32, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (8))
    );
    assert!(
        ((*(((&raw const (*(&mut from_operator_pair as *const (i32, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (9))
    );
    let mut celsius: (Celsius, Celsius) = (
        ({
            let mut __v: Celsius = ZeroInitialization::zero_init();
            Celsius::constructor_1(&raw mut __v, 10);
            __v
        }),
        ({
            let mut __v: Celsius = ZeroInitialization::zero_init();
            Celsius::constructor_1(&raw mut __v, 11);
            __v
        }),
    );
    object!(from_record_pair, ((Label, Owner)), |from_record_pair| {
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_record_pair)).0,
                ((&(celsius).0).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const Celsius);
            Label::constructor_1(__return, LvalueRef::bind(__arg0));
        };
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_record_pair)).1,
                ((&(celsius).1).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const Celsius);
            Owner::constructor_1(__return, LvalueRef::bind(__arg0));
        };
    });
    assert!(
        (((*(((&raw const (*(&mut from_record_pair as *const (Label, Owner))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Label))
            .id)
            == (10))
    );
    assert!(
        (((*(((&raw const (*(&mut from_record_pair as *const (Label, Owner))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Owner))
            .copied)
            == (11))
    );
    assert!(
        (((*(((&raw const (*(&mut from_record_pair as *const (Label, Owner))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Owner))
            .taken)
            == (0))
    );
    object!(
        from_moved_record_pair,
        ((Label, Owner)),
        |from_moved_record_pair| {
            temporary!(__tmp_3: (Celsius, Celsius) = ZeroInitialization::zero_init());
            match ((temporary!(
                __tmp_3 = (
                    ({
                        let mut __v: Celsius = ZeroInitialization::zero_init();
                        Celsius::constructor_1(&raw mut __v, 12);
                        __v
                    }),
                    ({
                        let mut __v: Celsius = ZeroInitialization::zero_init();
                        Celsius::constructor_1(&raw mut __v, 13);
                        __v
                    })
                )
            ) as *mut (Celsius, Celsius)),)
            {
                (__tmp_2,) => {
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(from_moved_record_pair)).0,
                            ((&mut (*__tmp_2).0).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut Celsius);
                        Label::constructor_1(__return, LvalueRef::bind(__arg0));
                    };
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(from_moved_record_pair)).1,
                            ((&mut (*__tmp_2).1).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut Celsius);
                        Owner::constructor_2(__return, RvalueRef::bind(__arg0));
                    };
                }
            }
        }
    );
    assert!(
        (((*(((&raw const (*(&mut from_moved_record_pair as *const (Label, Owner))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Label))
            .id)
            == (12))
    );
    assert!(
        (((*(((&raw const (*(&mut from_moved_record_pair as *const (Label, Owner))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Owner))
            .taken)
            == (13))
    );
    assert!(
        (((*(((&raw const (*(&mut from_moved_record_pair as *const (Label, Owner))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Owner))
            .copied)
            == (0))
    );
    object!(
        from_by_value_pair,
        ((Holder, Holder)),
        |from_by_value_pair| {
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(from_by_value_pair)).0,
                    ((&(celsius).0).bind_lvalue_const(),),
                );
                let __arg0 = (__arg0.as_ptr() as *const Celsius);
                Holder::constructor_1(__return, (*__arg0));
            };
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(from_by_value_pair)).1,
                    ((&(celsius).1).bind_lvalue_const(),),
                );
                let __arg0 = (__arg0.as_ptr() as *const Celsius);
                Holder::constructor_1(__return, (*__arg0));
            };
        }
    );
    assert!(
        (((*(((&raw const (*(&mut from_by_value_pair as *const (Holder, Holder))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Holder))
            .value)
            == (10))
    );
    assert!(
        (((*(((&raw const (*(&mut from_by_value_pair as *const (Holder, Holder))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Holder))
            .value)
            == (11))
    );
    object!(
        from_moved_by_value_pair,
        ((Holder, Holder)),
        |from_moved_by_value_pair| {
            temporary!(__tmp_5: (Celsius, Celsius) = ZeroInitialization::zero_init());
            match ((temporary!(
                __tmp_5 = (
                    ({
                        let mut __v: Celsius = ZeroInitialization::zero_init();
                        Celsius::constructor_1(&raw mut __v, 14);
                        __v
                    }),
                    ({
                        let mut __v: Celsius = ZeroInitialization::zero_init();
                        Celsius::constructor_1(&raw mut __v, 15);
                        __v
                    })
                )
            ) as *mut (Celsius, Celsius)),)
            {
                (__tmp_4,) => {
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(from_moved_by_value_pair)).0,
                            ((&mut (*__tmp_4).0).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut Celsius);
                        Holder::constructor_1(__return, (*__arg0));
                    };
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(from_moved_by_value_pair)).1,
                            ((&mut (*__tmp_4).1).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut Celsius);
                        Holder::constructor_1(__return, (*__arg0));
                    };
                }
            }
        }
    );
    assert!(
        (((*(((&raw const (*(&mut from_moved_by_value_pair as *const (Holder, Holder))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Holder))
            .value)
            == (14))
    );
    assert!(
        (((*(((&raw const (*(&mut from_moved_by_value_pair as *const (Holder, Holder))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Holder))
            .value)
            == (15))
    );
    object!(defaulted, Fallback::constructor_1(-1_i32));
    assert!(((defaulted.value) == (-1_i32)));
    object!(
        from_defaulted_ctor,
        ((Fallback, i64)),
        |from_defaulted_ctor| {
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(from_defaulted_ctor)).0,
                    ((&(ints).0).bind_lvalue_const(),),
                );
                let __arg0 = (__arg0.as_ptr() as *const i32);
                Fallback::constructor_1(__return, (*__arg0));
            };
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(from_defaulted_ctor)).1,
                    ((&(ints).1).bind_lvalue_const(),),
                );
                let __arg0 = (__arg0.as_ptr() as *const i32);
                __return.write(((*__arg0) as i64));
            };
        }
    );
    assert!(
        (((*(((&raw const (*(&mut from_defaulted_ctor as *const (Fallback, i64))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Fallback))
            .value)
            == (5))
    );
    assert!(
        ((*(((&raw const (*(&mut from_defaulted_ctor as *const (Fallback, i64))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut i64))
            == (6_i64))
    );
    object!(
        from_default_argument,
        ((Span, i64)),
        |from_default_argument| {
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(from_default_argument)).0,
                    ((&(ints).0).bind_lvalue_const(),),
                );
                let __arg0 = (__arg0.as_ptr() as *const i32);
                Span::constructor_1(__return, (*__arg0), 10);
            };
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(from_default_argument)).1,
                    ((&(ints).1).bind_lvalue_const(),),
                );
                let __arg0 = (__arg0.as_ptr() as *const i32);
                __return.write(((*__arg0) as i64));
            };
        }
    );
    assert!(
        (((*(((&raw const (*(&mut from_default_argument as *const (Span, i64))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Span))
            .total)
            == (15))
    );
    assert!(
        ((*(((&raw const (*(&mut from_default_argument as *const (Span, i64))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut i64))
            == (6_i64))
    );
    let mut assigned: (Gauge, i64) = (<Gauge>::default(), 0_i64);
    {
        {
            let (__lhs, __arg0) = (&raw mut (assigned).0, (&(ints).0).bind_lvalue_const());
            let __arg0 = (__arg0.as_ptr() as *const i32);
            Gauge::operator_assign_1(LvalueRef::bind(&raw mut (*__lhs)), (*__arg0));
        };
        {
            let (__lhs, __arg0) = (&raw mut (assigned).1, (&(ints).1).bind_lvalue_const());
            let __arg0 = (__arg0.as_ptr() as *const i32);
            (*__lhs) = ((*__arg0) as i64);
        };
        (&raw mut (assigned)).bind_lvalue()
    };
    assert!((( ( ( * (((&raw const (*((& mut assigned  as *const (Gauge, i64)))).0).bind_lvalue_const()).as_ptr() as *mut Gauge ) ) . value ) == ( 10 ) ) ));
    assert!(
        ((*(((&raw const (*(&mut assigned as *const (Gauge, i64))).1).bind_lvalue_const()).as_ptr()
            as *mut i64))
            == (6_i64))
    );
    {
        temporary!(__tmp_7: (i32, i32) = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_7 = ((7), (8))) as *mut (i32, i32)),) {
            (__tmp_6,) => {
                {
                    let (__lhs, __arg0) =
                        (&raw mut (assigned).0, (&mut (*__tmp_6).0).bind_rvalue());
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    Gauge::operator_assign_1(LvalueRef::bind(&raw mut (*__lhs)), (*__arg0));
                };
                {
                    let (__lhs, __arg0) =
                        (&raw mut (assigned).1, (&mut (*__tmp_6).1).bind_rvalue());
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    (*__lhs) = ((*__arg0) as i64);
                };
                (&raw mut (assigned)).bind_lvalue()
            }
        }
    };
    assert!((( ( ( * (((&raw const (*((& mut assigned  as *const (Gauge, i64)))).0).bind_lvalue_const()).as_ptr() as *mut Gauge ) ) . value ) == ( 14 ) ) ));
    assert!(
        ((*(((&raw const (*(&mut assigned as *const (Gauge, i64))).1).bind_lvalue_const()).as_ptr()
            as *mut i64))
            == (8_i64))
    );
    let mut counter: Counter = Counter { hits: 3 };
    let mut forwarded_mutable_ref: (Observer, i32) = (
        ({
            let mut __v: Observer = ZeroInitialization::zero_init();
            Observer::constructor_1(&raw mut __v, LvalueRef::bind(&mut counter));
            __v
        }),
        (0),
    );
    assert!(
        (((*(((&raw const (*(&mut forwarded_mutable_ref as *const (Observer, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Observer))
            .seen)
            == (3))
    );
    assert!(((counter.hits) == (4)));
    object!(from_template_ctor, ((Tag, Tag)), |from_template_ctor| {
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_template_ctor)).0,
                ((&(celsius).0).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const Celsius);
            Tag::constructor_1_1(__return, LvalueRef::bind(__arg0));
        };
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(from_template_ctor)).1,
                ((&(celsius).1).bind_lvalue_const(),),
            );
            let __arg0 = (__arg0.as_ptr() as *const Celsius);
            Tag::constructor_1_1(__return, LvalueRef::bind(__arg0));
        };
    });
    assert!(
        (((*(((&raw const (*(&mut from_template_ctor as *const (Tag, Tag))).0).bind_lvalue_const())
            .as_ptr() as *mut Tag))
            .code) == (110))
    );
    assert!(
        (((*(((&raw const (*(&mut from_template_ctor as *const (Tag, Tag))).1).bind_lvalue_const())
            .as_ptr() as *mut Tag))
            .code) == (111))
    );
    object!(lvalue_source, Celsius::constructor_1(16));
    object!(moved_source, Celsius::constructor_1(17));
    let mut forwarded_records: (Label, Owner) = (
        ({
            let mut __v: Label = ZeroInitialization::zero_init();
            Label::constructor_1(&raw mut __v, LvalueRef::bind(&lvalue_source));
            __v
        }),
        ({
            let mut __v: Owner = ZeroInitialization::zero_init();
            Owner::constructor_2(&raw mut __v, RvalueRef::bind(&mut moved_source));
            __v
        }),
    );
    assert!(
        (((*(((&raw const (*(&mut forwarded_records as *const (Label, Owner))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Label))
            .id)
            == (16))
    );
    assert!(
        (((*(((&raw const (*(&mut forwarded_records as *const (Label, Owner))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Owner))
            .taken)
            == (17))
    );
    assert!(
        (((*(((&raw const (*(&mut forwarded_records as *const (Label, Owner))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Owner))
            .copied)
            == (0))
    );
    let mut from_string_literals: (Name, Name) = (
        ({
            let mut __v: Name = ZeroInitialization::zero_init();
            Name::constructor_1(&raw mut __v, c"ab".as_ptr());
            __v
        }),
        ({
            let mut __v: Name = ZeroInitialization::zero_init();
            Name::constructor_1(&raw mut __v, c"cde".as_ptr());
            __v
        }),
    );
    assert!(
        (((*(((&raw const (*(&mut from_string_literals as *const (Name, Name))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut Name))
            .len)
            == (2))
    );
    assert!(
        (((*(((&raw const (*(&mut from_string_literals as *const (Name, Name))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut Name))
            .len)
            == (3))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
