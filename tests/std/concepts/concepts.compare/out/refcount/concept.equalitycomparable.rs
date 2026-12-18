extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static not_equal_calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_3_not_equal_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_3_not_equal_Meters {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.value) } == { other.with(|__s| __s.value) });
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        (*not_equal_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
operators!(
    p1_3_not_equal_Meters,
    is_equal = |__lhs, __rhs| {
        ({
            p1_3_not_equal_Meters::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            p1_3_not_equal_Meters::operator_ne(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_1() {
    let three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let also_three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let four: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 4 }));
    assert!(
        ({
            p1_3_not_equal_Meters::operator_eq(
                LvalueRef::bind(three.as_pointer()),
                LvalueRef::bind(also_three.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            p1_3_not_equal_Meters::operator_ne(
                LvalueRef::bind(three.as_pointer()),
                LvalueRef::bind(also_three.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            p1_3_not_equal_Meters::operator_ne(
                LvalueRef::bind(three.as_pointer()),
                LvalueRef::bind(four.as_pointer()),
            )
        })
    );
    assert!((not_equal_calls_0.with(|rc| *rc.borrow()) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_2_reversed_operands_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
operators!(
    p1_2_reversed_operands_Meters,
    i32,
    is_equal = |__lhs, __rhs| {
        ({
            p1_2_reversed_operands_Meters::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_2_reversed_operands_Meters::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
operators!(
    i32,
    p1_2_reversed_operands_Meters,
    is_equal = |__lhs, __rhs| {
        ({
            p1_2_reversed_operands_Meters::operator_eq(
                LvalueRef::bind((__rhs).clone()),
                LvalueRef::bind((__lhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_2_reversed_operands_Meters::operator_eq(
                LvalueRef::bind((__rhs).clone()),
                LvalueRef::bind((__lhs).clone()),
            )
        })
    },
);
pub fn test_2() {
    let three: Value<p1_2_reversed_operands_Meters> =
        Rc::new(RefCell::new(p1_2_reversed_operands_Meters { value: 3 }));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(3)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(3)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!({
                temporary!(__tmp_2 = Rc::new(RefCell::new(4)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            }))
        )
    };
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!({
                temporary!(__tmp_3 = Rc::new(RefCell::new(4)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            }))
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_different_types_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_different_types_Meters {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
operators!(
    p1_different_types_Meters,
    i32,
    is_equal = |__lhs, __rhs| {
        ({
            p1_different_types_Meters::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_different_types_Meters::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
operators!(
    i32,
    p1_different_types_Meters,
    is_equal = |__lhs, __rhs| {
        ({
            p1_different_types_Meters::operator_eq(
                LvalueRef::bind((__rhs).clone()),
                LvalueRef::bind((__lhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_different_types_Meters::operator_eq(
                LvalueRef::bind((__rhs).clone()),
                LvalueRef::bind((__lhs).clone()),
            )
        })
    },
);
pub fn test_3() {
    object!(lengths, (CxxVector<p1_different_types_Meters>), |lengths| {
        Constructor::constructor(
            (lengths.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p1_different_types_Meters { value: 1 },
                    p1_different_types_Meters { value: 2 },
                    p1_different_types_Meters { value: 3 },
                ]))))
                .decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(
        found,
        (RandomAccessIterator<p1_different_types_Meters>),
        |found| {
            temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_5 = Rc::new(RefCell::new(2))),) {
                (__tmp_4,) => {
                    let __it = (temporary!(
                        __tmp_6,
                        (__tmp_6.as_pointer())
                            .write(CxxVector::begin((lengths.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_7,
                        (__tmp_7.as_pointer())
                            .write(CxxVector::end((lengths.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .bind_lvalue_const(),
                        ((__tmp_4).clone()).clone().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    MoveConstructible::move_constructor(
                        (found.clone()),
                        __it.as_pointer().bind_rvalue(),
                    );
                }
            }
        }
    );
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (found.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (__tmp_8.as_pointer())
                        .write(CxxVector::end((lengths.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_9: Value<Ptr< p1_different_types_Meters > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_9,
                (__tmp_9.as_pointer()).write(
                    Indirection::indirection((found.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .with(|__s| __s.value)
                == 2)
        )
    };
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_10,
                    match ((Rc::new(RefCell::new(7))).as_pointer(),) {
                        (__tmp_11,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_12,
                                    (__tmp_12.as_pointer()).write(CxxVector::begin(
                                        (lengths.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_13,
                                    (__tmp_13.as_pointer()).write(CxxVector::end(
                                        (lengths.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_11).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_10.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_14,
                    (__tmp_14.as_pointer())
                        .write(CxxVector::end((lengths.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_not_equal_only_Code {
    #[offset(0)]
    pub value: i32,
}
impl p1_not_equal_only_Code {
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_not_equal_only_Code>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
operators!(
    p1_not_equal_only_Code,
    is_not_equal = |__lhs, __rhs| {
        ({
            p1_not_equal_only_Code::operator_ne(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
const _: () = assert!(!(false), "!std::equality_comparable<Code>");
pub fn test_4() {
    let a: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 1 }));
    let b: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 2 }));
    assert!(
        ({
            p1_not_equal_only_Code::operator_ne(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            p1_not_equal_only_Code::operator_ne(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = not_equal_calls_0.with(|_| ());
}
