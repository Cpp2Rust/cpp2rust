#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p7_4_pointer_to_member_and_null_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn second_or_null_0(mut choose_second: bool) -> DataMemberPointer {
    return if choose_second {
        DataMemberPointer::from_offset(::std::mem::offset_of!(
            p7_4_pointer_to_member_and_null_HasTwoInts,
            second
        ) as isize)
    } else {
        DataMemberPointer::null()
    };
}
pub unsafe fn test_1() {
    let mut obj: p7_4_pointer_to_member_and_null_HasTwoInts =
        p7_4_pointer_to_member_and_null_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!(((second_or_null_0(false,)).is_null()));
    assert!(
        ((second_or_null_0(true,))
            == (DataMemberPointer::from_offset(::std::mem::offset_of!(
                p7_4_pointer_to_member_and_null_HasTwoInts,
                second
            ) as isize)))
    );
    assert!(
        ((*(&mut obj as *mut p7_4_pointer_to_member_and_null_HasTwoInts)
            .wrapping_byte_offset((second_or_null_0(true,)).offset())
            .cast::<i32>())
            == (4))
    );
}
pub static mut constructed_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p7_1_class_prvalue_operands_S {
    pub value: i32,
}
impl p7_1_class_prvalue_operands_S {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        (&raw mut (*self).value).write(v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_2)).prefix_inc();
    }
    pub unsafe fn constructor_2(
        self: *mut Self,
        other: LvalueRef<Const<p7_1_class_prvalue_operands_S>>,
    ) {
        let other = (other.as_ptr() as *const p7_1_class_prvalue_operands_S);
        (&raw mut (*self).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_2)).prefix_inc();
    }
}
pub unsafe fn make_3(__return: *mut p7_1_class_prvalue_operands_S, mut v: i32) {
    p7_1_class_prvalue_operands_S::constructor_1(__return, v);
    return;
}
pub unsafe fn pick_4(__return: *mut p7_1_class_prvalue_operands_S, mut first: bool) {
    if first {
        p7_1_class_prvalue_operands_S::constructor_1(__return, 1);
    } else {
        make_3(__return, 2);
    };
    return;
}
pub unsafe fn read_5(s: LvalueRef<Const<p7_1_class_prvalue_operands_S>>) -> i32 {
    let s = (s.as_ptr() as *const p7_1_class_prvalue_operands_S);
    return (*s).value;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_1_class_prvalue_operands_Holder {
    pub held: p7_1_class_prvalue_operands_S,
}
impl p7_1_class_prvalue_operands_Holder {
    pub unsafe fn constructor_1(self: *mut Self, mut first: bool) {
        if first {
            make_3(&raw mut (*self).held, 3);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(&raw mut (*self).held, 4);
        };
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: LvalueRef<Const<p7_1_class_prvalue_operands_Holder>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p7_1_class_prvalue_operands_Holder);
        p7_1_class_prvalue_operands_S::constructor_2(
            &raw mut (*self).held,
            LvalueRef::bind(&(*_a0).held),
        );
    }
    pub unsafe fn constructor_4(
        self: *mut Self,
        _a0: RvalueRef<p7_1_class_prvalue_operands_Holder>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p7_1_class_prvalue_operands_Holder);
        p7_1_class_prvalue_operands_S::constructor_2(
            &raw mut (*self).held,
            LvalueRef::bind(&(*_a0).held),
        );
    }
}
pub unsafe fn test_6() {
    let mut yes: bool = true;
    let mut no: bool = false;
    object!(
        from_constructors,
        (p7_1_class_prvalue_operands_S),
        |from_constructors| if yes {
            p7_1_class_prvalue_operands_S::constructor_1(from_constructors, 5);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(from_constructors, 6);
        }
    );
    assert!(((from_constructors.value) == (5)));
    object!(
        from_call,
        (p7_1_class_prvalue_operands_S),
        |from_call| if no {
            p7_1_class_prvalue_operands_S::constructor_1(from_call, 7);
        } else {
            make_3(from_call, 8);
        }
    );
    assert!(((from_call.value) == (8)));
    object!(nested, (p7_1_class_prvalue_operands_S), |nested| if no {
        p7_1_class_prvalue_operands_S::constructor_1(nested, 9);
    } else {
        if yes {
            make_3(nested, 10);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(nested, 11);
        };
    });
    assert!(((nested.value) == (10)));
    object!(
        parenthesized,
        (p7_1_class_prvalue_operands_S),
        |parenthesized| if yes {
            p7_1_class_prvalue_operands_S::constructor_1(parenthesized, 12);
        } else {
            make_3(parenthesized, 13);
        }
    );
    assert!(((parenthesized.value) == (12)));
    object!(
        converted,
        (p7_1_class_prvalue_operands_S),
        |converted| if no {
            p7_1_class_prvalue_operands_S::constructor_1(converted, 14);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(converted, 15);
        }
    );
    assert!(((converted.value) == (15)));
    {
        temporary!(__tmp_0: p7_1_class_prvalue_operands_S = ZeroInitialization::zero_init());
        assert!((((*temporary!(__tmp_0, pick_4(&raw mut __tmp_0, true,))).value) == (1)))
    };
    {
        temporary!(__tmp_1: p7_1_class_prvalue_operands_S = ZeroInitialization::zero_init());
        assert!((((*temporary!(__tmp_1, pick_4(&raw mut __tmp_1, false,))).value) == (2)))
    };
    {
        temporary!(__tmp_2: p7_1_class_prvalue_operands_Holder = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_2,
                p7_1_class_prvalue_operands_Holder::constructor_1(&raw mut __tmp_2, true)
            ))
            .held
            .value)
                == (3))
        )
    };
    {
        temporary!(__tmp_3: p7_1_class_prvalue_operands_Holder = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_3,
                p7_1_class_prvalue_operands_Holder::constructor_1(&raw mut __tmp_3, false)
            ))
            .held
            .value)
                == (4))
        )
    };
    {
        temporary!(__tmp_4: p7_1_class_prvalue_operands_S = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_4,
                    if no {
                        p7_1_class_prvalue_operands_S::constructor_1(&raw mut __tmp_4, 16);
                    } else {
                        make_3(&raw mut __tmp_4, 17);
                    }
                );
                read_5(LvalueRef::bind(&mut __tmp_4))
            }) == (17))
        )
    };
    {
        temporary!(__tmp_5: p7_1_class_prvalue_operands_S = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_5,
                if yes {
                    make_3(&raw mut __tmp_5, 18);
                } else {
                    p7_1_class_prvalue_operands_S::constructor_1(&raw mut __tmp_5, 19);
                }
            ))
            .value)
                == (18))
        )
    };
    let mut allocated: *mut p7_1_class_prvalue_operands_S = {
        let __p: *mut p7_1_class_prvalue_operands_S =
            Box::leak(Box::new(<p7_1_class_prvalue_operands_S>::zero_init()));
        if no {
            p7_1_class_prvalue_operands_S::constructor_1(__p, 20);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(__p, 21);
        };
        __p
    };
    assert!((((*allocated).value) == (21)));
    {
        let __p = allocated;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_2)) == (12)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_6();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const constructed_2);
}
