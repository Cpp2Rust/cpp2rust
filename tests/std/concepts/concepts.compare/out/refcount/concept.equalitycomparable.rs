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
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_3_not_equal_Meters>) -> bool {
        return ({ this.with(|__s| __s.value) } == { other.with(|__s| __s.value) });
    }
    pub fn operator_ne(this: Ptr<Self>, other: Ptr<p1_3_not_equal_Meters>) -> bool {
        (*not_equal_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
operators!(
    p1_3_not_equal_Meters,
    is_equal = |__lhs, __rhs| {
        ({ p1_3_not_equal_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ p1_3_not_equal_Meters::operator_ne((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_1() {
    let three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let also_three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let four: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 4 }));
    assert!(({ p1_3_not_equal_Meters::operator_eq(three.as_pointer(), also_three.as_pointer(),) }));
    assert!(
        !({ p1_3_not_equal_Meters::operator_ne(three.as_pointer(), also_three.as_pointer(),) })
    );
    assert!(({ p1_3_not_equal_Meters::operator_ne(three.as_pointer(), four.as_pointer(),) }));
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
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
operators!(
    p1_2_reversed_operands_Meters,
    i32,
    is_equal = |__lhs, __rhs| {
        ({ p1_2_reversed_operands_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p1_2_reversed_operands_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
);
operators!(
    i32,
    p1_2_reversed_operands_Meters,
    is_equal = |__lhs, __rhs| {
        ({ p1_2_reversed_operands_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p1_2_reversed_operands_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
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
                p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), __tmp_0.as_pointer())
            })
        )
    };
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(3)));
                p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), __tmp_1.as_pointer())
            })
        )
    };
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !({
                temporary!(__tmp_2 = Rc::new(RefCell::new(4)));
                p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), __tmp_2.as_pointer())
            })
        )
    };
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !({
                temporary!(__tmp_3 = Rc::new(RefCell::new(4)));
                p1_2_reversed_operands_Meters::operator_eq(three.as_pointer(), __tmp_3.as_pointer())
            })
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
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
operators!(
    p1_different_types_Meters,
    i32,
    is_equal = |__lhs, __rhs| {
        ({ p1_different_types_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p1_different_types_Meters::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
);
operators!(
    i32,
    p1_different_types_Meters,
    is_equal = |__lhs, __rhs| {
        ({ p1_different_types_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p1_different_types_Meters::operator_eq((__rhs).clone(), (__lhs).clone()) })
    },
);
pub fn test_3() {
    object!(lengths, (CxxVector<p1_different_types_Meters>), |lengths| {
        Constructor::constructor(
            (lengths.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p1_different_types_Meters { value: 1 },
                    p1_different_types_Meters { value: 2 },
                    p1_different_types_Meters { value: 3 },
                ]))))
                .decay(),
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
            match (temporary!(__tmp_5 = Rc::new(RefCell::new(2))),) {
                (__tmp_4,) => {
                    let __it: Value<RandomAccessIterator<p1_different_types_Meters>> = Rc::new(
                        RefCell::new(CxxVector::begin((lengths.as_pointer()).bind_lvalue())),
                    );
                    let __last: Value<RandomAccessIterator<p1_different_types_Meters>> = Rc::new(
                        RefCell::new(CxxVector::end((lengths.as_pointer()).bind_lvalue())),
                    );
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    )
                        && !<p1_different_types_Meters as Cpp17EqualityComparable<_, _>>::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            (__tmp_4).clone().clone().bind_lvalue_const(),
                        )
                    {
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
    assert!(NotEqualComparable::is_not_equal(
        (found.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(CxxVector::end(
            (lengths.as_pointer()).bind_lvalue()
        ))))
        .as_pointer())
        .bind_lvalue_const()
    ));
    assert!(
        (Indirection::indirection((found.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .with(|__s| __s.value)
            == 2)
    );
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_6,
                match ((Rc::new(RefCell::new(7))).as_pointer(),) {
                    (__tmp_7,) => {
                        {
                            let __it: Value<RandomAccessIterator<p1_different_types_Meters>> =
                                Rc::new(RefCell::new(CxxVector::begin(
                                    (lengths.as_pointer()).bind_lvalue(),
                                )));
                            let __last: Value<RandomAccessIterator<p1_different_types_Meters>> =
                                Rc::new(RefCell::new(CxxVector::end(
                                    (lengths.as_pointer()).bind_lvalue(),
                                )));
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !<p1_different_types_Meters as Cpp17EqualityComparable<
                                _,
                                _,
                            >>::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                (__tmp_7).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_6.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            ((Rc::new(RefCell::new(CxxVector::end(
                (lengths.as_pointer()).bind_lvalue()
            ))))
            .as_pointer())
            .bind_lvalue_const()
        ))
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
    pub fn operator_ne(this: Ptr<Self>, other: Ptr<p1_not_equal_only_Code>) -> bool {
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
operators!(
    p1_not_equal_only_Code,
    is_not_equal = |__lhs, __rhs| {
        ({ p1_not_equal_only_Code::operator_ne((__lhs).clone(), (__rhs).clone()) })
    },
);
const _: () = assert!(!(false), "!std::equality_comparable<Code>");
pub fn test_4() {
    let a: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 1 }));
    let b: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 2 }));
    assert!(({ p1_not_equal_only_Code::operator_ne(a.as_pointer(), b.as_pointer(),) }));
    assert!(!({ p1_not_equal_only_Code::operator_ne(a.as_pointer(), a.as_pointer(),) }));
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
impl Cpp17EqualityComparable<i32, LvalueRef<p1_different_types_Meters>, LvalueRef<Const<i32>>>
    for p1_different_types_Meters
{
    type EqualResult = bool;
    fn equal(
        __return: Ptr<bool>,
        a: LvalueRef<p1_different_types_Meters>,
        b: LvalueRef<Const<i32>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ p1_different_types_Meters::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(a: LvalueRef<p1_different_types_Meters>, b: LvalueRef<Const<i32>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_8: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_8 = Rc::new(RefCell::new(
                            ({ p1_different_types_Meters::operator_eq((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_8.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = not_equal_calls_0.with(|_| ());
}
