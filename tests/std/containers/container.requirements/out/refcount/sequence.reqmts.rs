extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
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
impl Cpp17EqualityComparable for p38_insert_range_by_conversion_function_Ratio {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } == {
                ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) }
            == { ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) }) });
    }
}
impl WeaklyEqualityComparableWith for p38_insert_range_by_conversion_function_Ratio {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } != {
                ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) }
            != { ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) }) });
    }
}
impl LessThanComparable for p38_insert_range_by_conversion_function_Ratio {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
                ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) }
            < { ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) }) });
    }
}
impl PartiallyOrderedWith for p38_insert_range_by_conversion_function_Ratio {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
                ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) }
            < { ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) }) });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } > {
                ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) }
            > { ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) }) });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } <= {
                ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) }
            <= { ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) }) });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } >= {
                ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
            }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
        __rhs: LvalueRef<Const<p38_insert_range_by_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) }
            >= { ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) }) });
    }
}
pub fn test_0() {
    let ratios: Value<Box<[p38_insert_range_by_conversion_function_Ratio]>> =
        Rc::new(RefCell::new(Box::new([
            p38_insert_range_by_conversion_function_Ratio { num: 1 },
            p38_insert_range_by_conversion_function_Ratio { num: 2 },
        ])));
    let longs: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_0 = { <RandomAccessIterator<i64>>::from(longs.decay().end()) };
        let start_idx = __tmp_0.index();
        let temp_vec: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<p38_insert_range_by_conversion_function_Ratio>> =
            Rc::new(RefCell::new(ratios.decay()));
        let __last: Value<Ptr<p38_insert_range_by_conversion_function_Ratio>> =
            Rc::new(RefCell::new(ratios.decay().offset((2) as isize)));
        while <Ptr< p38_insert_range_by_conversion_function_Ratio >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<Ptr< p38_insert_range_by_conversion_function_Ratio > >>::bind(__it.as_pointer()), LvalueRef::<Const<Ptr< p38_insert_range_by_conversion_function_Ratio > >>::bind(__last.as_pointer()), ) { let __i = temp_vec.borrow().len(); temp_vec.borrow_mut().push(ZeroInitialization::zero_init()); ConstructibleFrom::construct( temp_vec.as_pointer().decay().offset(__i), (LvalueRef::<Const<p38_insert_range_by_conversion_function_Ratio >>::bind(__it.borrow().iter_deref()),), ); __it.borrow_mut().iter_inc(); }
        longs.as_pointer().with_mut(|v: &mut Vec<i64>| {
            v.splice(
                start_idx..start_idx,
                Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
            );
        });
        (__tmp_0).clone()
    };
    assert!(({ (*longs.borrow())[0_usize] } == 1_i64) && ({ (*longs.borrow())[1_usize] } == 2_i64));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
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
    let ints: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_1 = { <RandomAccessIterator<i32>>::from(ints.decay().end()) };
        let start_idx = __tmp_1.index();
        let temp_vec: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<p38_insert_range_best_conversion_function_Level>> =
            Rc::new(RefCell::new(levels.decay()));
        let __last: Value<Ptr<p38_insert_range_best_conversion_function_Level>> =
            Rc::new(RefCell::new(levels.decay().offset((2) as isize)));
        while <Ptr< p38_insert_range_best_conversion_function_Level >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<Ptr< p38_insert_range_best_conversion_function_Level > >>::bind(__it.as_pointer()), LvalueRef::<Const<Ptr< p38_insert_range_best_conversion_function_Level > >>::bind(__last.as_pointer()), ) { let __i = temp_vec.borrow().len(); temp_vec.borrow_mut().push(ZeroInitialization::zero_init()); ConstructibleFrom::construct( temp_vec.as_pointer().decay().offset(__i), (LvalueRef::<Const<p38_insert_range_best_conversion_function_Level >>::bind(__it.borrow().iter_deref()),), ); __it.borrow_mut().iter_inc(); }
        ints.as_pointer().with_mut(|v: &mut Vec<i32>| {
            v.splice(
                start_idx..start_idx,
                Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
            );
        });
        (__tmp_1).clone()
    };
    assert!(({ (*ints.borrow())[0_usize] } == 3) && ({ (*ints.borrow())[1_usize] } == 4));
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
