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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct TestAllocator_int_ {}
impl TestAllocator_int_ {
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut i32 {
        return Box::leak((0..n).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut i32, mut _a1: usize) {
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct TestAllocator_double_ {}
impl TestAllocator_double_ {
    pub unsafe fn allocate(this: *mut Self, mut n: usize) -> *mut f64 {
        return Box::leak((0..n).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr();
    }
    pub unsafe fn deallocate(this: *mut Self, mut p: *mut f64, mut _a1: usize) {
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<f64>(),
                )))
            }
        };
    }
}
pub unsafe fn copy_0(mut copy_vector: UnsafeCxxVector<i32, TestAllocator_int_>) {}
pub unsafe fn fn_1(
    v: *mut UnsafeCxxVector<i32, TestAllocator_int_>,
    mut v3: UnsafeCxxVector<i32, TestAllocator_int_>,
) {
    UnsafeCxxVector::push_back_rvalue((v).bind_lvalue(), (&mut 20).bind_rvalue());
    let mut x: i32 = 0_i32;
    let mut v4: *mut UnsafeCxxVector<i32, TestAllocator_int_> =
        (&mut v3 as *mut UnsafeCxxVector<i32, TestAllocator_int_>);
    object!(v2, std_vector_int__TestAllocator_int__, |v2| {
        DefaultConstructible::default_constructor(v2)
    });
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 0).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 3).bind_rvalue());
    x = (*UnsafeCxxVector::element((v).bind_lvalue(), 2_usize));
    (*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 0_usize)) = 1;
    (*UnsafeCxxVector::element(
        (if true {
            (&mut v3 as *mut UnsafeCxxVector<i32, TestAllocator_int_>)
        } else {
            (v)
        })
        .bind_lvalue(),
        0_usize,
    )) = 7;
    (*UnsafeCxxVector::element((v4).bind_lvalue(), 1_usize)) = 13;
    assert!(((x) == (6)));
    assert!(((*UnsafeCxxVector::front((v).bind_lvalue())) == (4)));
    assert!(((*UnsafeCxxVector::element((v).bind_lvalue(), 1_usize)) == (5)));
    assert!(((*UnsafeCxxVector::element((v).bind_lvalue(), 2_usize)) == (6)));
    assert!(((*UnsafeCxxVector::back((v).bind_lvalue())) == (20)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (7)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (13)));
    UnsafeCxxVector::push_back_rvalue((v).bind_lvalue(), (&mut 20).bind_rvalue());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v1, std_vector_int__TestAllocator_int__, |v1| {
        DefaultConstructible::default_constructor(v1)
    });
    assert!(((UnsafeCxxVector::size((&mut v1).bind_lvalue_const())) == (0_usize)));
    assert!(UnsafeCxxVector::empty((&mut v1).bind_lvalue_const()));
    UnsafeCxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut 1).bind_rvalue());
    assert!(!(UnsafeCxxVector::empty((&mut v1).bind_lvalue_const())));
    UnsafeCxxVector::pop_back((&mut v1).bind_lvalue());
    assert!(UnsafeCxxVector::empty((&mut v1).bind_lvalue_const()));
    let mut s1: usize = UnsafeCxxVector::size((&mut v1).bind_lvalue_const());
    UnsafeCxxVector::resize((&mut v1).bind_lvalue(), 100_usize);
    assert!(((UnsafeCxxVector::size((&mut v1).bind_lvalue_const())) == (100_usize)));
    assert!(((*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 99_usize)) == (0)));
    (*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize)) = 40;
    (*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 99_usize)) = 50;
    assert!(((*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize)) == (40)));
    assert!(((*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 99_usize)) == (50)));
    object!(v2, std_vector_int__TestAllocator_int__, |v2| {
        DefaultConstructible::default_constructor(v2)
    });
    assert!(((UnsafeCxxVector::size((&mut v2).bind_lvalue_const())) == (0_usize)));
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 2).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 3).bind_rvalue());
    assert!(((UnsafeCxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    UnsafeCxxVector::erase(
        (&mut v2).bind_lvalue(),
        <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin((&mut v2).bind_lvalue())),
    );
    assert!(((UnsafeCxxVector::size((&mut v2).bind_lvalue_const())) == (2_usize)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (2)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (3)));
    {
        let mut __tmp_9: i32 = 100;
        UnsafeCxxVector::insert_rvalue(
            (&mut v2).bind_lvalue(),
            <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
                (&mut v2).bind_lvalue(),
            )),
            (&mut __tmp_9).bind_rvalue(),
        )
    };
    copy_0({
        let mut __v: UnsafeCxxVector<i32, TestAllocator_int_> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut v2).bind_lvalue_const());
        __v
    });
    assert!(((UnsafeCxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (100)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (2)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (3)));
    let mut s2: usize = UnsafeCxxVector::size((&mut v2).bind_lvalue_const());
    object!(v3, std_vector_int__TestAllocator_int__, |v3| {
        Constructor::constructor(v3, (100_usize, (&mut 1).bind_lvalue_const()))
    });
    assert!(((UnsafeCxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), (i as usize))) == (1))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, std_vector_double__TestAllocator_double__, |v6| {
        Constructor::constructor(v6, (s2, (&mut 2_f64).bind_lvalue_const()))
    });
    assert!(((UnsafeCxxVector::size((&mut v6).bind_lvalue_const())) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element((&mut v6).bind_lvalue(), (i as usize))) == (2_f64))
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = (UnsafeCxxVector::data((&mut v6).bind_lvalue())).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = UnsafeCxxVector::data((&mut v3).bind_lvalue());
    assert!(((*p2) == (1)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (1)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (1)));
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (99)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (1)));
    p2.prefix_inc();
    (*p2) = 98;
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (99)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (98)));
    assert!(((UnsafeCxxVector::capacity((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((UnsafeCxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    UnsafeCxxVector::reserve((&mut v3).bind_lvalue(), 200_usize);
    assert!(((UnsafeCxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((UnsafeCxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    UnsafeCxxVector::reserve((&mut v3).bind_lvalue(), 50_usize);
    assert!(((UnsafeCxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((UnsafeCxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    UnsafeCxxVector::reserve((&mut v3).bind_lvalue(), 200_usize);
    assert!(((UnsafeCxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((UnsafeCxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    UnsafeCxxVector::reserve((&mut v3).bind_lvalue(), 201_usize);
    assert!(((UnsafeCxxVector::capacity((&mut v3).bind_lvalue_const())) == (201_usize)));
    assert!(((UnsafeCxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((*UnsafeCxxVector::back((&mut v2).bind_lvalue())) == (3)));
    assert!(((*UnsafeCxxVector::back((&mut v3).bind_lvalue())) == (1)));
    assert!(((*UnsafeCxxVector::back((&mut v6).bind_lvalue())) == (2_f64)));
    let ref0: *mut f64 = &mut *UnsafeCxxVector::back((&mut v6).bind_lvalue());
    (*ref0) = 5_f64;
    assert!(((*UnsafeCxxVector::back((&mut v6).bind_lvalue())) == (5_f64)));
    let mut x0: f64 = (*UnsafeCxxVector::back((&mut v6).bind_lvalue()));
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(((*UnsafeCxxVector::back((&mut v6).bind_lvalue())) == (5_f64)));
    let mut idx: i32 = 0;
    assert!(((*UnsafeCxxVector::at((&mut v6).bind_lvalue(), (idx as usize))) == (2_f64)));
    assert!(
        ((*UnsafeCxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize))) == (5_f64))
    );
    let ref1: *mut f64 =
        &mut *UnsafeCxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize));
    (*ref1) += 1.5_f64;
    assert!(
        ((*UnsafeCxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize))) == (6.5_f64))
    );
    let mut x1: f64 = (*UnsafeCxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize)));
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(
        ((*UnsafeCxxVector::at((&mut v6).bind_lvalue(), (s2).wrapping_sub(1_usize))) == (6.5_f64))
    );
    object!(v7, std_vector_int__TestAllocator_int__, |v7| {
        DefaultConstructible::default_constructor(v7)
    });
    object!(v8, std_vector_int__TestAllocator_int__, |v8| {
        DefaultConstructible::default_constructor(v8)
    });
    UnsafeCxxVector::push_back_rvalue((&mut v7).bind_lvalue(), (&mut 4).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v7).bind_lvalue(), (&mut 5).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v7).bind_lvalue(), (&mut 6).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v8).bind_lvalue(), (&mut 8).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v8).bind_lvalue(), (&mut 9).bind_rvalue());
    fn_1(&mut v7, {
        let mut __v: UnsafeCxxVector<i32, TestAllocator_int_> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut v8).bind_lvalue_const());
        __v
    });
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(
        v9,
        std_vector_unsigned_int__std_allocator_unsigned_int__,
        |v9| {
            Constructor::constructor(v9, ());
            UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::insert_iterators(
                v9.bind_lvalue(),
                UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::end(v9.bind_lvalue()),
                src.as_mut_ptr(),
                src.as_mut_ptr().offset((3) as isize),
            );
        }
    );
    assert!(((UnsafeCxxVector::size((&mut v9).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*UnsafeCxxVector::element((&mut v9).bind_lvalue(), 0_usize)) == (1_u32))
            && ((*UnsafeCxxVector::element((&mut v9).bind_lvalue(), 1_usize)) == (2_u32)))
            && ((*UnsafeCxxVector::element((&mut v9).bind_lvalue(), 2_usize)) == (3_u32))
    );
    object!(
        v10,
        std_vector_unsigned_long__std_allocator_unsigned_long__,
        |v10| {
            Constructor::constructor(v10, ());
            UnsafeCxxVector::<u64, UnsafeCxxStdAllocator<u64>>::insert_iterators(
                v10.bind_lvalue(),
                UnsafeCxxVector::<u64, UnsafeCxxStdAllocator<u64>>::end(v10.bind_lvalue()),
                src.as_mut_ptr(),
                src.as_mut_ptr().offset((3) as isize),
            );
        }
    );
    assert!(((UnsafeCxxVector::size((&mut v10).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*UnsafeCxxVector::element((&mut v10).bind_lvalue(), 0_usize)) == (1_u64))
            && ((*UnsafeCxxVector::element((&mut v10).bind_lvalue(), 1_usize)) == (2_u64)))
            && ((*UnsafeCxxVector::element((&mut v10).bind_lvalue(), 2_usize)) == (3_u64))
    );
    object!(v11, std_vector_int__std_allocator_int__, |v11| {
        Constructor::constructor(v11, ());
        UnsafeCxxVector::<i32, UnsafeCxxStdAllocator<i32>>::insert_iterators(
            v11.bind_lvalue(),
            UnsafeCxxVector::<i32, UnsafeCxxStdAllocator<i32>>::end(v11.bind_lvalue()),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((3) as isize),
        );
    });
    assert!(((UnsafeCxxVector::size((&mut v11).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*UnsafeCxxVector::element((&mut v11).bind_lvalue(), 0_usize)) == (1))
            && ((*UnsafeCxxVector::element((&mut v11).bind_lvalue(), 1_usize)) == (2)))
            && ((*UnsafeCxxVector::element((&mut v11).bind_lvalue(), 2_usize)) == (3))
    );
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(
        v12,
        std_vector_unsigned_int__std_allocator_unsigned_int__,
        |v12| {
            Constructor::constructor(v12, ());
            UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::insert_iterators(
                v12.bind_lvalue(),
                UnsafeCxxVector::<u32, UnsafeCxxStdAllocator<u32>>::end(v12.bind_lvalue()),
                src1.as_ptr(),
                src1.as_ptr().add(src1.len()),
            );
        }
    );
    assert!(((UnsafeCxxVector::size((&mut v12).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*UnsafeCxxVector::element((&mut v12).bind_lvalue(), 0_usize)) == (1_u32))
            && ((*UnsafeCxxVector::element((&mut v12).bind_lvalue(), 1_usize)) == (2_u32)))
            && ((*UnsafeCxxVector::element((&mut v12).bind_lvalue(), 2_usize)) == (3_u32))
    );
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    object!(
        v13,
        std_vector_unsigned_char__std_allocator_unsigned_char__,
        |v13| {
            Constructor::constructor(v13, ());
            UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::insert_iterators(
                v13.bind_lvalue(),
                UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::end(v13.bind_lvalue()),
                start,
                start.offset((len) as isize),
            );
        }
    );
    assert!(((UnsafeCxxVector::size((&mut v13).bind_lvalue_const())) == (5_usize)));
    assert!(
        (((*UnsafeCxxVector::element((&mut v13).bind_lvalue(), 0_usize)) as i32) == (10))
            && (((*UnsafeCxxVector::element((&mut v13).bind_lvalue(), 4_usize)) as i32) == (50))
    );
    assert!(
        ((((s1).wrapping_add(s2))
            .wrapping_add(((*UnsafeCxxVector::at((&mut v2).bind_lvalue(), 0_usize)) as usize)))
            == (103_usize))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
