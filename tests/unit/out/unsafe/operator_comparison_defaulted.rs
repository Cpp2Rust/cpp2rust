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
pub struct Eq {
    pub a: i32,
    pub b: i32,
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
pub struct Cmp {
    pub a: i32,
    pub b: i32,
}
impl Cmp {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Cmp) -> std::cmp::Ordering {
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).a), &((*_a0).a));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).b), &((*_a0).b));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl std::cmp::Ord for Cmp {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { Cmp::operator_cmp((self as *const Self), (other as *const Self)) }
    }
}
impl std::cmp::PartialOrd for Cmp {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Cmp {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            Cmp::operator_cmp((self as *const Self), (other as *const Self))
                == std::cmp::Ordering::Equal
        }
    }
}
impl std::cmp::Eq for Cmp {}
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
pub struct Both {
    pub a: i32,
}
impl Both {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Both) -> std::cmp::Ordering {
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).a), &((*_a0).a));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl std::cmp::Ord for Both {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { Both::operator_cmp((self as *const Self), (other as *const Self)) }
    }
}
impl std::cmp::PartialOrd for Both {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Both {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
        }
    }
}
impl std::cmp::Eq for Both {}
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
pub struct OrdOnly {
    pub a: i32,
}
impl OrdOnly {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const OrdOnly) -> std::cmp::Ordering {
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).a), &((*_a0).a));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl std::cmp::Ord for OrdOnly {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { OrdOnly::operator_cmp((self as *const Self), (other as *const Self)) }
    }
}
impl std::cmp::PartialOrd for OrdOnly {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for OrdOnly {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            OrdOnly::operator_cmp((self as *const Self), (other as *const Self))
                == std::cmp::Ordering::Equal
        }
    }
}
impl std::cmp::Eq for OrdOnly {}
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
pub struct Inner {
    pub x: i32,
}
impl Inner {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Inner) -> std::cmp::Ordering {
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).x), &((*_a0).x));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl std::cmp::Ord for Inner {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { Inner::operator_cmp((self as *const Self), (other as *const Self)) }
    }
}
impl std::cmp::PartialOrd for Inner {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Inner {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            Inner::operator_cmp((self as *const Self), (other as *const Self))
                == std::cmp::Ordering::Equal
        }
    }
}
impl std::cmp::Eq for Inner {}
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
pub struct Outer {
    pub i: Inner,
    pub y: i32,
}
impl Outer {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Outer) -> std::cmp::Ordering {
        {
            let mut cmp: std::cmp::Ordering = (unsafe {
                let _arg0: *const Inner = &(*_a0).i;
                Inner::operator_cmp(&raw const (*this).i, _arg0)
            });
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).y), &((*_a0).y));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl std::cmp::Ord for Outer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { Outer::operator_cmp((self as *const Self), (other as *const Self)) }
    }
}
impl std::cmp::PartialOrd for Outer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Outer {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            Outer::operator_cmp((self as *const Self), (other as *const Self))
                == std::cmp::Ordering::Equal
        }
    }
}
impl std::cmp::Eq for Outer {}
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
pub struct Secondary {
    pub a: i32,
}
impl Secondary {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Secondary) -> std::cmp::Ordering {
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).a), &((*_a0).a));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_lt(this: *const Self, _a0: *const Secondary) -> bool {
        return (unsafe { Secondary::operator_cmp(&raw const (*this), _a0) })
            == std::cmp::Ordering::Less;
    }
    pub unsafe fn operator_ge(this: *const Self, _a0: *const Secondary) -> bool {
        return (unsafe { Secondary::operator_cmp(&raw const (*this), _a0) })
            != std::cmp::Ordering::Less;
    }
}
impl std::cmp::Ord for Secondary {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { Secondary::operator_cmp((self as *const Self), (other as *const Self)) }
    }
}
impl std::cmp::PartialOrd for Secondary {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Secondary {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
        }
    }
}
impl std::cmp::Eq for Secondary {}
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
pub struct PtrMember {
    pub p: *mut i32,
}
impl PtrMember {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const PtrMember) -> std::cmp::Ordering {
        {
            let mut cmp: std::cmp::Ordering = std::cmp::Ord::cmp(&((*this).p), &((*_a0).p));
            if !(cmp == std::cmp::Ordering::Equal) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl std::cmp::Ord for PtrMember {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { PtrMember::operator_cmp((self as *const Self), (other as *const Self)) }
    }
}
impl std::cmp::PartialOrd for PtrMember {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for PtrMember {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            PtrMember::operator_cmp((self as *const Self), (other as *const Self))
                == std::cmp::Ordering::Equal
        }
    }
}
impl std::cmp::Eq for PtrMember {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut e1: Eq = Eq { a: 1, b: 2 };
    let mut e2: Eq = Eq { a: 1, b: 2 };
    let mut e3: Eq = Eq { a: 1, b: 3 };
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const e1, &e2,) }));
    assert!(!(unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const e1, &e3,) }));
    let mut c1: Cmp = Cmp { a: 1, b: 2 };
    let mut c2: Cmp = Cmp { a: 1, b: 3 };
    let mut c3: Cmp = Cmp { a: 2, b: 0 };
    let mut c4: Cmp = Cmp { a: 1, b: 9 };
    assert!((unsafe { Cmp::operator_cmp(&raw const c1, &c2,) }) == std::cmp::Ordering::Less);
    assert!((unsafe { Cmp::operator_cmp(&raw const c3, &c4,) }) == std::cmp::Ordering::Greater);
    assert!(
        (unsafe {
            let _arg0: *const Cmp = &c1;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const c1, _arg0)
        })
    );
    assert!((unsafe { Cmp::operator_cmp(&raw const c1, &c2,) }) == libcc2rs::STRONG_ORDERING_LESS);
    let mut b1: Both = Both { a: 1 };
    let mut b2: Both = Both { a: 2 };
    assert!((unsafe { Both::operator_cmp(&raw const b1, &b2,) }) == std::cmp::Ordering::Less);
    assert!(
        (unsafe {
            let _arg0: *const Both = &b2;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const b2, _arg0)
        })
    );
    let mut o1: OrdOnly = OrdOnly { a: 1 };
    let mut o2: OrdOnly = OrdOnly { a: 2 };
    assert!((unsafe { OrdOnly::operator_cmp(&raw const o1, &o2,) }) == std::cmp::Ordering::Less);
    assert!(
        (unsafe { OrdOnly::operator_cmp(&raw const o2, &o1,) })
            == libcc2rs::STRONG_ORDERING_GREATER
    );
    let mut x1: Outer = Outer {
        i: Inner { x: 1 },
        y: 9,
    };
    let mut x2: Outer = Outer {
        i: Inner { x: 2 },
        y: 0,
    };
    let mut x3: Outer = Outer {
        i: Inner { x: 1 },
        y: 9,
    };
    assert!((unsafe { Outer::operator_cmp(&raw const x1, &x2,) }) == std::cmp::Ordering::Less);
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const x1, &x3,) }));
    assert!(
        (unsafe { Outer::operator_cmp(&raw const x2, &x1,) }) == libcc2rs::STRONG_ORDERING_GREATER
    );
    let mut s1: Secondary = Secondary { a: 1 };
    let mut s2: Secondary = Secondary { a: 2 };
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::not_equal(&raw const s1, &s2,) }));
    assert!((unsafe { Secondary::operator_lt(&raw const s1, &s2,) }));
    assert!((unsafe { Secondary::operator_ge(&raw const s2, &s1,) }));
    assert!(!(unsafe { Secondary::operator_lt(&raw const s2, &s1,) }));
    let mut arr: [i32; 2] = [0, 0];
    let mut p1: PtrMember = PtrMember {
        p: arr.as_mut_ptr(),
    };
    let mut p2: PtrMember = PtrMember {
        p: arr.as_mut_ptr().offset((1) as isize),
    };
    let mut p3: PtrMember = PtrMember {
        p: arr.as_mut_ptr(),
    };
    assert!((unsafe { PtrMember::operator_cmp(&raw const p1, &p2,) }) == std::cmp::Ordering::Less);
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const p1, &p3,) }));
    assert!(
        (unsafe { PtrMember::operator_cmp(&raw const p2, &p1,) })
            == libcc2rs::STRONG_ORDERING_GREATER
    );
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for Both {
    unsafe fn equal(this: *const Self, _a0: *const Both) -> bool {
        return (((*this).a) == ((*_a0).a));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Cmp {
    unsafe fn equal(this: *const Self, _a0: *const Cmp) -> bool {
        return (((*this).a) == ((*_a0).a)) && (((*this).b) == ((*_a0).b));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Eq {
    unsafe fn equal(this: *const Self, _a0: *const Eq) -> bool {
        return (((*this).a) == ((*_a0).a)) && (((*this).b) == ((*_a0).b));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Inner {
    unsafe fn equal(this: *const Self, _a0: *const Inner) -> bool {
        return (((*this).x) == ((*_a0).x));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Outer {
    unsafe fn equal(this: *const Self, _a0: *const Outer) -> bool {
        return (unsafe {
            let _arg0: *const Inner = &(*_a0).i;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const (*this).i, _arg0)
        }) && (((*this).y) == ((*_a0).y));
    }
}
impl WeaklyEqualityComparableWithUnsafe for PtrMember {
    unsafe fn equal(this: *const Self, _a0: *const PtrMember) -> bool {
        return (((*this).p) == ((*_a0).p));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Secondary {
    unsafe fn equal(this: *const Self, _a0: *const Secondary) -> bool {
        return (((*this).a) == ((*_a0).a));
    }
    unsafe fn not_equal(this: *const Self, _a0: *const Secondary) -> bool {
        return !(unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const (*this), _a0) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
