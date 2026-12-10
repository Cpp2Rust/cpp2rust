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
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Reading {
    pub raw_: i32,
}
impl Reading {
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (((*this).raw_ as i64) * (10_i64));
    }
}
operators!(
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
    object!(v1, CxxVector<u32>, |v1| {
        Constructor::constructor((v1), ());
        CxxVector::<u32, CxxStdAllocator<u32>>::insert_iterators(
            (v1).bind_lvalue(),
            CxxVector::<u32, CxxStdAllocator<u32>>::end((v1).bind_lvalue()),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write((*__arg0));
            },
        );
    });
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)) == (1_u32))
            && ((*CxxVector::element((&mut v1).bind_lvalue(), 1_usize)) == (2_u32)))
            && ((*CxxVector::element((&mut v1).bind_lvalue(), 2_usize)) == (3_u32))
    );
    object!(v2, CxxVector<u64>, |v2| {
        Constructor::constructor((v2), ());
        CxxVector::<u64, CxxStdAllocator<u64>>::insert_iterators(
            (v2).bind_lvalue(),
            CxxVector::<u64, CxxStdAllocator<u64>>::end((v2).bind_lvalue()),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write(((*__arg0) as u64));
            },
        );
    });
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (1_u64))
            && ((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (2_u64)))
            && ((*CxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (3_u64))
    );
    object!(v3, CxxVector<i32>, |v3| {
        Constructor::constructor((v3), ());
        CxxVector::<i32, CxxStdAllocator<i32>>::insert_iterators(
            (v3).bind_lvalue(),
            CxxVector::<i32, CxxStdAllocator<i32>>::end((v3).bind_lvalue()),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write(((*__arg0) as i32));
            },
        );
    });
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (1))
            && ((*CxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (2)))
            && ((*CxxVector::element((&mut v3).bind_lvalue(), 2_usize)) == (3))
    );
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v4, CxxVector<u32>, |v4| {
        let mut __tmp_0: CxxVector<u32> = ZeroInitialization::zero_init();
        {
            {
                Constructor::constructor((&raw mut __tmp_0), ());
                CxxVector::<u32, CxxStdAllocator<u32>>::insert_iterators(
                    (&raw mut __tmp_0).bind_lvalue(),
                    CxxVector::<u32, CxxStdAllocator<u32>>::end((&raw mut __tmp_0).bind_lvalue()),
                    src1.as_ptr(),
                    src1.as_ptr().add(src1.len()),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        __return.write((*__arg0));
                    },
                );
            };
        }
    });
    assert!(((CxxVector::size((&mut v4).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v4).bind_lvalue(), 0_usize)) == (1_u32))
            && ((*CxxVector::element((&mut v4).bind_lvalue(), 1_usize)) == (2_u32)))
            && ((*CxxVector::element((&mut v4).bind_lvalue(), 2_usize)) == (3_u32))
    );
    let mut lit_end: *const libc::c_char =
        match ((c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4]),) {
            (__tmp_1,) => (*__tmp_1).as_ptr().add((*__tmp_1).len()),
        };
    assert!((((*(lit_end.offset(-((1) as isize)))) as i32) == (('\0' as libc::c_char) as i32)));
    assert!((((*(lit_end.offset(-((4) as isize)))) as i32) == (('a' as libc::c_char) as i32)));
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    object!(v5, CxxVector<u8>, |v5| {
        Constructor::constructor((v5), ());
        CxxVector::<u8, CxxStdAllocator<u8>>::insert_iterators(
            (v5).bind_lvalue(),
            CxxVector::<u8, CxxStdAllocator<u8>>::end((v5).bind_lvalue()),
            start,
            start.offset((len) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write((*__arg0));
            },
        );
    });
    assert!(((CxxVector::size((&mut v5).bind_lvalue_const())) == (5_usize)));
    assert!(
        (((*CxxVector::element((&mut v5).bind_lvalue(), 0_usize)) as i32) == (10))
            && (((*CxxVector::element((&mut v5).bind_lvalue(), 4_usize)) as i32) == (50))
    );
    let mut m: Map<i32, (i32, i32)> = Map::new();
    {
        let mut __tmp_2: i32;
        (*m.subscript_move(
            {
                __tmp_2 = 1;
                &mut __tmp_2
            },
            || 0_i32,
        )) = 10
    };
    {
        let mut __tmp_3: i32;
        (*m.subscript_move(
            {
                __tmp_3 = 2;
                &mut __tmp_3
            },
            || 0_i32,
        )) = 20
    };
    {
        let mut __tmp_4: i32;
        (*m.subscript_move(
            {
                __tmp_4 = 3;
                &mut __tmp_4
            },
            || 0_i32,
        )) = 30
    };
    object!(v6, CxxVector<(i32, i32)>, |v6| {
        Constructor::constructor((v6), ());
        CxxVector::<(i32, i32), CxxStdAllocator<(i32, i32)>>::insert_iterators(
            (v6).bind_lvalue(),
            CxxVector::<(i32, i32), CxxStdAllocator<(i32, i32)>>::end((v6).bind_lvalue()),
            m.begin(),
            m.end(),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                {
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(__return)).0, (&raw const (*__arg0).0,));
                        __return.write((*__arg0));
                    };
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(__return)).1, (&raw const (*__arg0).1,));
                        __return.write((*__arg0));
                    };
                };
            },
        );
    });
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*CxxVector::element((&mut v6).bind_lvalue(), 0_usize)).0) == (1))
            && (((*CxxVector::element((&mut v6).bind_lvalue(), 0_usize)).1) == (10))
    );
    assert!(
        (((*CxxVector::element((&mut v6).bind_lvalue(), 2_usize)).0) == (3))
            && (((*CxxVector::element((&mut v6).bind_lvalue(), 2_usize)).1) == (30))
    );
    {
        let mut __tmp_5: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init();
        let mut __tmp_6: RandomAccessIterator<(i32, i32)>;
        CxxVector::insert_iterators(
            (&mut v6).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    ({
                        Addition::addition(
                            (&raw mut __tmp_5),
                            ({
                                __tmp_6 = CxxVector::begin((&mut v6).bind_lvalue());
                                &mut __tmp_6
                            })
                            .bind_lvalue_const(),
                            (&1_isize).bind_lvalue_const(),
                        );
                        &mut __tmp_5
                    })
                    .bind_lvalue_const(),
                );
                __v
            },
            m.begin(),
            m.end(),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                {
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(__return)).0, (&raw const (*__arg0).0,));
                        __return.write((*__arg0));
                    };
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(__return)).1, (&raw const (*__arg0).1,));
                        __return.write((*__arg0));
                    };
                };
            },
        )
    };
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (6_usize)));
    assert!(
        ((((*CxxVector::element((&mut v6).bind_lvalue(), 1_usize)).0) == (1))
            && (((*CxxVector::element((&mut v6).bind_lvalue(), 3_usize)).0) == (3)))
            && (((*CxxVector::element((&mut v6).bind_lvalue(), 4_usize)).0) == (2))
    );
    let mut ints: [i32; 3] = [4, 5, 6];
    object!(v7, CxxVector<Degrees>, |v7| {
        Constructor::constructor((v7), ());
        CxxVector::<Degrees, CxxStdAllocator<Degrees>>::insert_iterators(
            (v7).bind_lvalue(),
            CxxVector::<Degrees, CxxStdAllocator<Degrees>>::end((v7).bind_lvalue()),
            ints.as_mut_ptr(),
            ints.as_mut_ptr().offset((3) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                Degrees::constructor_1(__return, (*__arg0));
            },
        );
    });
    assert!((((*CxxVector::element((&mut v7).bind_lvalue(), 1_usize)).value) == (5)));
    let mut readings: [Reading; 2] = [Reading { raw_: 4 }, Reading { raw_: 5 }];
    object!(v8, CxxVector<i64>, |v8| {
        Constructor::constructor((v8), ());
        CxxVector::<i64, CxxStdAllocator<i64>>::insert_iterators(
            (v8).bind_lvalue(),
            CxxVector::<i64, CxxStdAllocator<i64>>::end((v8).bind_lvalue()),
            readings.as_mut_ptr(),
            readings.as_mut_ptr().offset((2) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                __return.write(Reading::to_i64(&raw const (*__arg0)));
            },
        );
    });
    assert!(
        ((*CxxVector::element((&mut v8).bind_lvalue(), 0_usize)) == (40_i64))
            && ((*CxxVector::element((&mut v8).bind_lvalue(), 1_usize)) == (50_i64))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
