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
)]
pub struct Degrees {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Degrees {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConvertibleToUnsafe<Degrees> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Degrees {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Degrees as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Degrees> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Degrees {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Degrees as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Degrees> for RvalueRefUnsafe<i32> {}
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
)]
pub struct Reading {
    pub raw_: i32,
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut i64) {
        let this = this.as_ptr() as *mut Reading;
        to.write((((*this).raw_ as i64) * (10_i64)));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut bool) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut i8) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut u8) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut i16) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut u16) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut i32) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut u32) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut u64) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut i128) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut u128) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut isize) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut usize) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut f32) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<Reading>>> for Reading {}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<Reading>>> for Reading {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Reading>>, to: *mut f64) {
        unsafe {
            let mut __v: i64 = 0_i64;
            Reading::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<Reading>>> for Reading {}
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_0) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_1) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_2) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_3) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_5) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_10) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<(i32, i32)>>::bind(
                    __it.iter_deref(),
                ),),
            );
            __it.iter_inc();
        }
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_13) {
            __tmp.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
                __tmp.as_mut_ptr().add(__tmp.len() - 1),
                (LvalueRefUnsafe::<Const<(i32, i32)>>::bind(
                    __it.iter_deref(),
                ),),
            );
            __it.iter_inc();
        }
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_14) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_15) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
