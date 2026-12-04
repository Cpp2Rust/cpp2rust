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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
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
#[conversion_function(to_i64, LvalueRefUnsafe<Const<Reading >>, i64 )]
pub struct Reading {
    pub raw_: i32,
}
impl Reading {
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (((*this).raw_ as i64) * (10_i64));
    }
}
impl Cpp17EqualityComparableUnsafe for Reading {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        __return.write(
            ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
                == (unsafe { Reading::to_i64(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        return ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
            == (unsafe { Reading::to_i64(&raw const (*__rhs)) }));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Reading {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        __return.write(
            ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
                != (unsafe { Reading::to_i64(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        return ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
            != (unsafe { Reading::to_i64(&raw const (*__rhs)) }));
    }
}
impl LessThanComparableUnsafe for Reading {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        __return.write(
            ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
                < (unsafe { Reading::to_i64(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        return ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
            < (unsafe { Reading::to_i64(&raw const (*__rhs)) }));
    }
}
impl PartiallyOrderedWithUnsafe for Reading {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        __return.write(
            ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
                < (unsafe { Reading::to_i64(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        return ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
            < (unsafe { Reading::to_i64(&raw const (*__rhs)) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        __return.write(
            ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
                > (unsafe { Reading::to_i64(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        return ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
            > (unsafe { Reading::to_i64(&raw const (*__rhs)) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        __return.write(
            ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
                <= (unsafe { Reading::to_i64(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        return ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
            <= (unsafe { Reading::to_i64(&raw const (*__rhs)) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        __return.write(
            ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
                >= (unsafe { Reading::to_i64(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Reading>>,
        __rhs: LvalueRefUnsafe<Const<Reading>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Reading);
        let __rhs = (__rhs.as_ptr() as *const Reading);
        return ((unsafe { Reading::to_i64(&raw const (*__lhs)) })
            >= (unsafe { Reading::to_i64(&raw const (*__rhs)) }));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    let mut v1: Vec<u32> = {
        let mut __tmp_0 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<u32> = Vec::new();
        let mut __it = src.as_mut_ptr();
        while <*mut u32 as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
            LvalueRefUnsafe::<Const<*mut u32>>::bind(&__it),
            LvalueRefUnsafe::<Const<*mut u32>>::bind(&__tmp_0),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<u32>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v1.len()) == (3_usize)));
    assert!(
        (((v1[(0_usize)]) == (1_u32)) && ((v1[(1_usize)]) == (2_u32)))
            && ((v1[(2_usize)]) == (3_u32))
    );
    let mut v2: Vec<u64> = {
        let mut __tmp_1 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<u64> = Vec::new();
        let mut __it = src.as_mut_ptr();
        while <*mut u32 as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
            LvalueRefUnsafe::<Const<*mut u32>>::bind(&__it),
            LvalueRefUnsafe::<Const<*mut u32>>::bind(&__tmp_1),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<u32>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v2.len()) == (3_usize)));
    assert!(
        (((v2[(0_usize)]) == (1_u64)) && ((v2[(1_usize)]) == (2_u64)))
            && ((v2[(2_usize)]) == (3_u64))
    );
    let mut v3: Vec<i32> = {
        let mut __tmp_2 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<i32> = Vec::new();
        let mut __it = src.as_mut_ptr();
        while <*mut u32 as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
            LvalueRefUnsafe::<Const<*mut u32>>::bind(&__it),
            LvalueRefUnsafe::<Const<*mut u32>>::bind(&__tmp_2),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<u32>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v3.len()) == (3_usize)));
    assert!((((v3[(0_usize)]) == (1)) && ((v3[(1_usize)]) == (2))) && ((v3[(2_usize)]) == (3)));
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    let mut v4: Vec<u32> = {
        let mut __tmp_3 = { src1.as_ptr().add(src1.len()) };
        let mut __v: Vec<u32> = Vec::new();
        let mut __it = src1.as_ptr();
        while <*const u32 as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
            LvalueRefUnsafe::<Const<*const u32>>::bind(&__it),
            LvalueRefUnsafe::<Const<*const u32>>::bind(&__tmp_3),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<u32>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v4.len()) == (3_usize)));
    assert!(
        (((v4[(0_usize)]) == (1_u32)) && ((v4[(1_usize)]) == (2_u32)))
            && ((v4[(2_usize)]) == (3_u32))
    );
    let mut lit_end: *const libc::c_char =
        match ((c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4]),) {
            (__tmp_4,) => (*__tmp_4).as_ptr().add((*__tmp_4).len()),
        };
    assert!((((*(lit_end.offset(-((1) as isize)))) as i32) == (('\0' as libc::c_char) as i32)));
    assert!((((*(lit_end.offset(-((4) as isize)))) as i32) == (('a' as libc::c_char) as i32)));
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    let mut v5: Vec<u8> = {
        let mut __tmp_5 = { start.offset((len) as isize) };
        let mut __v: Vec<u8> = Vec::new();
        let mut __it = start;
        while <*const u8 as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
            LvalueRefUnsafe::<Const<*const u8>>::bind(&__it),
            LvalueRefUnsafe::<Const<*const u8>>::bind(&__tmp_5),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<u8>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v5.len()) == (5_usize)));
    assert!(((v5[(0_usize)] as i32) == (10)) && ((v5[(4_usize)] as i32) == (50)));
    let mut m: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_6, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 10
    };
    {
        let mut __tmp_7: i32;
        (*{
            __tmp_7 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_7, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_8: i32;
        (*{
            __tmp_8 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_8, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 30
    };
    let mut v6: Vec<(i32, i32)> = {
        let mut __tmp_9 = { m.begin() };
        let mut __tmp_10 = { m.end() };
        let mut __v: Vec<(i32, i32)> = Vec::new();
        let mut __it = (__tmp_9).clone();
        while <UnsafeBidirectionalIterator<(i32 , i32 ) >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i32 , i32 ) > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i32 , i32 ) > >>::bind(&__tmp_10 ), ) { __v.push(ZeroInitializationUnsafe::zero_init()); ConstructibleFromUnsafe::construct( __v.as_mut_ptr().add(__v.len() - 1), (LvalueRefUnsafe::<Const<(i32 , i32 ) >>::bind(__it.iter_deref()),), ); __it.iter_inc(); }
        __v
    };
    assert!(((v6.len()) == (3_usize)));
    assert!(((v6[(0_usize)].0) == (1)) && ((v6[(0_usize)].1) == (10)));
    assert!(((v6[(2_usize)].0) == (3)) && ((v6[(2_usize)].1) == (30)));
    {
        let mut __tmp_11 =
            { <UnsafeRandomAccessIterator<(i32, i32)>>::from(v6.begin().iter_add(1_isize)) };
        let mut __tmp_12 = { m.begin() };
        let mut __tmp_13 = { m.end() };
        let __off =
            __tmp_11.iter_distance(&UnsafeRandomAccessIterator::Vec(v6.as_mut_ptr())) as usize;
        let mut __tmp: Vec<(i32, i32)> = Vec::new();
        let mut __it = (__tmp_12).clone();
        while <UnsafeBidirectionalIterator<(i32 , i32 ) >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i32 , i32 ) > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(i32 , i32 ) > >>::bind(&__tmp_13 ), ) { __tmp.push(ZeroInitializationUnsafe::zero_init()); ConstructibleFromUnsafe::construct( __tmp.as_mut_ptr().add(__tmp.len() - 1), (LvalueRefUnsafe::<Const<(i32 , i32 ) >>::bind(__it.iter_deref()),), ); __it.iter_inc(); }
        v6.splice(__off..__off, __tmp);
        UnsafeRandomAccessIterator::Vec(v6.as_mut_ptr().add(__off))
    };
    assert!(((v6.len()) == (6_usize)));
    assert!(
        (((v6[(1_usize)].0) == (1)) && ((v6[(3_usize)].0) == (3))) && ((v6[(4_usize)].0) == (2))
    );
    let mut ints: [i32; 3] = [4, 5, 6];
    let mut v7: Vec<Degrees> = {
        let mut __tmp_14 = { ints.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<Degrees> = Vec::new();
        let mut __it = ints.as_mut_ptr();
        while <*mut i32 as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
            LvalueRefUnsafe::<Const<*mut i32>>::bind(&__it),
            LvalueRefUnsafe::<Const<*mut i32>>::bind(&__tmp_14),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v7[(1_usize)].value) == (5)));
    let mut readings: [Reading; 2] = [Reading { raw_: 4 }, Reading { raw_: 5 }];
    let mut v8: Vec<i64> = {
        let mut __tmp_15 = { readings.as_mut_ptr().offset((2) as isize) };
        let mut __v: Vec<i64> = Vec::new();
        let mut __it = readings.as_mut_ptr();
        while <*mut Reading as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
            LvalueRefUnsafe::<Const<*mut Reading>>::bind(&__it),
            LvalueRefUnsafe::<Const<*mut Reading>>::bind(&__tmp_15),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<Reading>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(((v8[(0_usize)]) == (40_i64)) && ((v8[(1_usize)]) == (50_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
