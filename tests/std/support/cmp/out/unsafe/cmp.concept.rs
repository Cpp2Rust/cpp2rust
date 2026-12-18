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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_defaulted_three_way_Version {
    pub major: i32,
    pub minor: i32,
}
impl p1_defaulted_three_way_Version {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const p1_defaulted_three_way_Version);
        let _a0 = (_a0.as_ptr() as *const p1_defaulted_three_way_Version);
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).major), &((*_a0).major)),
            );
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).minor), &((*_a0).minor)),
            );
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::StrongOrdering));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_defaulted_three_way_Version);
        let _a0 = (_a0.as_ptr() as *const p1_defaulted_three_way_Version);
        return (((*this).major) == ((*_a0).major)) && (((*this).minor) == ((*_a0).minor));
    }
}
operators!(
    p1_defaulted_three_way_Version,
    is_equal = |__lhs, __rhs| {
        p1_defaulted_three_way_Version::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_defaulted_three_way_Version::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        p1_defaulted_three_way_Version::operator_cmp(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
const _: () = assert!(true, "std::three_way_comparable<Version>");
const _: () = assert!(
    true,
    "std::three_way_comparable<Version, std::strong_ordering>"
);
pub unsafe fn test_0() {
    let mut old_version: p1_defaulted_three_way_Version =
        p1_defaulted_three_way_Version { major: 1, minor: 9 };
    let mut new_version: p1_defaulted_three_way_Version =
        p1_defaulted_three_way_Version { major: 2, minor: 0 };
    let mut order: libcc2rs::StrongOrdering = p1_defaulted_three_way_Version::operator_cmp(
        LvalueRef::bind(&raw const old_version),
        LvalueRef::bind(&new_version),
    );
    assert!((libcc2rs::is_lt((order))));
    assert!(
        (libcc2rs::is_gt(
            (p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(&raw const new_version),
                LvalueRef::bind(&old_version),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            ({
                let _arg0: *const p1_defaulted_three_way_Version = &old_version;
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind(&raw const old_version),
                    LvalueRef::bind(_arg0),
                )
            })
        ))
    );
    assert!(
        ({
            let _arg0: *const p1_defaulted_three_way_Version = &old_version;
            p1_defaulted_three_way_Version::operator_eq(
                LvalueRef::bind(&raw const old_version),
                LvalueRef::bind(_arg0),
            )
        })
    );
    assert!(
        (libcc2rs::is_lt(
            (p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(&raw const old_version),
                LvalueRef::bind(&new_version),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(&raw const new_version),
                LvalueRef::bind(&old_version),
            ))
        ))
    );
}
pub static mut three_way_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_user_written_three_way_Money {
    pub cents: i32,
}
impl p1_user_written_three_way_Money {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_user_written_three_way_Money);
        let other = (other.as_ptr() as *const p1_user_written_three_way_Money);
        return (((*this).cents) == ((*other).cents));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const p1_user_written_three_way_Money);
        let other = (other.as_ptr() as *const p1_user_written_three_way_Money);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut three_way_calls_1)).prefix_inc();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).cents),
            &((*other).cents),
        ));
    }
}
operators!(
    p1_user_written_three_way_Money,
    is_equal = |__lhs, __rhs| {
        p1_user_written_three_way_Money::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_user_written_three_way_Money::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        p1_user_written_three_way_Money::operator_cmp(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
const _: () = assert!(true, "std::three_way_comparable<Money>");
pub unsafe fn test_2() {
    let mut small: p1_user_written_three_way_Money = p1_user_written_three_way_Money { cents: 150 };
    let mut large: p1_user_written_three_way_Money = p1_user_written_three_way_Money { cents: 900 };
    assert!(
        (libcc2rs::is_lt(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const small),
                LvalueRef::bind(&large),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const small),
                LvalueRef::bind(&large),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const large),
                LvalueRef::bind(&small),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _other: *const p1_user_written_three_way_Money = &small;
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind(&raw const small),
                    LvalueRef::bind(_other),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind(&raw const large),
                LvalueRef::bind(&small),
            ))
        ))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut three_way_calls_1)) == (5)));
    assert!(
        ({
            let _other: *const p1_user_written_three_way_Money = &small;
            p1_user_written_three_way_Money::operator_eq(
                LvalueRef::bind(&raw const small),
                LvalueRef::bind(_other),
            )
        })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut three_way_calls_1)) == (5)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_weaker_category_Temperature {
    pub degrees: f64,
}
impl p1_weaker_category_Temperature {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_weaker_category_Temperature);
        let other = (other.as_ptr() as *const p1_weaker_category_Temperature);
        return (((*this).degrees) == ((*other).degrees));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> libcc2rs::PartialOrdering {
        let this = (this.as_ptr() as *const p1_weaker_category_Temperature);
        let other = (other.as_ptr() as *const p1_weaker_category_Temperature);
        return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
            &((*this).degrees),
            &((*other).degrees),
        ));
    }
}
operators!(
    p1_weaker_category_Temperature,
    is_equal = |__lhs, __rhs| {
        p1_weaker_category_Temperature::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_weaker_category_Temperature::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::PartialOrdering {
        p1_weaker_category_Temperature::operator_cmp(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
const _: () = assert!(true, "std::three_way_comparable<Temperature>");
const _: () = assert!(
    !(false),
    "!std::three_way_comparable<Temperature, std::strong_ordering>"
);
pub unsafe fn test_3() {
    let mut cold: p1_weaker_category_Temperature =
        p1_weaker_category_Temperature { degrees: -5_f64 };
    let mut warm: p1_weaker_category_Temperature =
        p1_weaker_category_Temperature { degrees: 21.5_f64 };
    let mut order: libcc2rs::PartialOrdering = p1_weaker_category_Temperature::operator_cmp(
        LvalueRef::bind(&raw const cold),
        LvalueRef::bind(&warm),
    );
    assert!((libcc2rs::is_lt((order))));
    assert!(
        (libcc2rs::is_lt(
            (p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind(&raw const cold),
                LvalueRef::bind(&warm),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind(&raw const warm),
                LvalueRef::bind(&cold),
            ))
        ))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_three_way_without_equality_Rank {
    pub value: i32,
}
impl p1_three_way_without_equality_Rank {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const p1_three_way_without_equality_Rank);
        let other = (other.as_ptr() as *const p1_three_way_without_equality_Rank);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value),
            &((*other).value),
        ));
    }
}
operators!(
    p1_three_way_without_equality_Rank,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p1_three_way_without_equality_Rank::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (p1_three_way_without_equality_Rank::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p1_three_way_without_equality_Rank::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p1_three_way_without_equality_Rank::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
);
const _: () = assert!(!(false), "!std::three_way_comparable<Rank>");
pub unsafe fn test_4() {
    let mut low: p1_three_way_without_equality_Rank =
        p1_three_way_without_equality_Rank { value: 1 };
    let mut high: p1_three_way_without_equality_Rank =
        p1_three_way_without_equality_Rank { value: 2 };
    assert!(
        (libcc2rs::is_lt(
            (p1_three_way_without_equality_Rank::operator_cmp(
                LvalueRef::bind(&raw const low),
                LvalueRef::bind(&high),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            (p1_three_way_without_equality_Rank::operator_cmp(
                LvalueRef::bind(&raw const low),
                LvalueRef::bind(&high),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p1_three_way_without_equality_Rank::operator_cmp(
                LvalueRef::bind(&raw const high),
                LvalueRef::bind(&low),
            ))
        ))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_2();
    test_3();
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const three_way_calls_1);
}
