extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_i32, LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio >>, i32 )]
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
pub fn test_0() {
    let ratios: Value<Box<[p38_insert_range_by_conversion_function_Ratio]>> =
        Rc::new(RefCell::new(Box::new([
            p38_insert_range_by_conversion_function_Ratio { num: 1 },
            p38_insert_range_by_conversion_function_Ratio { num: 2 },
        ])));
    let longs: Value<CxxVector<i64, CxxStdAllocator<i64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i64 , CxxStdAllocator<i64 > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::insert_iterators(
        (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
        <RandomAccessIterator<i64>>::from(CxxVector::end(
            (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
        )),
        ratios.decay(),
        ratios.decay().offset((2) as isize),
    );
    assert!(
        ((CxxVector::element(
            (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            0_usize
        )
        .read())
            == 1_i64)
            && ((CxxVector::element(
                (longs.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                1_usize
            )
            .read())
                == 2_i64)
    );
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_i16, LvalueRef<Const<p38_insert_range_best_conversion_function_Level >>, i16 )]
#[conversion_function(to_i64, LvalueRef<Const<p38_insert_range_best_conversion_function_Level >>, i64 )]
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
pub fn test_1() {
    let levels: Value<Box<[p38_insert_range_best_conversion_function_Level]>> =
        Rc::new(RefCell::new(Box::new([
            p38_insert_range_best_conversion_function_Level { raw_: 3 },
            p38_insert_range_best_conversion_function_Level { raw_: 4 },
        ])));
    let ints: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::insert_iterators(
        (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        <RandomAccessIterator<i32>>::from(CxxVector::end(
            (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        )),
        levels.decay(),
        levels.decay().offset((2) as isize),
    );
    assert!(
        ((CxxVector::element(
            (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 3)
            && ((CxxVector::element(
                (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 4)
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
