extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p6_1_zero_initialized_pointer_to_member_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe)]
pub struct p6_1_zero_initialized_pointer_to_member_HoldsSelector {
    pub selector: isize,
}
impl Default for p6_1_zero_initialized_pointer_to_member_HoldsSelector {
    fn default() -> Self {
        unsafe { p6_1_zero_initialized_pointer_to_member_HoldsSelector { selector: -1_isize } }
    }
}
pub static mut static_pm_0: std::cell::LazyCell<isize> =
    std::cell::LazyCell::new(|| unsafe { -1_isize });
pub unsafe fn test_1() {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_pm_0)) == -1_isize));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_pm_0))
            != (::std::mem::offset_of!(p6_1_zero_initialized_pointer_to_member_HasTwoInts, first)
                as isize))
    );
    let mut value_initialized: isize = -1_isize;
    assert!(((value_initialized) == -1_isize));
    assert!(
        ((value_initialized)
            != (::std::mem::offset_of!(p6_1_zero_initialized_pointer_to_member_HasTwoInts, first)
                as isize))
    );
    let mut holder: p6_1_zero_initialized_pointer_to_member_HoldsSelector =
        <p6_1_zero_initialized_pointer_to_member_HoldsSelector>::default();
    assert!(((holder.selector) == -1_isize));
    assert!(
        ((holder.selector)
            != (::std::mem::offset_of!(p6_1_zero_initialized_pointer_to_member_HasTwoInts, first)
                as isize))
    );
}
pub type p6_1_zero_initialized_scalars_Color = i32;
pub const p6_1_zero_initialized_scalars_Color_red: p6_1_zero_initialized_scalars_Color = 1;
pub const p6_1_zero_initialized_scalars_Color_green: p6_1_zero_initialized_scalars_Color = 2;
pub static mut static_int_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut static_double_3: std::cell::LazyCell<f64> =
    std::cell::LazyCell::new(|| unsafe { 0_f64 });
