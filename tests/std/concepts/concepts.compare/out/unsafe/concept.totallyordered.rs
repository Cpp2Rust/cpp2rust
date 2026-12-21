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
pub static mut greater_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut less_equal_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut greater_equal_calls_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_each_relation_is_an_operator_Score {
    pub points: i32,
}
impl p1_each_relation_is_an_operator_Score {
    pub unsafe fn operator_eq(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (((*this).points) == ((*other).points));
    }
    pub unsafe fn operator_lt(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (((*this).points) < ((*other).points));
    }
    pub unsafe fn operator_gt(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)).prefix_inc();
        return (((*this).points) > ((*other).points));
    }
    pub unsafe fn operator_le(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)).prefix_inc();
        return (((*this).points) <= ((*other).points));
    }
    pub unsafe fn operator_ge(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let other = (other.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)).prefix_inc();
        return (((*this).points) >= ((*other).points));
    }
}
pub unsafe fn test_3() {
    let mut low: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 10 };
    let mut high: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 20 };
    assert!(
        ((&raw const low)
            .bind_lvalue_const()
            .operator_lt(LvalueRef::bind(&high),))
    );
    assert!(
        ((&raw const high)
            .bind_lvalue_const()
            .operator_gt(LvalueRef::bind(&low),))
    );
    assert!(
        ((&raw const low)
            .bind_lvalue_const()
            .operator_le(LvalueRef::bind(&high),))
    );
    assert!(
        ({
            let _other: *const p1_each_relation_is_an_operator_Score = &low;
            (&raw const low)
                .bind_lvalue_const()
                .operator_le(LvalueRef::bind(_other))
        })
    );
    assert!(
        ((&raw const high)
            .bind_lvalue_const()
            .operator_ge(LvalueRef::bind(&low),))
    );
    assert!(
        (!((&raw const low)
            .bind_lvalue_const()
            .operator_ge(LvalueRef::bind(&high),)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_relations_from_three_way_Level {
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub unsafe fn operator_eq(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_relations_from_three_way_Level);
        let other = (other.as_ptr() as *const p1_relations_from_three_way_Level);
        return (((*this).depth) == ((*other).depth));
    }
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (self.as_ptr() as *const p1_relations_from_three_way_Level);
        let other = (other.as_ptr() as *const p1_relations_from_three_way_Level);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
}
pub unsafe fn test_4() {
    let mut shallow: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 1 };
    let mut deep: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 5 };
    assert!(
        (libcc2rs::is_lt(
            ((&raw const shallow)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&deep),))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ((&raw const deep)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&shallow),))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ((&raw const shallow)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&deep),))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _other: *const p1_relations_from_three_way_Level = &shallow;
                (&raw const shallow)
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(_other))
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ((&raw const deep)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&shallow),))
        ))
    );
    assert!(
        (!(libcc2rs::is_gteq(
            ((&raw const shallow)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&deep),))
        )))
    );
}
pub static mut greater_calls_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_operator_preferred_over_three_way_Level {
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (self.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let other = (other.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
    pub unsafe fn operator_gt(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let other = (other.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)).prefix_inc();
        return (((*this).depth) > ((*other).depth));
    }
}
pub unsafe fn test_6() {
    let mut shallow: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 1 };
    let mut deep: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 5 };
    assert!(
        ((&raw const deep)
            .bind_lvalue_const()
            .operator_gt(LvalueRef::bind(&shallow),))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
    assert!(
        (libcc2rs::is_lt(
            ((&raw const shallow)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&deep),))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ((&raw const deep)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&shallow),))
        ))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_some_relations_Deadline {
    pub day: i32,
}
impl p1_some_relations_Deadline {
    pub unsafe fn operator_gt(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_some_relations_Deadline>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_some_relations_Deadline);
        let other = (other.as_ptr() as *const p1_some_relations_Deadline);
        return (((*this).day) > ((*other).day));
    }
    pub unsafe fn operator_le(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_some_relations_Deadline>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_some_relations_Deadline);
        let other = (other.as_ptr() as *const p1_some_relations_Deadline);
        return (((*this).day) <= ((*other).day));
    }
}
const _: () = assert!(!(false), "!std::totally_ordered<Deadline>");
pub unsafe fn test_7() {
    let mut early: p1_some_relations_Deadline = p1_some_relations_Deadline { day: 3 };
    let mut late: p1_some_relations_Deadline = p1_some_relations_Deadline { day: 9 };
    assert!(
        ((&raw const late)
            .bind_lvalue_const()
            .operator_gt(LvalueRef::bind(&early),))
    );
    assert!(
        (!((&raw const early)
            .bind_lvalue_const()
            .operator_gt(LvalueRef::bind(&late),)))
    );
    assert!(
        ((&raw const early)
            .bind_lvalue_const()
            .operator_le(LvalueRef::bind(&late),))
    );
    assert!(
        ({
            let _other: *const p1_some_relations_Deadline = &early;
            (&raw const early)
                .bind_lvalue_const()
                .operator_le(LvalueRef::bind(_other))
        })
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_one_direction_with_other_type_Temperature {
    pub degrees: i32,
}
impl p1_one_direction_with_other_type_Temperature {
    pub unsafe fn operator_lt(self: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (self.as_ptr() as *const p1_one_direction_with_other_type_Temperature);
        let other = (other.as_ptr() as *const i32);
        return (((*this).degrees) < (*other));
    }
    pub unsafe fn operator_ge(self: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (self.as_ptr() as *const p1_one_direction_with_other_type_Temperature);
        let other = (other.as_ptr() as *const i32);
        return (((*this).degrees) >= (*other));
    }
}
const _: () = assert!(!(false), "!std::totally_ordered_with<Temperature, int>");
pub unsafe fn test_8() {
    let mut cold: p1_one_direction_with_other_type_Temperature =
        p1_one_direction_with_other_type_Temperature { degrees: -5_i32 };
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_0 = 0);
                (&raw const cold)
                    .bind_lvalue_const()
                    .operator_lt(LvalueRef::bind(&mut __tmp_0))
            })
        )
    };
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_1 = -10_i32);
                (&raw const cold)
                    .bind_lvalue_const()
                    .operator_lt(LvalueRef::bind(&mut __tmp_1))
            }))
        )
    };
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_2 = -5_i32);
                (&raw const cold)
                    .bind_lvalue_const()
                    .operator_ge(LvalueRef::bind(&mut __tmp_2))
            })
        )
    };
    {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_3 = 0);
                (&raw const cold)
                    .bind_lvalue_const()
                    .operator_ge(LvalueRef::bind(&mut __tmp_3))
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
