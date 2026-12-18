#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut not_equal_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_3_not_equal_Meters {
    pub value: i32,
}
impl p1_3_not_equal_Meters {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_3_not_equal_Meters);
        let other = (other.as_ptr() as *const p1_3_not_equal_Meters);
        return (((*this).value) == ((*other).value));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_3_not_equal_Meters);
        let other = (other.as_ptr() as *const p1_3_not_equal_Meters);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut not_equal_calls_0)).prefix_inc();
        return (((*this).value) != ((*other).value));
    }
}
operators!(
    p1_3_not_equal_Meters,
    is_equal = |__lhs, __rhs| {
        p1_3_not_equal_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        p1_3_not_equal_Meters::operator_ne(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
pub unsafe fn test_1() {
    let mut three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut also_three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut four: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 4 };
    assert!(
        (p1_3_not_equal_Meters::operator_eq(
            LvalueRef::bind(&raw const three),
            LvalueRef::bind(&also_three),
        ))
    );
    assert!(
        (!(p1_3_not_equal_Meters::operator_ne(
            LvalueRef::bind(&raw const three),
            LvalueRef::bind(&also_three),
        )))
    );
    assert!(
        (p1_3_not_equal_Meters::operator_ne(
            LvalueRef::bind(&raw const three),
            LvalueRef::bind(&four),
        ))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut not_equal_calls_0)) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_2_reversed_operands_Meters {
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (this.as_ptr() as *const p1_2_reversed_operands_Meters);
        let other = (other.as_ptr() as *const i32);
        return (((*this).value) == (*other));
    }
}
operators!(
    p1_2_reversed_operands_Meters,
    i32,
    is_equal = |__lhs, __rhs| {
        p1_2_reversed_operands_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_2_reversed_operands_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
);
operators!(
    i32,
    p1_2_reversed_operands_Meters,
    is_equal = |__lhs, __rhs| {
        p1_2_reversed_operands_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__rhs)),
            LvalueRef::bind(__lhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_2_reversed_operands_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__rhs)),
            LvalueRef::bind(__lhs),
        ))
    },
);
pub unsafe fn test_2() {
    let mut three: p1_2_reversed_operands_Meters = p1_2_reversed_operands_Meters { value: 3 };
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_0 = 3);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        )
    };
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_1 = 3);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        )
    };
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_2 = 4);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_2),
                )
            }))
        )
    };
    {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_3 = 4);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_3),
                )
            }))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_different_types_Meters {
    pub value: i32,
}
impl p1_different_types_Meters {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (this.as_ptr() as *const p1_different_types_Meters);
        let other = (other.as_ptr() as *const i32);
        return (((*this).value) == (*other));
    }
}
operators!(
    p1_different_types_Meters,
    i32,
    is_equal = |__lhs, __rhs| {
        p1_different_types_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_different_types_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
);
operators!(
    i32,
    p1_different_types_Meters,
    is_equal = |__lhs, __rhs| {
        p1_different_types_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__rhs)),
            LvalueRef::bind(__lhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_different_types_Meters::operator_eq(
            LvalueRef::bind(&raw const (*__rhs)),
            LvalueRef::bind(__lhs),
        ))
    },
);
pub unsafe fn test_3() {
    object!(lengths, (CxxVector<p1_different_types_Meters>), |lengths| {
        Constructor::constructor(
            (lengths),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p1_different_types_Meters { value: 1 },
                    p1_different_types_Meters { value: 2 },
                    p1_different_types_Meters { value: 3 },
                ]) as *const p1_different_types_Meters),
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(
        found,
        (RandomAccessIterator<p1_different_types_Meters>),
        |found| {
            temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_6: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
            match ((temporary!(__tmp_5 = 2) as *const i32),) {
                (__tmp_4,) => {
                    let __it = (temporary!(
                        __tmp_6,
                        (&raw mut __tmp_6).write(CxxVector::begin((&mut lengths).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_7,
                        (&raw mut __tmp_7).write(CxxVector::end((&mut lengths).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&(*__tmp_4)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    MoveConstructible::move_constructor((found), __it.bind_rvalue());
                }
            }
        }
    );
    {
        temporary!(__tmp_8: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (&mut found).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (&raw mut __tmp_8).write(CxxVector::end((&mut lengths).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_9: *mut p1_different_types_Meters = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_9,
                (&raw mut __tmp_9)
                    .write(Indirection::indirection((&mut found).bind_lvalue_const()).as_ptr())
            )))
            .value)
                == (2))
        )
    };
    {
        temporary!(__tmp_12: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_10,
                    match ((&mut (7) as *const i32),) {
                        (__tmp_11,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_12,
                                    (&raw mut __tmp_12)
                                        .write(CxxVector::begin((&mut lengths).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_13,
                                    (&raw mut __tmp_13)
                                        .write(CxxVector::end((&mut lengths).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const())
                                        .as_ptr()
                                        .bind_lvalue_const(),
                                    (&(*__tmp_11)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                MoveConstructible::move_constructor(
                                    (&raw mut __tmp_10),
                                    __it.bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_14,
                    (&raw mut __tmp_14).write(CxxVector::end((&mut lengths).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_not_equal_only_Code {
    pub value: i32,
}
impl p1_not_equal_only_Code {
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_not_equal_only_Code>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_not_equal_only_Code);
        let other = (other.as_ptr() as *const p1_not_equal_only_Code);
        return (((*this).value) != ((*other).value));
    }
}
operators!(
    p1_not_equal_only_Code,
    is_not_equal = |__lhs, __rhs| {
        p1_not_equal_only_Code::operator_ne(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
const _: () = assert!(!(false), "!std::equality_comparable<Code>");
pub unsafe fn test_4() {
    let mut a: p1_not_equal_only_Code = p1_not_equal_only_Code { value: 1 };
    let mut b: p1_not_equal_only_Code = p1_not_equal_only_Code { value: 2 };
    assert!(
        (p1_not_equal_only_Code::operator_ne(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))
    );
    assert!(
        (!({
            let _other: *const p1_not_equal_only_Code = &a;
            p1_not_equal_only_Code::operator_ne(
                LvalueRef::bind(&raw const a),
                LvalueRef::bind(_other),
            )
        }))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const not_equal_calls_0);
}