pub static mut static_bool_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut static_char_5: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut static_pointer_6: std::cell::LazyCell<*mut i32> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut static_enum_7: std::cell::LazyCell<p6_1_zero_initialized_scalars_Color> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut static_function_pointer_8: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub static mut thread_local_long_9: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { 0_i64 });
pub unsafe fn next_count_10() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_11)).prefix_inc());
}
pub unsafe fn test_12() {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_int_2)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut static_double_3)) == (0_f64)));
    assert!(!(*std::cell::LazyCell::force_mut(&mut *&raw mut static_bool_4)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut static_char_5)) as i32)
            == (('\0' as libc::c_char) as i32))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut static_pointer_6)).is_null());
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_enum_7))
            == ((0) as p6_1_zero_initialized_scalars_Color))
    );
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut static_enum_7))
            != (p6_1_zero_initialized_scalars_Color_red))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut static_function_pointer_8)).is_none());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut thread_local_long_9)) == (0_i64)));
    assert!(((unsafe { next_count_10() }) == (1)));
    assert!(((unsafe { next_count_10() }) == (2)));
    let mut value_int: i32 = 0_i32;
    let mut value_double: f64 = 0_f64;
    let mut value_pointer: *mut i32 = std::ptr::null_mut();
    assert!(((value_int) == (0)));
    assert!(((value_double) == (0_f64)));
    assert!((value_pointer).is_null());
    let mut heap_int: *mut i32 = (Box::leak(Box::new(0_i32)) as *mut i32);
    assert!(((*heap_int) == (0)));
    {
        let __p = heap_int;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
static mut counter_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p6_2_zero_initialized_class_Inner {
    pub number: i32,
    pub real: f64,
    pub pointer: *mut i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p6_2_zero_initialized_class_Outer {
    pub letter: libc::c_char,
    pub inner: p6_2_zero_initialized_class_Inner,
    pub numbers: [i32; 3],
    pub inners: [p6_2_zero_initialized_class_Inner; 2],
}
pub static mut static_outer_13: std::cell::LazyCell<p6_2_zero_initialized_class_Outer> =
    std::cell::LazyCell::new(|| unsafe { <p6_2_zero_initialized_class_Outer>::default() });
pub unsafe fn check_14(outer: *const p6_2_zero_initialized_class_Outer) {
    assert!((((*outer).letter as i32) == (('\0' as libc::c_char) as i32)));
    assert!((((*outer).inner.number) == (0)));
    assert!((((*outer).inner.real) == (0_f64)));
    assert!(((*outer).inner.pointer).is_null());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                assert!((((*outer).numbers[(i) as usize]) == (0)));
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                assert!((((*outer).inners[(i) as usize].number) == (0)));
                assert!((((*outer).inners[(i) as usize].real) == (0_f64)));
                assert!(((*outer).inners[(i) as usize].pointer).is_null());
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn test_15() {
    (unsafe { check_14(&(*std::cell::LazyCell::force_mut(&mut *&raw mut static_outer_13))) });
    let mut value_outer: p6_2_zero_initialized_class_Outer =
        <p6_2_zero_initialized_class_Outer>::default();
    (unsafe { check_14(&value_outer) });
    let mut heap_outer: *mut p6_2_zero_initialized_class_Outer =
        (Box::leak(Box::new(<p6_2_zero_initialized_class_Outer>::default()))
            as *mut p6_2_zero_initialized_class_Outer);
    (unsafe { check_14(&(*heap_outer)) });
    {
        let __p = heap_outer;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p6_2_zero_initialized_padding_Padded {
    pub letter: libc::c_char,
    pub number: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p6_2_zero_initialized_padding_TailPadded {
    pub number: i32,
    pub letter: libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p6_2_zero_initialized_padding_HoldsPadded {
    pub letter: libc::c_char,
    pub inner: p6_2_zero_initialized_padding_Padded,
    pub small: i16,
}
pub static mut static_padded_16: std::cell::LazyCell<p6_2_zero_initialized_padding_Padded> =
    std::cell::LazyCell::new(|| unsafe { <p6_2_zero_initialized_padding_Padded>::default() });
pub static mut static_tail_padded_17: std::cell::LazyCell<
    p6_2_zero_initialized_padding_TailPadded,
> = std::cell::LazyCell::new(|| unsafe { <p6_2_zero_initialized_padding_TailPadded>::default() });
pub static mut static_holds_padded_18: std::cell::LazyCell<
    p6_2_zero_initialized_padding_HoldsPadded,
> = std::cell::LazyCell::new(|| unsafe { <p6_2_zero_initialized_padding_HoldsPadded>::default() });
pub static mut static_padded_array_19: std::cell::LazyCell<
    [p6_2_zero_initialized_padding_Padded; 2],
> = std::cell::LazyCell::new(|| unsafe { [<p6_2_zero_initialized_padding_Padded>::default(); 2] });
pub unsafe fn check_zero_bytes_20(mut bytes: *const u8, mut size: u64) {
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
pub unsafe fn test_21() {
    (unsafe {
        check_zero_bytes_20(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_padded_16))
                as *mut p6_2_zero_initialized_padding_Padded) as *const u8),
            (::std::mem::size_of::<p6_2_zero_initialized_padding_Padded>() as u64),
        )
    });
    (unsafe {
        check_zero_bytes_20(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_tail_padded_17))
                as *mut p6_2_zero_initialized_padding_TailPadded) as *const u8),
            (::std::mem::size_of::<p6_2_zero_initialized_padding_TailPadded>() as u64),
        )
    });
    (unsafe {
        check_zero_bytes_20(
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_holds_padded_18))
                as *mut p6_2_zero_initialized_padding_HoldsPadded) as *const u8),
            (::std::mem::size_of::<p6_2_zero_initialized_padding_HoldsPadded>() as u64),
        )
    });
    (unsafe {
        let _bytes: *const u8 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut static_padded_array_19))
                as *mut [p6_2_zero_initialized_padding_Padded; 2]) as *const u8);
        let _size: u64 =
            (::std::mem::size_of::<[p6_2_zero_initialized_padding_Padded; 2]>() as u64);
        check_zero_bytes_20(_bytes, _size)
    });
    let mut value_padded: p6_2_zero_initialized_padding_Padded =
        <p6_2_zero_initialized_padding_Padded>::default();
    (unsafe {
        check_zero_bytes_20(
            ((&mut value_padded as *mut p6_2_zero_initialized_padding_Padded) as *const u8),
            (::std::mem::size_of::<p6_2_zero_initialized_padding_Padded>() as u64),
        )
    });
    let mut value_holds_padded: p6_2_zero_initialized_padding_HoldsPadded =
        <p6_2_zero_initialized_padding_HoldsPadded>::default();
    (unsafe {
        check_zero_bytes_20(
            ((&mut value_holds_padded as *mut p6_2_zero_initialized_padding_HoldsPadded)
                as *const u8),
            (::std::mem::size_of::<p6_2_zero_initialized_padding_HoldsPadded>() as u64),
        )
    });
    let mut heap_padded: *mut p6_2_zero_initialized_padding_Padded =
        (Box::leak(Box::new(<p6_2_zero_initialized_padding_Padded>::default()))
            as *mut p6_2_zero_initialized_padding_Padded);
    (unsafe {
        check_zero_bytes_20(
            (heap_padded as *const u8),
            (::std::mem::size_of::<p6_2_zero_initialized_padding_Padded>() as u64),
        )
    });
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
    (unsafe {
        check_zero_bytes_20(
            (heap_tail_padded as *const u8),
            (::std::mem::size_of::<p6_2_zero_initialized_padding_TailPadded>() as u64),
        )
    });
    {
        let __p = heap_tail_padded;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
#[repr(C)]
#[derive(Copy, Clone, FnPtrArg, VaArg, ZeroInitializationUnsafe)]
pub union p6_3_zero_initialized_union_Number {
    pub integer: i32,
    pub bytes: [libc::c_char; 8],
}
impl Default for p6_3_zero_initialized_union_Number {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub static mut static_number_22: std::cell::LazyCell<p6_3_zero_initialized_union_Number> =
    std::cell::LazyCell::new(|| unsafe { <p6_3_zero_initialized_union_Number>::default() });
pub unsafe fn test_23() {
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut static_number_22)).integer) == (0)));
    let mut value_number: p6_3_zero_initialized_union_Number =
        <p6_3_zero_initialized_union_Number>::default();
    assert!(((value_number.integer) == (0)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p6_4_zero_initialized_array_Pair {
    pub first: i32,
    pub second: i32,
}
pub static mut static_numbers_24: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 4] });
pub static mut static_matrix_25: std::cell::LazyCell<[[i32; 3]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 3]; 2] });
pub static mut static_pairs_26: std::cell::LazyCell<[p6_4_zero_initialized_array_Pair; 2]> =
    std::cell::LazyCell::new(|| unsafe { [<p6_4_zero_initialized_array_Pair>::default(); 2] });
