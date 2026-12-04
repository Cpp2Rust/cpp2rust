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
pub unsafe fn copy_0(mut copy_vector: Vec<i32>) {}
pub unsafe fn fn_1(v: *mut Vec<i32>, mut v3: Vec<i32>) {
    {
        let mut __tmp_0: i32 = 20;
        (*v).push_moved(&mut __tmp_0)
    };
    let mut x: i32 = 0_i32;
    let mut v4: *mut Vec<i32> = (&mut v3 as *mut Vec<i32>);
    let mut v2: Vec<i32> = Vec::new();
    {
        let mut __tmp_1: i32 = 0;
        v2.push_moved(&mut __tmp_1)
    };
    {
        let mut __tmp_2: i32 = 1;
        v2.push_moved(&mut __tmp_2)
    };
    {
        let mut __tmp_3: i32 = 3;
        v2.push_moved(&mut __tmp_3)
    };
    x = (&mut (*v))[(2_usize)];
    v2[(0_usize)] = 1;
    (&mut (*if true {
        (&mut v3 as *mut Vec<i32>)
    } else {
        (v)
    }))[(0_usize)] = 7;
    (&mut (*v4))[(1_usize)] = 13;
    assert!(((x) == (6)));
    assert!((((&mut (*v))[0]) == (4)));
    assert!((((&mut (*v))[(1_usize)]) == (5)));
    assert!((((&mut (*v))[(2_usize)]) == (6)));
    assert!(
        ((*{
            let __n = (*v).len() - 1;
            &mut (&mut (*v))[__n]
        }) == (20))
    );
    assert!(((v3[(0_usize)]) == (7)));
    assert!(((v3[(1_usize)]) == (13)));
    {
        let mut __tmp_4: i32 = 20;
        (*v).push_moved(&mut __tmp_4)
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v1: Vec<i32> = Vec::new();
    assert!(((v1.len()) == (0_usize)));
    assert!(v1.is_empty());
    {
        let mut __tmp_5: i32 = 1;
        v1.push_moved(&mut __tmp_5)
    };
    assert!(!(v1.is_empty()));
    v1.pop();
    assert!(v1.is_empty());
    let mut s1: usize = v1.len();
    v1.resize_with(100_usize, || 0_i32);
    assert!(((v1.len()) == (100_usize)));
    assert!(((v1[(99_usize)]) == (0)));
    v1[(0_usize)] = 40;
    v1[(99_usize)] = 50;
    assert!(((v1[(0_usize)]) == (40)));
    assert!(((v1[(99_usize)]) == (50)));
    let mut v2: Vec<i32> = Vec::new();
    assert!(((v2.len()) == (0_usize)));
    {
        let mut __tmp_6: i32 = 1;
        v2.push_moved(&mut __tmp_6)
    };
    {
        let mut __tmp_7: i32 = 2;
        v2.push_moved(&mut __tmp_7)
    };
    {
        let mut __tmp_8: i32 = 3;
        v2.push_moved(&mut __tmp_8)
    };
    assert!(((v2.len()) == (3_usize)));
    {
        let mut __tmp_9 = { <UnsafeRandomAccessIterator<i32>>::from(v2.begin()) };
        let pos = __tmp_9.iter_distance(&UnsafeRandomAccessIterator::Vec(v2.as_mut_ptr())) as usize;
        v2.remove(pos);
        (__tmp_9).clone()
    };
    assert!(((v2.len()) == (2_usize)));
    assert!(((v2[(0_usize)]) == (2)));
    assert!(((v2[(1_usize)]) == (3)));
    {
        let mut __tmp_10: i32 = 100;
        {
            let pos = <UnsafeRandomAccessIterator<i32>>::from(v2.begin())
                .iter_distance(&UnsafeRandomAccessIterator::Vec(v2.as_mut_ptr()))
                as usize;
            UnsafeRandomAccessIterator::Vec(
                v2.insert_mut(pos, move_constructed_unsafe(&mut *&mut __tmp_10)),
            )
        }
    };
    (unsafe { copy_0(copy_constructed_unsafe(&mut v2)) });
    assert!(((v2.len()) == (3_usize)));
    assert!(((v2[(0_usize)]) == (100)));
    assert!(((v2[(1_usize)]) == (2)));
    assert!(((v2[(2_usize)]) == (3)));
    let mut s2: usize = v2.len();
    let mut v3: Vec<i32> = Vec::from_fn(100_usize, |_| copy_constructed_unsafe(&mut 1));
    assert!(((v3.len()) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(((v3[(i as usize)]) == (1)));
            }
            i.prefix_inc();
        }
    }
    let mut v6: Vec<f64> = Vec::from_fn(s2, |_| copy_constructed_unsafe(&mut 2_f64));
    assert!(((v6.len()) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(((v6[(i as usize)]) == (2_f64)));
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = (v6.as_mut_ptr()).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = v3.as_mut_ptr();
    assert!(((*p2) == (1)));
    assert!(((v3[(0_usize)]) == (1)));
    assert!(((v3[(1_usize)]) == (1)));
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(((v3[(0_usize)]) == (99)));
    assert!(((v3[(1_usize)]) == (1)));
    p2.prefix_inc();
    (*p2) = 98;
    assert!(((v3[(0_usize)]) == (99)));
    assert!(((v3[(1_usize)]) == (98)));
    assert!(((v3.capacity()) == (100_usize)));
    assert!(((v3.len()) == (100_usize)));
    if 200_usize > v3.capacity() as usize {
        let len_0 = v3.len();
        v3.reserve_exact(200_usize - len_0 as usize);
    };
    assert!(((v3.capacity()) == (200_usize)));
    assert!(((v3.len()) == (100_usize)));
    if 50_usize > v3.capacity() as usize {
        let len_0 = v3.len();
        v3.reserve_exact(50_usize - len_0 as usize);
    };
    assert!(((v3.capacity()) == (200_usize)));
    assert!(((v3.len()) == (100_usize)));
    if 200_usize > v3.capacity() as usize {
        let len_0 = v3.len();
        v3.reserve_exact(200_usize - len_0 as usize);
    };
    assert!(((v3.capacity()) == (200_usize)));
    assert!(((v3.len()) == (100_usize)));
    if 201_usize > v3.capacity() as usize {
        let len_0 = v3.len();
        v3.reserve_exact(201_usize - len_0 as usize);
    };
    assert!(((v3.capacity()) == (201_usize)));
    assert!(((v3.len()) == (100_usize)));
    assert!(
        ((*{
            let __n = v2.len() - 1;
            &mut v2[__n]
        }) == (3))
    );
    assert!(
        ((*{
            let __n = v3.len() - 1;
            &mut v3[__n]
        }) == (1))
    );
    assert!(
        ((*{
            let __n = v6.len() - 1;
            &mut v6[__n]
        }) == (2_f64))
    );
    let ref0: *mut f64 = {
        let __n = v6.len() - 1;
        &raw mut v6[__n]
    };
    (*ref0) = 5_f64;
    assert!(
        ((*{
            let __n = v6.len() - 1;
            &mut v6[__n]
        }) == (5_f64))
    );
    let mut x0: f64 = (*{
        let __n = v6.len() - 1;
        &mut v6[__n]
    });
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(
        ((*{
            let __n = v6.len() - 1;
            &mut v6[__n]
        }) == (5_f64))
    );
    let mut idx: i32 = 0;
    assert!(((v6[(idx as usize)]) == (2_f64)));
    assert!(((v6[(s2).wrapping_sub(1_usize)]) == (5_f64)));
    let ref1: *mut f64 = &raw mut v6[(s2).wrapping_sub(1_usize)];
    (*ref1) += 1.5_f64;
    assert!(((v6[(s2).wrapping_sub(1_usize)]) == (6.5_f64)));
    let mut x1: f64 = v6[(s2).wrapping_sub(1_usize)];
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(((v6[(s2).wrapping_sub(1_usize)]) == (6.5_f64)));
    let mut v7: Vec<i32> = Vec::new();
    let mut v8: Vec<i32> = Vec::new();
    {
        let mut __tmp_11: i32 = 4;
        v7.push_moved(&mut __tmp_11)
    };
    {
        let mut __tmp_12: i32 = 5;
        v7.push_moved(&mut __tmp_12)
    };
    {
        let mut __tmp_13: i32 = 6;
        v7.push_moved(&mut __tmp_13)
    };
    {
        let mut __tmp_14: i32 = 8;
        v8.push_moved(&mut __tmp_14)
    };
    {
        let mut __tmp_15: i32 = 9;
        v8.push_moved(&mut __tmp_15)
    };
    (unsafe { fn_1(&mut v7, copy_constructed_unsafe(&mut v8)) });
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    let mut v9: Vec<u32> = {
        let mut __tmp_16 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<u32> = Vec::new();
        let mut __it = src.as_mut_ptr();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <*mut u32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*mut u32>>::bind(&__it),
                LvalueRefUnsafe::<Const<*mut u32>>::bind(&__tmp_16),
            ),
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
    assert!(((v9.len()) == (3_usize)));
    assert!(
        (((v9[(0_usize)]) == (1_u32)) && ((v9[(1_usize)]) == (2_u32)))
            && ((v9[(2_usize)]) == (3_u32))
    );
    let mut v10: Vec<u64> = {
        let mut __tmp_17 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<u64> = Vec::new();
        let mut __it = src.as_mut_ptr();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <*mut u32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*mut u32>>::bind(&__it),
                LvalueRefUnsafe::<Const<*mut u32>>::bind(&__tmp_17),
            ),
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
    assert!(((v10.len()) == (3_usize)));
    assert!(
        (((v10[(0_usize)]) == (1_u64)) && ((v10[(1_usize)]) == (2_u64)))
            && ((v10[(2_usize)]) == (3_u64))
    );
    let mut v11: Vec<i32> = {
        let mut __tmp_18 = { src.as_mut_ptr().offset((3) as isize) };
        let mut __v: Vec<i32> = Vec::new();
        let mut __it = src.as_mut_ptr();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <*mut u32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*mut u32>>::bind(&__it),
                LvalueRefUnsafe::<Const<*mut u32>>::bind(&__tmp_18),
            ),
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
    assert!(((v11.len()) == (3_usize)));
    assert!((((v11[(0_usize)]) == (1)) && ((v11[(1_usize)]) == (2))) && ((v11[(2_usize)]) == (3)));
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    let mut v12: Vec<u32> = {
        let mut __tmp_19 = { src1.as_ptr().add(src1.len()) };
        let mut __v: Vec<u32> = Vec::new();
        let mut __it = src1.as_ptr();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <*const u32 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*const u32>>::bind(&__it),
                LvalueRefUnsafe::<Const<*const u32>>::bind(&__tmp_19),
            ),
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
    assert!(((v12.len()) == (3_usize)));
    assert!(
        (((v12[(0_usize)]) == (1_u32)) && ((v12[(1_usize)]) == (2_u32)))
            && ((v12[(2_usize)]) == (3_u32))
    );
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    let mut v13: Vec<u8> = {
        let mut __tmp_20 = { start.offset((len) as isize) };
        let mut __v: Vec<u8> = Vec::new();
        let mut __it = start;
        while ConvertibleToUnsafe::<bool>::convert_value(
            <*const u8 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<*const u8>>::bind(&__it),
                LvalueRefUnsafe::<Const<*const u8>>::bind(&__tmp_20),
            ),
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
    assert!(((v13.len()) == (5_usize)));
    assert!(((v13[(0_usize)] as i32) == (10)) && ((v13[(4_usize)] as i32) == (50)));
    assert!(((((s1).wrapping_add(s2)).wrapping_add(((v2[0_usize]) as usize))) == (103_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
