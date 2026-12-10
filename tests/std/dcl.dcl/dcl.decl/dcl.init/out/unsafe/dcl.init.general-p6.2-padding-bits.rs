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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_2_zero_initialized_padding_Padded {
    pub letter: libc::c_char,
    pub number: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_2_zero_initialized_padding_TailPadded {
    pub number: i32,
    pub letter: libc::c_char,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p6_2_zero_initialized_padding_HoldsPadded {
    pub letter: libc::c_char,
    pub inner: p6_2_zero_initialized_padding_Padded,
    pub small: i16,
}
pub static mut static_padded_0: std::cell::LazyCell<p6_2_zero_initialized_padding_Padded> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p6_2_zero_initialized_padding_Padded =
                <p6_2_zero_initialized_padding_Padded>::default();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut static_padded_0,
                ))
            });
            __static
        }
    });
pub static mut static_tail_padded_1: std::cell::LazyCell<p6_2_zero_initialized_padding_TailPadded> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: p6_2_zero_initialized_padding_TailPadded =
                <p6_2_zero_initialized_padding_TailPadded>::default();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut static_tail_padded_1,
                ))
            });
            __static
        }
    });
pub static mut static_holds_padded_2: std::cell::LazyCell<
    p6_2_zero_initialized_padding_HoldsPadded,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: p6_2_zero_initialized_padding_HoldsPadded =
            <p6_2_zero_initialized_padding_HoldsPadded>::default();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut static_holds_padded_2,
            ))
        });
        __static
    }
});
pub static mut static_padded_array_3: std::cell::LazyCell<
    [p6_2_zero_initialized_padding_Padded; 2],
> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: [p6_2_zero_initialized_padding_Padded; 2] =
            [<p6_2_zero_initialized_padding_Padded>::default(); 2];
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut static_padded_array_3,
            ))
        });
        __static
    }
});
pub unsafe fn check_zero_bytes_4(mut bytes: *const u8, mut size: u64) {
    {
        let mut i: u64 = 0_u64;
        'loop_: while ((i) < (size)) {
            'for_body: {
                assert!((((*bytes.offset((i) as isize)) as i32) == (0)));
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn test_5() {
    check_zero_bytes_4(
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_padded_0))
            as *mut p6_2_zero_initialized_padding_Padded) as *const u8),
        (::std::mem::size_of::<p6_2_zero_initialized_padding_Padded>() as u64),
    );
    check_zero_bytes_4(
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_tail_padded_1))
            as *mut p6_2_zero_initialized_padding_TailPadded) as *const u8),
        (::std::mem::size_of::<p6_2_zero_initialized_padding_TailPadded>() as u64),
    );
    check_zero_bytes_4(
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_holds_padded_2))
            as *mut p6_2_zero_initialized_padding_HoldsPadded) as *const u8),
        (::std::mem::size_of::<p6_2_zero_initialized_padding_HoldsPadded>() as u64),
    );
    ({
        let _bytes: *const u8 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_padded_array_3))
                as *mut [p6_2_zero_initialized_padding_Padded; 2]) as *const u8);
        let _size: u64 =
            (::std::mem::size_of::<[p6_2_zero_initialized_padding_Padded; 2]>() as u64);
        check_zero_bytes_4(_bytes, _size)
    });
    let mut value_padded: p6_2_zero_initialized_padding_Padded =
        <p6_2_zero_initialized_padding_Padded>::default();
    check_zero_bytes_4(
        ((&mut value_padded as *mut p6_2_zero_initialized_padding_Padded) as *const u8),
        (::std::mem::size_of::<p6_2_zero_initialized_padding_Padded>() as u64),
    );
    let mut value_holds_padded: p6_2_zero_initialized_padding_HoldsPadded =
        <p6_2_zero_initialized_padding_HoldsPadded>::default();
    check_zero_bytes_4(
        ((&mut value_holds_padded as *mut p6_2_zero_initialized_padding_HoldsPadded) as *const u8),
        (::std::mem::size_of::<p6_2_zero_initialized_padding_HoldsPadded>() as u64),
    );
    let mut heap_padded: *mut p6_2_zero_initialized_padding_Padded =
        (Box::leak(Box::new(<p6_2_zero_initialized_padding_Padded>::default()))
            as *mut p6_2_zero_initialized_padding_Padded);
    check_zero_bytes_4(
        (heap_padded as *const u8),
        (::std::mem::size_of::<p6_2_zero_initialized_padding_Padded>() as u64),
    );
    {
        let __p = heap_padded;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut heap_tail_padded: *mut p6_2_zero_initialized_padding_TailPadded = (Box::leak(Box::new(
        <p6_2_zero_initialized_padding_TailPadded>::default(),
    ))
        as *mut p6_2_zero_initialized_padding_TailPadded);
    check_zero_bytes_4(
        (heap_tail_padded as *const u8),
        (::std::mem::size_of::<p6_2_zero_initialized_padding_TailPadded>() as u64),
    );
    {
        let __p = heap_tail_padded;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const static_padded_0);
    std::cell::LazyCell::force(&*&raw const static_tail_padded_1);
    std::cell::LazyCell::force(&*&raw const static_holds_padded_2);
    std::cell::LazyCell::force(&*&raw const static_padded_array_3);
}
