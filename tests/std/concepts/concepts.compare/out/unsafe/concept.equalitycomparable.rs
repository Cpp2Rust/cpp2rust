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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_3_not_equal_Meters {
    pub value: i32,
}
impl p1_3_not_equal_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const p1_3_not_equal_Meters) -> bool {
        return (((*this).value) == ((*other).value));
    }
    pub unsafe fn operator_ne(this: *const Self, other: *const p1_3_not_equal_Meters) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut not_equal_calls_0)).prefix_inc();
        return (((*this).value) != ((*other).value));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_3_not_equal_Meters {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
        __rhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_3_not_equal_Meters);
        let __rhs = (__rhs.as_ptr() as *const p1_3_not_equal_Meters);
        __return.write((unsafe { p1_3_not_equal_Meters::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
        __rhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_3_not_equal_Meters);
        let __rhs = (__rhs.as_ptr() as *const p1_3_not_equal_Meters);
        return (unsafe { p1_3_not_equal_Meters::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_3_not_equal_Meters {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
        __rhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_3_not_equal_Meters);
        let __rhs = (__rhs.as_ptr() as *const p1_3_not_equal_Meters);
        __return.write((unsafe { p1_3_not_equal_Meters::operator_ne(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
        __rhs: LvalueRefUnsafe<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_3_not_equal_Meters);
        let __rhs = (__rhs.as_ptr() as *const p1_3_not_equal_Meters);
        return (unsafe { p1_3_not_equal_Meters::operator_ne(&raw const (*__lhs), __rhs) });
    }
}
pub unsafe fn test_1() {
    let mut three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut also_three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut four: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 4 };
    assert!((unsafe { p1_3_not_equal_Meters::operator_eq(&raw const three, &also_three,) }));
    assert!(!(unsafe { p1_3_not_equal_Meters::operator_ne(&raw const three, &also_three,) }));
    assert!((unsafe { p1_3_not_equal_Meters::operator_ne(&raw const three, &four,) }));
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_2_reversed_operands_Meters {
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
impl Cpp17EqualityComparableUnsafe<i32> for p1_2_reversed_operands_Meters {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return.write(
            (unsafe { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return (unsafe { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl Cpp17EqualityComparableUnsafe<p1_2_reversed_operands_Meters> for i32 {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        __return.write(
            (unsafe { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__rhs), __lhs) }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        return (unsafe { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__rhs), __lhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe<i32> for p1_2_reversed_operands_Meters {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return.write(
            !(unsafe { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return !(unsafe {
            p1_2_reversed_operands_Meters::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe<p1_2_reversed_operands_Meters> for i32 {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        __return.write(
            !(unsafe { p1_2_reversed_operands_Meters::operator_eq(&raw const (*__rhs), __lhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_2_reversed_operands_Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_2_reversed_operands_Meters);
        return !(unsafe {
            p1_2_reversed_operands_Meters::operator_eq(&raw const (*__rhs), __lhs)
        });
    }
}
pub unsafe fn test_2() {
    let mut three: p1_2_reversed_operands_Meters = p1_2_reversed_operands_Meters { value: 3 };
    assert!(
        (unsafe {
            let mut _other: i32 = 3;
            p1_2_reversed_operands_Meters::operator_eq(&raw const three, &mut _other)
        })
    );
    assert!(
        (unsafe {
            let mut _other: i32 = 3;
            p1_2_reversed_operands_Meters::operator_eq(&raw const three, &mut _other)
        })
    );
    assert!(
        !(unsafe {
            let mut _other: i32 = 4;
            p1_2_reversed_operands_Meters::operator_eq(&raw const three, &mut _other)
        })
    );
    assert!(
        !(unsafe {
            let mut _other: i32 = 4;
            p1_2_reversed_operands_Meters::operator_eq(&raw const three, &mut _other)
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_different_types_Meters {
    pub value: i32,
}
impl p1_different_types_Meters {
    pub unsafe fn operator_eq(this: *const Self, other: *const i32) -> bool {
        return (((*this).value) == (*other));
    }
}
impl Cpp17EqualityComparableUnsafe<i32> for p1_different_types_Meters {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_different_types_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return
            .write((unsafe { p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_different_types_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return (unsafe { p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl Cpp17EqualityComparableUnsafe<p1_different_types_Meters> for i32 {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_different_types_Meters);
        __return
            .write((unsafe { p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_different_types_Meters);
        return (unsafe { p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe<i32> for p1_different_types_Meters {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_different_types_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return.write(
            !(unsafe { p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_different_types_Meters);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return !(unsafe { p1_different_types_Meters::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe<p1_different_types_Meters> for i32 {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_different_types_Meters);
        __return.write(
            !(unsafe { p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<p1_different_types_Meters>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const p1_different_types_Meters);
        return !(unsafe { p1_different_types_Meters::operator_eq(&raw const (*__rhs), __lhs) });
    }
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
        while <UnsafeRandomAccessIterator<p1_different_types_Meters >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters > >>::bind(&__tmp_1 ), ) && !<p1_different_types_Meters  as Cpp17EqualityComparableUnsafe<i32 >>::is_equal( LvalueRefUnsafe::<Const<p1_different_types_Meters >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<i32 >>::bind(&2 ), ) { __it.iter_inc(); }
        __it
    };
    assert!(WeaklyEqualityComparableWithUnsafe::is_not_equal(
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters>>>::bind(
            &found
        ),
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters>>>::bind(
            &lengths.end()
        ),
    ));
    assert!((((*found.iter_deref()).value) == (2)));
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters>>>::bind(&{
            let mut __tmp_2 = { lengths.begin() };
            let mut __tmp_3 = { lengths.end() };
            let mut __it = (__tmp_2).clone();
            while <UnsafeRandomAccessIterator<p1_different_types_Meters >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters > >>::bind(&__tmp_3 ), ) && !<p1_different_types_Meters  as Cpp17EqualityComparableUnsafe<i32 >>::is_equal( LvalueRefUnsafe::<Const<p1_different_types_Meters >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<i32 >>::bind(&7 ), ) { __it.iter_inc(); }
            __it
        }),
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<p1_different_types_Meters>>>::bind(
            &lengths.end()
        ),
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const not_equal_calls_0);
}
