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
pub struct p6_1_zero_initialized_pointer_to_member_HasTwoInts {
    pub first: i32,
    pub second: i32,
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
pub struct p6_2_zero_initialized_class_Inner {
    pub number: i32,
    pub real: f64,
    pub pointer: *mut i32,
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
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union p6_3_zero_initialized_union_Number {
    pub integer: i32,
    pub bytes: [libc::c_char; 8],
}
impl Default for p6_3_zero_initialized_union_Number {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub static mut static_number_16: std::cell::LazyCell<p6_3_zero_initialized_union_Number> =
    std::cell::LazyCell::new(|| unsafe { <p6_3_zero_initialized_union_Number>::default() });
pub unsafe fn test_17() {
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut static_number_16)).integer) == (0)));
    let mut value_number: p6_3_zero_initialized_union_Number =
        <p6_3_zero_initialized_union_Number>::default();
    assert!(((value_number.integer) == (0)));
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
pub struct p6_4_zero_initialized_array_Pair {
    pub first: i32,
    pub second: i32,
}
pub static mut static_numbers_18: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 4] });
pub static mut static_matrix_19: std::cell::LazyCell<[[i32; 3]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 3]; 2] });
pub static mut static_pairs_20: std::cell::LazyCell<[p6_4_zero_initialized_array_Pair; 2]> =
    std::cell::LazyCell::new(|| unsafe { [<p6_4_zero_initialized_array_Pair>::default(); 2] });
pub unsafe fn test_21() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut static_numbers_18))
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
                                    &mut *&raw mut static_matrix_19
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
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut static_pairs_20))
                        [(i) as usize]
                        .first)
                        == (0))
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut static_pairs_20))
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
pub static mut constructed_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<p7_2_default_initialized_array_S >>)]
pub struct p7_2_default_initialized_array_S {
    pub value: i32,
}
impl p7_2_default_initialized_array_S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(7);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_22)).prefix_inc();
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<Const<p7_2_default_initialized_array_S>>,
    ) {
        let other = (other.as_ptr() as *const p7_2_default_initialized_array_S);
        (&raw mut (*this).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_22)).prefix_inc();
    }
}
impl Default for p7_2_default_initialized_array_S {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p7_2_default_initialized_array_S =
                    ZeroInitializationUnsafe::zero_init();
                p7_2_default_initialized_array_S::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p7_2_default_initialized_array_WithArray {
    pub items: [p7_2_default_initialized_array_S; 2],
}
impl p7_2_default_initialized_array_WithArray {
    pub unsafe fn constructor_1(this: *mut Self) {
        for __tmp_0 in 0..2 {
            p7_2_default_initialized_array_S::constructor_1(
                &raw mut (*&raw mut (*this).items)[__tmp_0],
            );
        }
    }
}
pub unsafe fn test_23() {
    let mut items: [p7_2_default_initialized_array_S; 3] = ZeroInitializationUnsafe::zero_init();
    for __tmp_1 in 0..3 {
        p7_2_default_initialized_array_S::constructor_1(&raw mut (*&raw mut items)[__tmp_1]);
    }
    assert!(((items[(0) as usize].value) == (7)));
    assert!(((items[(2) as usize].value) == (7)));
    let mut grid: [[p7_2_default_initialized_array_S; 3]; 2] =
        ZeroInitializationUnsafe::zero_init();
    for __tmp_2 in 0..2 {
        for __tmp_3 in 0..3 {
            p7_2_default_initialized_array_S::constructor_1(
                &raw mut (*&raw mut (*&raw mut grid)[__tmp_2])[__tmp_3],
            );
        }
    }
    assert!(((grid[(0) as usize][(0) as usize].value) == (7)));
    assert!(((grid[(1) as usize][(2) as usize].value) == (7)));
    object_unsafe!(
        holder,
        p7_2_default_initialized_array_WithArray::constructor_1()
    );
    assert!(((holder.items[(1) as usize].value) == (7)));
    let mut allocated: *mut p7_2_default_initialized_array_S = Box::leak(
        (0..2_usize)
            .map(|_| <p7_2_default_initialized_array_S>::default())
            .collect::<Box<[p7_2_default_initialized_array_S]>>(),
    )
    .as_mut_ptr();
    assert!((((*allocated.offset((1) as isize)).value) == (7)));
    {
        let __p = allocated;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<p7_2_default_initialized_array_S>(),
            )))
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_22)) == (13)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p9_1_2_zero_then_default_initialized_WithDefaultMember {
    pub zeroed: i32,
    pub five: i32,
}
impl p9_1_2_zero_then_default_initialized_WithDefaultMember {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).zeroed).write(0_i32);
        (&raw mut (*this).five).write(5);
    }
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    pub untouched: i32,
}
impl p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).untouched).write(0_i32);
    }
}
impl Default for p9_1_2_zero_then_default_initialized_LeavesMemberAlone {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p9_1_2_zero_then_default_initialized_LeavesMemberAlone =
                    ZeroInitializationUnsafe::zero_init();
                p9_1_2_zero_then_default_initialized_LeavesMemberAlone::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone {
    pub number: i32,
    pub member: p9_1_2_zero_then_default_initialized_LeavesMemberAlone,
}
impl p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).number).write(0_i32);
        p9_1_2_zero_then_default_initialized_LeavesMemberAlone::constructor_1(
            &raw mut (*this).member,
        );
    }
}
pub unsafe fn test_24() {
    object_unsafe!(
        value,
        p9_1_2_zero_then_default_initialized_WithDefaultMember::constructor_1()
    );
    assert!(((value.zeroed) == (0)));
    assert!(((value.five) == (5)));
    let mut heap: *mut p9_1_2_zero_then_default_initialized_WithDefaultMember = {
        let __p: *mut p9_1_2_zero_then_default_initialized_WithDefaultMember = Box::leak(Box::new(
            <p9_1_2_zero_then_default_initialized_WithDefaultMember>::zero_init(),
        ));
        p9_1_2_zero_then_default_initialized_WithDefaultMember::constructor_1(__p);
        __p
    };
    assert!((((*heap).zeroed) == (0)));
    assert!((((*heap).five) == (5)));
    {
        let __p = heap;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    object_unsafe!(
        holder,
        p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone::constructor_1()
    );
    assert!(((holder.number) == (0)));
    assert!(((holder.member.untouched) == (0)));
    let mut heap_holder: *mut p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone = {
        let __p: *mut p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone = Box::leak(
            Box::new(<p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone>::zero_init()),
        );
        p9_1_2_zero_then_default_initialized_HoldsLeavesMemberAlone::constructor_1(__p);
        __p
    };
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
    (unsafe { test_17() });
    (unsafe { test_21() });
    (unsafe { test_23() });
    (unsafe { test_24() });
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
    std::cell::LazyCell::force(&*&raw const static_number_16);
    std::cell::LazyCell::force(&*&raw const static_numbers_18);
    std::cell::LazyCell::force(&*&raw const static_matrix_19);
    std::cell::LazyCell::force(&*&raw const static_pairs_20);
    std::cell::LazyCell::force(&*&raw const constructed_22);
}
