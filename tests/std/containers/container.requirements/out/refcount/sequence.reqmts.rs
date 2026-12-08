extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p38_insert_range_by_conversion_function_Ratio {
    #[offset(0)]
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub fn to_i32(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.num);
    }
}
comparisons!(
    p38_insert_range_by_conversion_function_Ratio,
    is_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } == {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } != {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } > {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } <= {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } >= {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
);
impl IsNothrowMoveConstructible for p38_insert_range_by_conversion_function_Ratio {
    type Type = TrueType;
}
impl IsCopyConstructible for p38_insert_range_by_conversion_function_Ratio {
    type Type = TrueType;
}
pub fn test_0() {
    let ratios: Value<Box<[p38_insert_range_by_conversion_function_Ratio]>> =
        Rc::new(RefCell::new(Box::new([
            p38_insert_range_by_conversion_function_Ratio { num: 1 },
            p38_insert_range_by_conversion_function_Ratio { num: 2 },
        ])));
    object!(longs, CxxVector<i64>, |longs| {
        DefaultConstructible::default_constructor((longs.clone()))
    });
    CxxVector::insert_iterators(
        (longs.as_pointer()).bind_lvalue(),
        <RandomAccessIterator<i64>>::from(CxxVector::end((longs.as_pointer()).bind_lvalue())),
        ratios.decay(),
        ratios.decay().offset((2) as isize),
        |__dst, __src| {
            let (__return, (__arg0,)) = (__dst, (__src,));
            __return.write(
                (({ p38_insert_range_by_conversion_function_Ratio::to_i32((__arg0).clone()) })
                    as i64),
            );
        },
    );
    assert!(
        ((CxxVector::element((longs.as_pointer()).bind_lvalue(), 0_usize).read()) == 1_i64)
            && ((CxxVector::element((longs.as_pointer()).bind_lvalue(), 1_usize).read()) == 2_i64)
    );
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p38_insert_range_best_conversion_function_Level {
    #[offset(0)]
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub fn to_i16(this: Ptr<Self>) -> i16 {
        return (this.with(|__s| __s.raw_) as i16);
    }
    pub fn to_i64(this: Ptr<Self>) -> i64 {
        return ((this.with(|__s| __s.raw_) as i64) * 100_i64);
    }
}
impl IsNothrowMoveConstructible for p38_insert_range_best_conversion_function_Level {
    type Type = TrueType;
}
impl IsCopyConstructible for p38_insert_range_best_conversion_function_Level {
    type Type = TrueType;
}
pub fn test_1() {
    let levels: Value<Box<[p38_insert_range_best_conversion_function_Level]>> =
        Rc::new(RefCell::new(Box::new([
            p38_insert_range_best_conversion_function_Level { raw_: 3 },
            p38_insert_range_best_conversion_function_Level { raw_: 4 },
        ])));
    object!(ints, CxxVector<i32>, |ints| {
        DefaultConstructible::default_constructor((ints.clone()))
    });
    CxxVector::insert_iterators(
        (ints.as_pointer()).bind_lvalue(),
        <RandomAccessIterator<i32>>::from(CxxVector::end((ints.as_pointer()).bind_lvalue())),
        levels.decay(),
        levels.decay().offset((2) as isize),
        |__dst, __src| {
            let (__return, (__arg0,)) = (__dst, (__src,));
            __return.write(
                (({ p38_insert_range_best_conversion_function_Level::to_i16((__arg0).clone()) })
                    as i32),
            );
        },
    );
    assert!(
        ((CxxVector::element((ints.as_pointer()).bind_lvalue(), 0_usize).read()) == 3)
            && ((CxxVector::element((ints.as_pointer()).bind_lvalue(), 1_usize).read()) == 4)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
