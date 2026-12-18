#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut greater_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut less_equal_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut greater_equal_calls_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_each_relation_is_an_operator_Score {
    pub points: i32,
}
impl p1_each_relation_is_an_operator_Score {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (((*this).points) == ((*other).points));
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (((*this).points) < ((*other).points));
    }
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)).prefix_inc();
        return (((*this).points) > ((*other).points));
    }
    pub unsafe fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)).prefix_inc();
        return (((*this).points) <= ((*other).points));
    }
    pub unsafe fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)).prefix_inc();
        return (((*this).points) >= ((*other).points));
    }
}
operators!(
    p1_each_relation_is_an_operator_Score,
    is_equal = |__lhs, __rhs| {
        p1_each_relation_is_an_operator_Score::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_each_relation_is_an_operator_Score::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
    is_less = |__lhs, __rhs| {
        p1_each_relation_is_an_operator_Score::operator_lt(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_greater = |__lhs, __rhs| {
        p1_each_relation_is_an_operator_Score::operator_gt(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        p1_each_relation_is_an_operator_Score::operator_le(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        p1_each_relation_is_an_operator_Score::operator_ge(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
pub unsafe fn test_3() {
    let mut low: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 10 };
    let mut high: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 20 };
    assert!(
        (p1_each_relation_is_an_operator_Score::operator_lt(
            LvalueRef::bind(&raw const low),
            LvalueRef::bind(&high),
        ))
    );
    assert!(
        (p1_each_relation_is_an_operator_Score::operator_gt(
            LvalueRef::bind(&raw const high),
            LvalueRef::bind(&low),
        ))
    );
    assert!(
        (p1_each_relation_is_an_operator_Score::operator_le(
            LvalueRef::bind(&raw const low),
            LvalueRef::bind(&high),
        ))
    );
    assert!(
        ({
            let _other: *const p1_each_relation_is_an_operator_Score = &low;
            p1_each_relation_is_an_operator_Score::operator_le(
                LvalueRef::bind(&raw const low),
                LvalueRef::bind(_other),
            )
        })
    );
    assert!(
        (p1_each_relation_is_an_operator_Score::operator_ge(
            LvalueRef::bind(&raw const high),
            LvalueRef::bind(&low),
        ))
    );
    assert!(
        (!(p1_each_relation_is_an_operator_Score::operator_ge(
            LvalueRef::bind(&raw const low),
            LvalueRef::bind(&high),
        )))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_relations_from_three_way_Level {
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_relations_from_three_way_Level);
        let other = (other.as_ptr() as *const p1_relations_from_three_way_Level);
        return (((*this).depth) == ((*other).depth));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const p1_relations_from_three_way_Level);
        let other = (other.as_ptr() as *const p1_relations_from_three_way_Level);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
}
operators!(
    p1_relations_from_three_way_Level,
    is_equal = |__lhs, __rhs| {
        p1_relations_from_three_way_Level::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_relations_from_three_way_Level::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        p1_relations_from_three_way_Level::operator_cmp(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
pub unsafe fn test_4() {
    let mut shallow: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 1 };
    let mut deep: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 5 };
    assert!(
        (libcc2rs::is_lt(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const shallow),
                LvalueRef::bind(&deep),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const deep),
                LvalueRef::bind(&shallow),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const shallow),
                LvalueRef::bind(&deep),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _other: *const p1_relations_from_three_way_Level = &shallow;
                p1_relations_from_three_way_Level::operator_cmp(
                    LvalueRef::bind(&raw const shallow),
                    LvalueRef::bind(_other),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const deep),
                LvalueRef::bind(&shallow),
            ))
        ))
    );
    assert!(
        (!(libcc2rs::is_gteq(
            (p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const shallow),
                LvalueRef::bind(&deep),
            ))
        )))
    );
}
pub static mut greater_calls_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_operator_preferred_over_three_way_Level {
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let other = (other.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let other = (other.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)).prefix_inc();
        return (((*this).depth) > ((*other).depth));
    }
}
operators!(
    p1_operator_preferred_over_three_way_Level,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p1_operator_preferred_over_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        p1_operator_preferred_over_three_way_Level::operator_gt(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p1_operator_preferred_over_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p1_operator_preferred_over_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
);
pub unsafe fn test_6() {
    let mut shallow: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 1 };
    let mut deep: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 5 };
    assert!(
        (p1_operator_preferred_over_three_way_Level::operator_gt(
            LvalueRef::bind(&raw const deep),
            LvalueRef::bind(&shallow),
        ))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
    assert!(
        (libcc2rs::is_lt(
            (p1_operator_preferred_over_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const shallow),
                LvalueRef::bind(&deep),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p1_operator_preferred_over_three_way_Level::operator_cmp(
                LvalueRef::bind(&raw const deep),
                LvalueRef::bind(&shallow),
            ))
        ))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_some_relations_Deadline {
    pub day: i32,
}
impl p1_some_relations_Deadline {
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_some_relations_Deadline>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_some_relations_Deadline);
        let other = (other.as_ptr() as *const p1_some_relations_Deadline);
        return (((*this).day) > ((*other).day));
    }
    pub unsafe fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_some_relations_Deadline>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_some_relations_Deadline);
        let other = (other.as_ptr() as *const p1_some_relations_Deadline);
        return (((*this).day) <= ((*other).day));
    }
}
operators!(
    p1_some_relations_Deadline,
    is_greater = |__lhs, __rhs| {
        p1_some_relations_Deadline::operator_gt(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        p1_some_relations_Deadline::operator_le(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
const _: () = assert!(!(false), "!std::totally_ordered<Deadline>");
pub unsafe fn test_7() {
    let mut early: p1_some_relations_Deadline = p1_some_relations_Deadline { day: 3 };
    let mut late: p1_some_relations_Deadline = p1_some_relations_Deadline { day: 9 };
    assert!(
        (p1_some_relations_Deadline::operator_gt(
            LvalueRef::bind(&raw const late),
            LvalueRef::bind(&early),
        ))
    );
    assert!(
        (!(p1_some_relations_Deadline::operator_gt(
            LvalueRef::bind(&raw const early),
            LvalueRef::bind(&late),
        )))
    );
    assert!(
        (p1_some_relations_Deadline::operator_le(
            LvalueRef::bind(&raw const early),
            LvalueRef::bind(&late),
        ))
    );
    assert!(
        ({
            let _other: *const p1_some_relations_Deadline = &early;
            p1_some_relations_Deadline::operator_le(
                LvalueRef::bind(&raw const early),
                LvalueRef::bind(_other),
            )
        })
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_one_direction_with_other_type_Temperature {
    pub degrees: i32,
}
impl p1_one_direction_with_other_type_Temperature {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (this.as_ptr() as *const p1_one_direction_with_other_type_Temperature);
        let other = (other.as_ptr() as *const i32);
        return (((*this).degrees) < (*other));
    }
    pub unsafe fn operator_ge(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (this.as_ptr() as *const p1_one_direction_with_other_type_Temperature);
        let other = (other.as_ptr() as *const i32);
        return (((*this).degrees) >= (*other));
    }
}
operators!(
    p1_one_direction_with_other_type_Temperature,
    i32,
    is_less = |__lhs, __rhs| {
        p1_one_direction_with_other_type_Temperature::operator_lt(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        p1_one_direction_with_other_type_Temperature::operator_ge(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
const _: () = assert!(!(false), "!std::totally_ordered_with<Temperature, int>");
pub unsafe fn test_8() {
    let mut cold: p1_one_direction_with_other_type_Temperature =
        p1_one_direction_with_other_type_Temperature { degrees: -5_i32 };
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_0 = 0);
                p1_one_direction_with_other_type_Temperature::operator_lt(
                    LvalueRef::bind(&raw const cold),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        )
    };
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_1 = -10_i32);
                p1_one_direction_with_other_type_Temperature::operator_lt(
                    LvalueRef::bind(&raw const cold),
                    LvalueRef::bind(&mut __tmp_1),
                )
            }))
        )
    };
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_2 = -5_i32);
                p1_one_direction_with_other_type_Temperature::operator_ge(
                    LvalueRef::bind(&raw const cold),
                    LvalueRef::bind(&mut __tmp_2),
                )
            })
        )
    };
    {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_3 = 0);
                p1_one_direction_with_other_type_Temperature::operator_ge(
                    LvalueRef::bind(&raw const cold),
                    LvalueRef::bind(&mut __tmp_3),
                )
            }))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_3();
    test_4();
    test_6();
    test_7();
    test_8();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const greater_calls_0);
    std::cell::LazyCell::force(&*&raw const less_equal_calls_1);
    std::cell::LazyCell::force(&*&raw const greater_equal_calls_2);
    std::cell::LazyCell::force(&*&raw const greater_calls_5);
}
