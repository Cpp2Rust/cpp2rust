extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut not_equal_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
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
pub struct p1_3_not_equal_Meters {
    pub value: i32,
}
impl std::cmp::PartialEq for p1_3_not_equal_Meters {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
        }
    }
}
impl std::cmp::Eq for p1_3_not_equal_Meters {}
pub unsafe fn test_1() {
    let mut three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut also_three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut four: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 4 };
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const three, &also_three,) }));
    assert!(
        !(unsafe { WeaklyEqualityComparableWithUnsafe::not_equal(&raw const three, &also_three,) })
    );
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::not_equal(&raw const three, &four,) }));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut not_equal_calls_0)) == (2)));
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
)]
pub struct p1_2_reversed_operands_Meters {
    pub value: i32,
}
pub unsafe fn test_2() {
    let mut three: p1_2_reversed_operands_Meters = p1_2_reversed_operands_Meters { value: 3 };
    assert!(
        (unsafe {
            let mut _other: i32 = 3;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const three, &mut _other)
        })
    );
    assert!(
        (unsafe {
            let mut _other: i32 = 3;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const three, &mut _other)
        })
    );
    assert!(
        !(unsafe {
            let mut _other: i32 = 4;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const three, &mut _other)
        })
    );
    assert!(
        !(unsafe {
            let mut _other: i32 = 4;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const three, &mut _other)
        })
    );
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
)]
pub struct p1_different_types_Meters {
    pub value: i32,
}
pub unsafe fn test_3() {
    let mut lengths: Vec<p1_different_types_Meters> = Vec::from([
        p1_different_types_Meters { value: 1 },
        p1_different_types_Meters { value: 2 },
        p1_different_types_Meters { value: 3 },
    ]);
    let mut found: UnsafeRandomAccessIterator<p1_different_types_Meters> = {
        let mut __tmp_0 = { lengths.begin() };
        let mut __tmp_1 = { lengths.end() };
        let mut __it = (__tmp_0).clone();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_1)
            && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &2)
        {
            __it.iter_inc();
        }
        __it
    };
    assert!(WeaklyEqualityComparableWithUnsafe::not_equal(
        &found,
        &lengths.end()
    ));
    assert!((((*found.iter_deref()).value) == (2)));
    assert!(WeaklyEqualityComparableWithUnsafe::equal(
        &{
            let mut __tmp_2 = { lengths.begin() };
            let mut __tmp_3 = { lengths.end() };
            let mut __it = (__tmp_2).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_3)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &7)
            {
                __it.iter_inc();
            }
            __it
        },
        &lengths.end()
    ));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for p1_3_not_equal_Meters {
    unsafe fn equal(this: *const Self, other: *const p1_3_not_equal_Meters) -> bool {
        return (((*this).value) == ((*other).value));
    }
    unsafe fn not_equal(this: *const Self, other: *const p1_3_not_equal_Meters) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut not_equal_calls_0)).prefix_inc();
        return (((*this).value) != ((*other).value));
    }
}
impl WeaklyEqualityComparableWithUnsafe<i32> for p1_2_reversed_operands_Meters {
    unsafe fn equal(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
impl WeaklyEqualityComparableWithUnsafe<i32> for p1_different_types_Meters {
    unsafe fn equal(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
impl WeaklyEqualityComparableWithUnsafe<p1_2_reversed_operands_Meters> for i32 {
    unsafe fn equal(lhs: *const Self, rhs: *const p1_2_reversed_operands_Meters) -> bool {
        <p1_2_reversed_operands_Meters as WeaklyEqualityComparableWithUnsafe<i32>>::equal(rhs, lhs)
    }
}
impl WeaklyEqualityComparableWithUnsafe<p1_different_types_Meters> for i32 {
    unsafe fn equal(lhs: *const Self, rhs: *const p1_different_types_Meters) -> bool {
        <p1_different_types_Meters as WeaklyEqualityComparableWithUnsafe<i32>>::equal(rhs, lhs)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const not_equal_calls_0);
}
