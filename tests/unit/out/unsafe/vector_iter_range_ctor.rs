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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_i64, LvalueRef<Const<Reading >>, i64 )]
pub struct Reading {
    pub raw_: i32,
}
impl Reading {
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (((*this).raw_ as i64) * (10_i64));
    }
}
comparisons!(
    Reading,
    is_equal = |__lhs, __rhs| {
        ((Reading::to_i64(&raw const (*__lhs))) == (Reading::to_i64(&raw const (*__rhs))))
    },
    is_not_equal = |__lhs, __rhs| {
        ((Reading::to_i64(&raw const (*__lhs))) != (Reading::to_i64(&raw const (*__rhs))))
    },
    is_less = |__lhs, __rhs| {
        ((Reading::to_i64(&raw const (*__lhs))) < (Reading::to_i64(&raw const (*__rhs))))
    },
    is_greater = |__lhs, __rhs| {
        ((Reading::to_i64(&raw const (*__lhs))) > (Reading::to_i64(&raw const (*__rhs))))
    },
    is_less_equal = |__lhs, __rhs| {
        ((Reading::to_i64(&raw const (*__lhs))) <= (Reading::to_i64(&raw const (*__rhs))))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((Reading::to_i64(&raw const (*__lhs))) >= (Reading::to_i64(&raw const (*__rhs))))
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    let mut v1: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> = {
        let mut __v: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::end(LvalueRef::bind(&raw mut __v)),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
        );
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v1).bind::<LvalueRef<Const<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
            0_usize
        )) == (1_u32))
            && ((*UnsafeCxxVector::element(
                (&mut v1).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
                1_usize
            )) == (2_u32)))
            && ((*UnsafeCxxVector::element(
                (&mut v1).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
                2_usize
            )) == (3_u32))
    );
    let mut v2: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> = {
        let mut __v: UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<u64, UnsafeCxxStdAllocator<u64>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<u64, UnsafeCxxStdAllocator<u64>>::end(LvalueRef::bind(&raw mut __v)),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
        );
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2).bind::<LvalueRef<Const<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v2).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
            0_usize
        )) == (1_u64))
            && ((*UnsafeCxxVector::element(
                (&mut v2).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
                1_usize
            )) == (2_u64)))
            && ((*UnsafeCxxVector::element(
                (&mut v2).bind::<LvalueRef<UnsafeCxxVector<u64, UnsafeCxxStdAllocator<u64>>>>(),
                2_usize
            )) == (3_u64))
    );
    let mut v3: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<i32, UnsafeCxxStdAllocator<i32>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<i32, UnsafeCxxStdAllocator<i32>>::end(LvalueRef::bind(&raw mut __v)),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
        );
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v3).bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v3).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize
        )) == (1))
            && ((*UnsafeCxxVector::element(
                (&mut v3).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                1_usize
            )) == (2)))
            && ((*UnsafeCxxVector::element(
                (&mut v3).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                2_usize
            )) == (3))
    );
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    let mut v4: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> = {
        let mut __v: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::end(LvalueRef::bind(&raw mut __v)),
            src1.as_ptr(),
            src1.as_ptr().add(src1.len()),
        );
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v4).bind::<LvalueRef<Const<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v4).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
            0_usize
        )) == (1_u32))
            && ((*UnsafeCxxVector::element(
                (&mut v4).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
                1_usize
            )) == (2_u32)))
            && ((*UnsafeCxxVector::element(
                (&mut v4).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
                2_usize
            )) == (3_u32))
    );
    let mut lit_end: *const libc::c_char =
        match ((c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4]),) {
            (__tmp_0,) => (*__tmp_0).as_ptr().add((*__tmp_0).len()),
        };
    assert!((((*(lit_end.offset(-((1) as isize)))) as i32) == (('\0' as libc::c_char) as i32)));
    assert!((((*(lit_end.offset(-((4) as isize)))) as i32) == (('a' as libc::c_char) as i32)));
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    let mut v5: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> = {
        let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::end(LvalueRef::bind(&raw mut __v)),
            start,
            start.offset((len) as isize),
        );
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v5).bind::<LvalueRef<Const<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>>()
        )) == (5_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v5).bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
            0_usize
        )) as i32)
            == (10))
            && (((*UnsafeCxxVector::element(
                (&mut v5).bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
                4_usize
            )) as i32)
                == (50))
    );
    let mut m: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_1: i32;
        (*{
            __tmp_1 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_1, |__k| cpp_move!(__k), || 0_i32))
        }) = 10
    };
    {
        let mut __tmp_2: i32;
        (*{
            __tmp_2 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_2, |__k| cpp_move!(__k), || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_3: i32;
        (*{
            __tmp_3 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_3, |__k| cpp_move!(__k), || 0_i32))
        }) = 30
    };
    let mut v6: UnsafeCxxVector<(i32, i32), UnsafeCxxStdAllocator<(i32, i32)>> = {
        let mut __v: UnsafeCxxVector<(i32, i32), UnsafeCxxStdAllocator<(i32, i32)>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<(i32, i32), UnsafeCxxStdAllocator<(i32, i32)>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<(i32, i32), UnsafeCxxStdAllocator<(i32, i32)>>::end(LvalueRef::bind(
                &raw mut __v,
            )),
            m.begin(),
            m.end(),
        );
        __v
    };
    assert!(( ( UnsafeCxxVector::size((& mut v6 ).bind::<LvalueRef<Const<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>>()) ) == ( 3_usize ) ) );
    assert!(( ( ( (*UnsafeCxxVector::element((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), 0_usize )) .0 ) == ( 1 ) ) ) && ( ( ( (*UnsafeCxxVector::element((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), 0_usize )) .1 ) == ( 10 ) ) ) );
    assert!(( ( ( (*UnsafeCxxVector::element((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), 2_usize )) .0 ) == ( 3 ) ) ) && ( ( ( (*UnsafeCxxVector::element((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), 2_usize )) .1 ) == ( 30 ) ) ) );
    UnsafeCxxVector::insert_iterators((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), <UnsafeRandomAccessIterator<(i32 , i32 ) > >::from(UnsafeCxxVector::begin((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>()) .iter_add(1_isize ) ) , m .begin() , m .end() ) ;
    assert!(( ( UnsafeCxxVector::size((& mut v6 ).bind::<LvalueRef<Const<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>>()) ) == ( 6_usize ) ) );
    assert!(( ( ( ( (*UnsafeCxxVector::element((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), 1_usize )) .0 ) == ( 1 ) ) ) && ( ( ( (*UnsafeCxxVector::element((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), 3_usize )) .0 ) == ( 3 ) ) ) ) && ( ( ( (*UnsafeCxxVector::element((& mut v6 ).bind::<LvalueRef<UnsafeCxxVector<(i32 , i32 ) , UnsafeCxxStdAllocator<(i32 , i32 ) > >>>(), 4_usize )) .0 ) == ( 2 ) ) ) );
    let mut ints: [i32; 3] = [4, 5, 6];
    let mut v7: UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>> = {
        let mut __v: UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<Degrees, UnsafeCxxStdAllocator<Degrees>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<Degrees, UnsafeCxxStdAllocator<Degrees>>::end(LvalueRef::bind(
                &raw mut __v,
            )),
            ints.as_mut_ptr(),
            ints.as_mut_ptr().offset((3) as isize),
        );
        __v
    };
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v7).bind::<LvalueRef<UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>>>>(),
            1_usize
        ))
        .value)
            == (5))
    );
    let mut readings: [Reading; 2] = [Reading { raw_: 4 }, Reading { raw_: 5 }];
    let mut v8: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> = {
        let mut __v: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, ());
        UnsafeCxxVector::<i64, UnsafeCxxStdAllocator<i64>>::insert_iterators(
            LvalueRef::bind(&raw mut __v),
            UnsafeCxxVector::<i64, UnsafeCxxStdAllocator<i64>>::end(LvalueRef::bind(&raw mut __v)),
            readings.as_mut_ptr(),
            readings.as_mut_ptr().offset((2) as isize),
        );
        __v
    };
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v8).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            0_usize
        )) == (40_i64))
            && ((*UnsafeCxxVector::element(
                (&mut v8).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
                1_usize
            )) == (50_i64))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
