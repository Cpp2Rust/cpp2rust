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
    object!(widened, ((i64, u32)), |widened| (widened)
        .write(((-1_i32 as i64), (2_u32))));
    assert!((((widened).0) == (-1_i64)));
    assert!((((widened).1) == (2_u32)));
    object!(from_ints, ((Celsius, Celsius)), |from_ints| (from_ints)
        .write((
            ({
                let mut __v: Celsius = ZeroInitialization::zero_init();
                Celsius::constructor_1(&raw mut __v, 1);
                __v
            }),
            ({
                let mut __v: Celsius = ZeroInitialization::zero_init();
                Celsius::constructor_1(&raw mut __v, 2);
                __v
            })
        )));
    assert!((((from_ints).0.degrees) == (1)));
    assert!((((from_ints).1.degrees) == (2)));
    let mut m: Meters = Meters { value: 7 };
    object!(from_operators, ((i32, i64)), |from_operators| {
        (from_operators).write((
            (Meters::to_i32(LvalueRef::bind(&raw const m))),
            (Meters::to_i32(LvalueRef::bind(&raw const m)) as i64),
        ))
    });
    assert!((((from_operators).0) == (7)));
    assert!((((from_operators).1) == (7_i64)));
    object!(from_moved_pair, ((i64, f64)), |from_moved_pair| {
        temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_1, (&raw mut __tmp_1).write(((3), (4)))) as *mut (i32, i32)),) {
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
    assert!((((from_moved_pair).0) == (3_i64)));
    assert!((((from_moved_pair).1) == (4_f64)));
    object!(ints, ((i32, i32)), |ints| (ints).write(((5), (6))));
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
    assert!((((from_copied_pair).0.degrees) == (5)));
    assert!((((from_copied_pair).1) == (6_i64)));
    object!(meters, ((Meters, Meters)), |meters| (meters)
        .write(((Meters { value: 8 }), (Meters { value: 9 }))));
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
    assert!((((from_operator_pair).0) == (8)));
    assert!((((from_operator_pair).1) == (9)));
    object!(celsius, ((Celsius, Celsius)), |celsius| (celsius).write((
        ({
            let mut __v: Celsius = ZeroInitialization::zero_init();
            Celsius::constructor_1(&raw mut __v, 10);
            __v
        }),
        ({
            let mut __v: Celsius = ZeroInitialization::zero_init();
            Celsius::constructor_1(&raw mut __v, 11);
            __v
        })
    )));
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
    assert!((((from_record_pair).0.id) == (10)));
    assert!((((from_record_pair).1.copied) == (11)));
    assert!((((from_record_pair).1.taken) == (0)));
    object!(
        from_moved_record_pair,
        ((Label, Owner)),
        |from_moved_record_pair| {
            temporary!(__tmp_3: (Celsius, Celsius) = ZeroInitialization::zero_init());
            match ((temporary!(
                __tmp_3,
                (&raw mut __tmp_3).write((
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
                ))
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
    assert!((((from_moved_record_pair).0.id) == (12)));
    assert!((((from_moved_record_pair).1.taken) == (13)));
    assert!((((from_moved_record_pair).1.copied) == (0)));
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
    assert!((((from_by_value_pair).0.value) == (10)));
    assert!((((from_by_value_pair).1.value) == (11)));
    object!(
        from_moved_by_value_pair,
        ((Holder, Holder)),
        |from_moved_by_value_pair| {
            temporary!(__tmp_5: (Celsius, Celsius) = ZeroInitialization::zero_init());
            match ((temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write((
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
                ))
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
    assert!((((from_moved_by_value_pair).0.value) == (14)));
    assert!((((from_moved_by_value_pair).1.value) == (15)));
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
    assert!((((from_defaulted_ctor).0.value) == (5)));
    assert!((((from_defaulted_ctor).1) == (6_i64)));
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
    assert!((((from_default_argument).0.total) == (15)));
    assert!((((from_default_argument).1) == (6_i64)));
    object!(assigned, ((Gauge, i64)), |assigned| {
        DefaultConstructible::default_constructor((assigned))
    });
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
    };
    assert!((((assigned).0.value) == (10)));
    assert!((((assigned).1) == (6_i64)));
    {
        temporary!(__tmp_7: (i32, i32) = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_7, (&raw mut __tmp_7).write(((7), (8)))) as *mut (i32, i32)),) {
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
            }
        }
    };
    assert!((((assigned).0.value) == (14)));
    assert!((((assigned).1) == (8_i64)));
    let mut counter: Counter = Counter { hits: 3 };
    object!(
        forwarded_mutable_ref,
        ((Observer, i32)),
        |forwarded_mutable_ref| (forwarded_mutable_ref).write((
            ({
                let mut __v: Observer = ZeroInitialization::zero_init();
                Observer::constructor_1(&raw mut __v, LvalueRef::bind(&mut counter));
                __v
            }),
            (0)
        ))
    );
    assert!((((forwarded_mutable_ref).0.seen) == (3)));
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
    assert!((((from_template_ctor).0.code) == (110)));
    assert!((((from_template_ctor).1.code) == (111)));
    object!(lvalue_source, Celsius::constructor_1(16));
    object!(moved_source, Celsius::constructor_1(17));
    object!(forwarded_records, ((Label, Owner)), |forwarded_records| {
        (forwarded_records).write((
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
        ))
    });
    assert!((((forwarded_records).0.id) == (16)));
    assert!((((forwarded_records).1.taken) == (17)));
    assert!((((forwarded_records).1.copied) == (0)));
    object!(
        from_string_literals,
        ((Name, Name)),
        |from_string_literals| (from_string_literals).write((
            ({
                let mut __v: Name = ZeroInitialization::zero_init();
                Name::constructor_1(&raw mut __v, c"ab".as_ptr());
                __v
            }),
            ({
                let mut __v: Name = ZeroInitialization::zero_init();
                Name::constructor_1(&raw mut __v, c"cde".as_ptr());
                __v
            })
        ))
    );
    assert!((((from_string_literals).0.len) == (2)));
    assert!((((from_string_literals).1.len) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
