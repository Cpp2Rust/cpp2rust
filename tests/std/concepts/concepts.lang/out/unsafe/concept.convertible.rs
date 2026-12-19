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
pub struct p1_convertible_to_Meters {
    pub value: i32,
}
impl p1_convertible_to_Meters {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p1_convertible_to_Celsius {
    pub degrees: i32,
}
impl p1_convertible_to_Celsius {
    pub unsafe fn constructor_1(this: *mut Self, mut d: i32) {
        (&raw mut (*this).degrees).write(d);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_convertible_to_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl p1_convertible_to_Ratio {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p1_convertible_to_Ratio);
        return (((*this).numerator) / ((*this).denominator));
    }
}
operators!(
    p1_convertible_to_Ratio,
    is_equal = |__lhs, __rhs| {
        ((p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            == (p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_not_equal = |__lhs, __rhs| {
        ((p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            != (p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_less = |__lhs, __rhs| {
        ((p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            < (p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_greater = |__lhs, __rhs| {
        ((p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            > (p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_less_equal = |__lhs, __rhs| {
        ((p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            <= (p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__lhs))))
            >= (p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__rhs)))))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__lhs)))),
            &(p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const (*__rhs)))),
        ))
    },
);
const _: () = assert!(true, "std::convertible_to<int, Meters>");
const _: () = assert!(!(false), "!std::convertible_to<int, Celsius>");
const _: () = assert!(true, "std::convertible_to<const Ratio &, int>");
pub unsafe fn to_meters_0(mut meters: p1_convertible_to_Meters) -> p1_convertible_to_Meters {
    return meters;
}
pub unsafe fn test_1() {
    let mut meters: p1_convertible_to_Meters = to_meters_0({
        let mut __v: p1_convertible_to_Meters = ZeroInitialization::zero_init();
        p1_convertible_to_Meters::constructor_1(&raw mut __v, 7);
        __v
    });
    assert!(((meters.value) == (7)));
    let mut ratio: p1_convertible_to_Ratio = p1_convertible_to_Ratio {
        numerator: 8,
        denominator: 4,
    };
    let mut value: i32 = p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const ratio));
    assert!(((value) == (2)));
    object!(converted, ((p1_convertible_to_Meters, i32)), |converted| {
        temporary!(__tmp_1: (i32, p1_convertible_to_Ratio) = ZeroInitialization::zero_init());
        match ((temporary!(
            __tmp_1 = (
                (3),
                (p1_convertible_to_Ratio {
                    numerator: 10,
                    denominator: 5,
                })
            )
        ) as *mut (i32, p1_convertible_to_Ratio)),)
        {
            (__tmp_0,) => {
                {
                    let (__return, (__arg0,)) = (
                        &raw mut (*(converted)).0,
                        ((&mut (*__tmp_0).0).bind_rvalue(),),
                    );
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    p1_convertible_to_Meters::constructor_1(__return, (*__arg0));
                };
                {
                    let (__return, (__arg0,)) = (
                        &raw mut (*(converted)).1,
                        ((&mut (*__tmp_0).1).bind_rvalue(),),
                    );
                    let __arg0 = (__arg0.as_ptr() as *mut p1_convertible_to_Ratio);
                    __return.write(p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&(*__arg0))));
                };
            }
        }
    });
    assert!(
        ((((*(((&raw const (*(&mut converted as *const (p1_convertible_to_Meters, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut p1_convertible_to_Meters))
            .value)
            == (3))
            && ((*(((&raw const (*(&mut converted as *const (p1_convertible_to_Meters, i32))).1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (2)))
    );
}
pub unsafe fn test_2() {
    let mut source: (i32, i16) = ((1), (2 as i16));
    object!(converted, ((i64, i32)), |converted| {
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(converted)).0,
                ((&mut (source).0).bind_lvalue(),),
            );
            let __arg0 = (__arg0.as_ptr() as *mut i32);
            __return.write(((*__arg0) as i64));
        };
        {
            let (__return, (__arg0,)) = (
                &raw mut (*(converted)).1,
                ((&mut (source).1).bind_lvalue(),),
            );
            let __arg0 = (__arg0.as_ptr() as *mut i16);
            __return.write(((*__arg0) as i32));
        };
    });
    assert!(
        (((*(((&raw const (*(&mut converted as *const (i64, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i64))
            == (1_i64))
            && ((*(((&raw const (*(&mut converted as *const (i64, i32))).1).bind_lvalue_const())
                .as_ptr() as *mut i32))
                == (2)))
    );
    object!(flags, ((bool, f64)), |flags| {
        temporary!(__tmp_3: (i32, i32) = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_3 = ((3), (4))) as *mut (i32, i32)),) {
            (__tmp_2,) => {
                {
                    let (__return, (__arg0,)) =
                        (&raw mut (*(flags)).0, ((&mut (*__tmp_2).0).bind_rvalue(),));
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write(((*__arg0) != 0));
                };
                {
                    let (__return, (__arg0,)) =
                        (&raw mut (*(flags)).1, ((&mut (*__tmp_2).1).bind_rvalue(),));
                    let __arg0 = (__arg0.as_ptr() as *mut i32);
                    __return.write(((*__arg0) as f64));
                };
            }
        }
    });
    assert!(
        ((*(((&raw const (*(&mut flags as *const (bool, f64))).0).bind_lvalue_const()).as_ptr()
            as *mut bool))
            && ((*(((&raw const (*(&mut flags as *const (bool, f64))).1).bind_lvalue_const())
                .as_ptr() as *mut f64))
                == (4_f64)))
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