pub unsafe fn test_27() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut static_numbers_24))
                        [(i) as usize])
                        == (0))
                );
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (3)) {
                        'for_body: {
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut static_matrix_25
                                ))[(i) as usize][(j) as usize])
                                    == (0))
                            );
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut static_pairs_26))
                        [(i) as usize]
                        .first)
                        == (0))
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut static_pairs_26))
                        [(i) as usize]
                        .second)
                        == (0))
                );
            }
            i.prefix_inc();
        }
    }
    let mut heap_numbers: *mut i32 =
        Box::leak((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                assert!(((*heap_numbers.offset((i) as isize)) == (0)));
            }
            i.prefix_inc();
        }
    }
    {
        let __p = heap_numbers;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe)]
pub struct p9_1_2_zero_then_default_initialized_WithDefaultMember {
    pub zeroed: i32,
    pub five: i32,
}
impl Default for p9_1_2_zero_then_default_initialized_WithDefaultMember {
    fn default() -> Self {
        unsafe {
            p9_1_2_zero_then_default_initialized_WithDefaultMember {
                zeroed: 0_i32,
                five: 5,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe)]
pub struct p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    pub untouched: i32,
}
impl p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    pub unsafe fn new(&mut self) {
        (self as *mut Self)
            .write(p9_1_2_zero_then_default_initialized_LeavesMemberAlone { untouched: 0_i32 });
    }
}
impl Default for p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p9_1_2_zero_then_default_initialized_LeavesMemberAlone =
                    <p9_1_2_zero_then_default_initialized_LeavesMemberAlone>::zero_init();
                p9_1_2_zero_then_default_initialized_LeavesMemberAlone::new(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone {
    pub number: i32,
    pub member: p9_1_2_zero_then_default_initialized_LeavesMemberAlone,
}
pub unsafe fn test_28() {
    let mut value: p9_1_2_zero_then_default_initialized_WithDefaultMember =
        <p9_1_2_zero_then_default_initialized_WithDefaultMember>::default();
    assert!(((value.zeroed) == (0)));
    assert!(((value.five) == (5)));
    let mut heap: *mut p9_1_2_zero_then_default_initialized_WithDefaultMember = (Box::leak(
        Box::new(<p9_1_2_zero_then_default_initialized_WithDefaultMember>::default()),
    )
        as *mut p9_1_2_zero_then_default_initialized_WithDefaultMember);
    assert!((((*heap).zeroed) == (0)));
    assert!((((*heap).five) == (5)));
    {
        let __p = heap;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut holder: p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone =
        <p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone>::default();
    assert!(((holder.number) == (0)));
    assert!(((holder.member.untouched) == (0)));
    let mut heap_holder: *mut p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone =
        (Box::leak(Box::new(
            <p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone>::default(),
        )) as *mut p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone);
    assert!((((*heap_holder).number) == (0)));
    assert!((((*heap_holder).member.untouched) == (0)));
    {
        let __p = heap_holder;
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
    (unsafe { test_1() });
    (unsafe { test_12() });
    (unsafe { test_15() });
    (unsafe { test_21() });
    (unsafe { test_23() });
    (unsafe { test_27() });
    (unsafe { test_28() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const static_pm_0);
    std::cell::LazyCell::force(&*&raw const static_int_2);
    std::cell::LazyCell::force(&*&raw const static_double_3);
    std::cell::LazyCell::force(&*&raw const static_bool_4);
    std::cell::LazyCell::force(&*&raw const static_char_5);
    std::cell::LazyCell::force(&*&raw const static_pointer_6);
    std::cell::LazyCell::force(&*&raw const static_enum_7);
    std::cell::LazyCell::force(&*&raw const static_function_pointer_8);
    std::cell::LazyCell::force(&*&raw const thread_local_long_9);
    std::cell::LazyCell::force(&*&raw const static_outer_13);
    std::cell::LazyCell::force(&*&raw const static_padded_16);
    std::cell::LazyCell::force(&*&raw const static_tail_padded_17);
    std::cell::LazyCell::force(&*&raw const static_holds_padded_18);
    std::cell::LazyCell::force(&*&raw const static_padded_array_19);
    std::cell::LazyCell::force(&*&raw const static_number_22);
    std::cell::LazyCell::force(&*&raw const static_numbers_24);
    std::cell::LazyCell::force(&*&raw const static_matrix_25);
    std::cell::LazyCell::force(&*&raw const static_pairs_26);
}
