extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(to_i32, LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio >>, i32 )]
pub struct p38_insert_range_by_conversion_function_Ratio {
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).num;
    }
}
impl Cpp17EqualityComparableUnsafe for p38_insert_range_by_conversion_function_Ratio {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        __return.write(
            ((unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
            }) == (unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
            })),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return ((unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
        }) == (unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
        }));
    }
}
impl WeaklyEqualityComparableWithUnsafe for p38_insert_range_by_conversion_function_Ratio {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        __return.write(
            ((unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
            }) != (unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
            })),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return ((unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
        }) != (unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
        }));
    }
}
impl LessThanComparableUnsafe for p38_insert_range_by_conversion_function_Ratio {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        __return.write(
            ((unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
            }) < (unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
            })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return ((unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
        }) < (unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
        }));
    }
}
impl PartiallyOrderedWithUnsafe for p38_insert_range_by_conversion_function_Ratio {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        __return.write(
            ((unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
            }) < (unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
            })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return ((unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
        }) < (unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
        }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        __return.write(
            ((unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
            }) > (unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
            })),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return ((unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
        }) > (unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
        }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        __return.write(
            ((unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
            }) <= (unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
            })),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return ((unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
        }) <= (unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
        }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        __return.write(
            ((unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
            }) >= (unsafe {
                p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
            })),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return ((unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs))
        }) >= (unsafe {
            p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))
        }));
    }
}
pub unsafe fn test_0() {
    let mut ratios: [p38_insert_range_by_conversion_function_Ratio; 2] = [
        p38_insert_range_by_conversion_function_Ratio { num: 1 },
        p38_insert_range_by_conversion_function_Ratio { num: 2 },
    ];
    let mut longs: Vec<i64> = Vec::new();
    {
        let mut __tmp_0 = { <UnsafeRandomAccessIterator<i64>>::from(longs.end()) };
        let mut __tmp_1 = { ratios.as_mut_ptr().offset((2) as isize) };
        let __off =
            __tmp_0.iter_distance(&UnsafeRandomAccessIterator::Vec(longs.as_mut_ptr())) as usize;
        let mut __tmp: Vec<i64> = Vec::new();
        let mut __it = ratios.as_mut_ptr();
        while <*mut p38_insert_range_by_conversion_function_Ratio  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<*mut p38_insert_range_by_conversion_function_Ratio >>::bind(&__it), LvalueRefUnsafe::<Const<*mut p38_insert_range_by_conversion_function_Ratio >>::bind(&__tmp_1 ), ) { __tmp.push(ZeroInitializationUnsafe::zero_init()); ConstructibleFromUnsafe::construct( __tmp.as_mut_ptr().add(__tmp.len() - 1), (LvalueRefUnsafe::<Const<p38_insert_range_by_conversion_function_Ratio >>::bind(__it.iter_deref()),), ); __it.iter_inc(); }
        longs.splice(__off..__off, __tmp);
        UnsafeRandomAccessIterator::Vec(longs.as_mut_ptr().add(__off))
    };
    assert!(((longs[(0_usize)]) == (1_i64)) && ((longs[(1_usize)]) == (2_i64)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(to_i16, LvalueRefUnsafe<Const<p38_insert_range_best_conversion_function_Level >>, i16 )]
#[conversion_function(to_i64, LvalueRefUnsafe<Const<p38_insert_range_best_conversion_function_Level >>, i64 )]
pub struct p38_insert_range_best_conversion_function_Level {
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub unsafe fn to_i16(this: *const Self) -> i16 {
        return ((*this).raw_ as i16);
    }
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (((*this).raw_ as i64) * (100_i64));
    }
}
pub unsafe fn test_1() {
    let mut levels: [p38_insert_range_best_conversion_function_Level; 2] = [
        p38_insert_range_best_conversion_function_Level { raw_: 3 },
        p38_insert_range_best_conversion_function_Level { raw_: 4 },
    ];
    let mut ints: Vec<i32> = Vec::new();
    {
        let mut __tmp_2 = { <UnsafeRandomAccessIterator<i32>>::from(ints.end()) };
        let mut __tmp_3 = { levels.as_mut_ptr().offset((2) as isize) };
        let __off =
            __tmp_2.iter_distance(&UnsafeRandomAccessIterator::Vec(ints.as_mut_ptr())) as usize;
        let mut __tmp: Vec<i32> = Vec::new();
        let mut __it = levels.as_mut_ptr();
        while <*mut p38_insert_range_best_conversion_function_Level  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<*mut p38_insert_range_best_conversion_function_Level >>::bind(&__it), LvalueRefUnsafe::<Const<*mut p38_insert_range_best_conversion_function_Level >>::bind(&__tmp_3 ), ) { __tmp.push(ZeroInitializationUnsafe::zero_init()); ConstructibleFromUnsafe::construct( __tmp.as_mut_ptr().add(__tmp.len() - 1), (LvalueRefUnsafe::<Const<p38_insert_range_best_conversion_function_Level >>::bind(__it.iter_deref()),), ); __it.iter_inc(); }
        ints.splice(__off..__off, __tmp);
        UnsafeRandomAccessIterator::Vec(ints.as_mut_ptr().add(__off))
    };
    assert!(((ints[(0_usize)]) == (3)) && ((ints[(1_usize)]) == (4)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
