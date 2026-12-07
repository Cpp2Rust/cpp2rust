extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl Degrees {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_i64, LvalueRef<Const<Reading >>, i64 )]
#[byte_size(4)]
pub struct Reading {
    #[offset(0)]
    pub raw_: i32,
}
impl Reading {
    pub fn to_i64(this: Ptr<Self>) -> i64 {
        return ((this.with(|__s| __s.raw_) as i64) * 10_i64);
    }
}
comparisons!(
    Reading,
    is_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } == { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } != { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } < { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } > { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } <= { ({ Reading::to_i64((__rhs).clone()) }) })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ Reading::to_i64((__lhs).clone()) }) } >= { ({ Reading::to_i64((__rhs).clone()) }) })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let v1: Value<CxxVector<u32, CxxStdAllocator<u32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u32 , CxxStdAllocator<u32 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src.decay(),
            src.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<u32, CxxStdAllocator<u32>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
            0_usize
        )
        .read())
            == 1_u32)
            && ((CxxVector::element(
                (v1.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                1_usize
            )
            .read())
                == 2_u32))
            && ((CxxVector::element(
                (v1.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                2_usize
            )
            .read())
                == 3_u32)
    );
    let v2: Value<CxxVector<u64, CxxStdAllocator<u64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u64 , CxxStdAllocator<u64 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src.decay(),
            src.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<u64, CxxStdAllocator<u64>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            0_usize
        )
        .read())
            == 1_u64)
            && ((CxxVector::element(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                1_usize
            )
            .read())
                == 2_u64))
            && ((CxxVector::element(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                2_usize
            )
            .read())
                == 3_u64)
    );
    let v3: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src.decay(),
            src.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 1)
            && ((CxxVector::element(
                (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 2))
            && ((CxxVector::element(
                (v3.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 3)
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let v4: Value<CxxVector<u32, CxxStdAllocator<u32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u32 , CxxStdAllocator<u32 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src1.decay(),
            src1.decay().to_end(),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v4.as_pointer()).bind::<LvalueRef<Const<CxxVector<u32, CxxStdAllocator<u32>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (v4.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
            0_usize
        )
        .read())
            == 1_u32)
            && ((CxxVector::element(
                (v4.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                1_usize
            )
            .read())
                == 2_u32))
            && ((CxxVector::element(
                (v4.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                2_usize
            )
            .read())
                == 3_u32)
    );
    let mut lit_end: Ptr<i8> = Ptr::<i8>::from_string_literal(b"abc").to_end();
    assert!(((((lit_end.offset(-((1) as isize))).read()) as i32) == (('\0' as i8) as i32)));
    assert!(((((lit_end.offset(-((4) as isize))).read()) as i32) == (('a' as i8) as i32)));
    let buf: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::new([10_u8, 20_u8, 30_u8, 40_u8, 50_u8])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    let v5: Value<CxxVector<u8, CxxStdAllocator<u8>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            (start).clone(),
            start.offset((len) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v5.as_pointer()).bind::<LvalueRef<Const<CxxVector<u8, CxxStdAllocator<u8>>>>>()
        ) == 5_usize)
    );
    assert!(
        (((CxxVector::element(
            (v5.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            0_usize
        )
        .read()) as i32)
            == 10)
            && (((CxxVector::element(
                (v5.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                4_usize
            )
            .read()) as i32)
                == 50)
    );
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_0,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_0, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(10);
    match (Rc::new(RefCell::new(2)).as_pointer(),) {
        (__tmp_1,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_1, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(20);
    match (Rc::new(RefCell::new(3)).as_pointer(),) {
        (__tmp_2,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_2, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(30);
    let v6: Value<CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>> =
        Rc::new(RefCell::new({
            object!(
                __v,
                CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>
            );
            CxxVector::insert_iterators(
                LvalueRef::bind(__v.as_pointer()),
                CxxVector::end(LvalueRef::bind(__v.as_pointer())),
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
            );
            move_constructed(&__v.as_pointer())
        }));
    assert!(
        (CxxVector::size((v6.as_pointer()).bind::<LvalueRef<
            Const<CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>>,
        >>())
            == 3_usize)
    );
    assert!(
        ({
            ((*(*CxxVector::element(
                (v6.as_pointer()).bind::<LvalueRef<
                    CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>,
                >>(),
                0_usize,
            )
            .upgrade()
            .deref())
            .0
            .borrow())
                == 1)
                && ((*(*CxxVector::element(
                    (v6.as_pointer()).bind::<LvalueRef<
                        CxxVector<
                            (Value<i32>, Value<i32>),
                            CxxStdAllocator<(Value<i32>, Value<i32>)>,
                        >,
                    >>(),
                    0_usize,
                )
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 10)
        })
    );
    assert!(
        ({
            ((*(*CxxVector::element(
                (v6.as_pointer()).bind::<LvalueRef<
                    CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>,
                >>(),
                2_usize,
            )
            .upgrade()
            .deref())
            .0
            .borrow())
                == 3)
                && ((*(*CxxVector::element(
                    (v6.as_pointer()).bind::<LvalueRef<
                        CxxVector<
                            (Value<i32>, Value<i32>),
                            CxxStdAllocator<(Value<i32>, Value<i32>)>,
                        >,
                    >>(),
                    2_usize,
                )
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 30)
        })
    );
    CxxVector::insert_iterators(
        (v6.as_pointer()).bind::<LvalueRef<
            CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>,
        >>(),
        <RandomAccessIterator<(Value<i32>, Value<i32>)>>::from(
            CxxVector::begin((v6.as_pointer()).bind::<LvalueRef<
                CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>,
            >>())
            .iter_add(1_isize),
        ),
        m.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
        m.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
    );
    assert!(
        (CxxVector::size((v6.as_pointer()).bind::<LvalueRef<
            Const<CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>>,
        >>())
            == 6_usize)
    );
    assert!(
        ({
            (((*(*CxxVector::element(
                (v6.as_pointer()).bind::<LvalueRef<
                    CxxVector<(Value<i32>, Value<i32>), CxxStdAllocator<(Value<i32>, Value<i32>)>>,
                >>(),
                1_usize,
            )
            .upgrade()
            .deref())
            .0
            .borrow())
                == 1)
                && ((*(*CxxVector::element(
                    (v6.as_pointer()).bind::<LvalueRef<
                        CxxVector<
                            (Value<i32>, Value<i32>),
                            CxxStdAllocator<(Value<i32>, Value<i32>)>,
                        >,
                    >>(),
                    3_usize,
                )
                .upgrade()
                .deref())
                .0
                .borrow())
                    == 3))
                && ((*(*CxxVector::element(
                    (v6.as_pointer()).bind::<LvalueRef<
                        CxxVector<
                            (Value<i32>, Value<i32>),
                            CxxStdAllocator<(Value<i32>, Value<i32>)>,
                        >,
                    >>(),
                    4_usize,
                )
                .upgrade()
                .deref())
                .0
                .borrow())
                    == 2)
        })
    );
    let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([4, 5, 6])));
    let v7: Value<CxxVector<Degrees, CxxStdAllocator<Degrees>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Degrees , CxxStdAllocator<Degrees > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            ints.decay(),
            ints.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::element(
            (v7.as_pointer()).bind::<LvalueRef<CxxVector<Degrees, CxxStdAllocator<Degrees>>>>(),
            1_usize
        )
        .with(|__s| __s.value)
            == 5)
    );
    let readings: Value<Box<[Reading]>> = Rc::new(RefCell::new(Box::new([
        Reading { raw_: 4 },
        Reading { raw_: 5 },
    ])));
    let v8: Value<CxxVector<i64, CxxStdAllocator<i64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i64 , CxxStdAllocator<i64 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            readings.decay(),
            readings.decay().offset((2) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        ((CxxVector::element(
            (v8.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            0_usize
        )
        .read())
            == 40_i64)
            && ((CxxVector::element(
                (v8.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                1_usize
            )
            .read())
                == 50_i64)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
