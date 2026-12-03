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
pub struct Lt {
    pub v: i32,
}
impl Lt {
    pub unsafe fn operator_lt(this: *const Self, o: *const Lt) -> bool {
        return (((*this).v) < ((*o).v));
    }
}
impl std::cmp::Ord for Lt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if Lt::operator_lt((self as *const Self), (other as *const Self)) {
                std::cmp::Ordering::Less
            } else if Lt::operator_lt((other as *const Self), (self as *const Self)) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for Lt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Lt {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            !(Lt::operator_lt((self as *const Self), (other as *const Self)))
                && !(Lt::operator_lt((other as *const Self), (self as *const Self)))
        }
    }
}
impl std::cmp::Eq for Lt {}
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
    pub v: i32,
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
    pub v: i32,
}
impl Cmp {
    pub unsafe fn operator_cmp(this: *const Self, o: *const Cmp) -> std::cmp::Ordering {
        return std::cmp::Ord::cmp(&((*this).v), &((*o).v));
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
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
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
pub struct Free {
    pub v: i32,
}
impl std::cmp::Ord for Free {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if operator_lt_0((self as *const Self), (other as *const Self)) {
                std::cmp::Ordering::Less
            } else if operator_lt_0((other as *const Self), (self as *const Self)) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for Free {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Free {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
        }
    }
}
impl std::cmp::Eq for Free {}
pub unsafe fn operator_lt_0(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) < ((*b).v));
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
pub struct Wrapped_int_ {
    pub v: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!(((w.v) == (2)));
    let mut lts: Vec<Lt> = Vec::from([Lt { v: 3 }, Lt { v: 1 }, Lt { v: 2 }]);
    {
        let mut __tmp_0 = { lts.begin() };
        let __n = lts.end().iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| (*__tmp_0.iter_at(__x)).cmp(&*__tmp_0.iter_at(__y)));
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_0.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_0.iter_at(__i), __v);
        }
    };
    assert!(
        (((lts[(0_usize)].v) == (1)) && ((lts[(1_usize)].v) == (2))) && ((lts[(2_usize)].v) == (3))
    );
    let mut eqs: Vec<Eq> = Vec::from([Eq { v: 1 }, Eq { v: 2 }, Eq { v: 3 }]);
    let mut two: Eq = Eq { v: 2 };
    let mut nine: Eq = Eq { v: 9 };
    assert!(
        (((*{
            let mut __tmp_1 = { eqs.begin() };
            let mut __tmp_2 = { eqs.end() };
            let mut __it = (__tmp_1).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_2)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &two)
            {
                __it.iter_inc();
            }
            __it
        }
        .iter_deref())
        .v) == (2))
    );
    assert!(WeaklyEqualityComparableWithUnsafe::equal(
        &{
            let mut __tmp_3 = { eqs.begin() };
            let mut __tmp_4 = { eqs.end() };
            let mut __it = (__tmp_3).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_4)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &nine)
            {
                __it.iter_inc();
            }
            __it
        },
        &eqs.end()
    ));
    let mut cmps: Vec<Cmp> = Vec::from([Cmp { v: 3 }, Cmp { v: 1 }, Cmp { v: 2 }]);
    {
        let mut __tmp_5 = { cmps.begin() };
        let __n = cmps.end().iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| (*__tmp_5.iter_at(__x)).cmp(&*__tmp_5.iter_at(__y)));
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_5.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_5.iter_at(__i), __v);
        }
    };
    assert!(((cmps[(0_usize)].v) == (1)) && ((cmps[(2_usize)].v) == (3)));
    let mut three: Cmp = Cmp { v: 3 };
    assert!(
        (((*{
            let mut __tmp_6 = { cmps.begin() };
            let mut __tmp_7 = { cmps.end() };
            let mut __it = (__tmp_6).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_7)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &three)
            {
                __it.iter_inc();
            }
            __it
        }
        .iter_deref())
        .v) == (3))
    );
    let mut frees: Vec<Free> = Vec::from([Free { v: 2 }, Free { v: 1 }]);
    {
        let mut __tmp_8 = { frees.begin() };
        let __n = frees.end().iter_distance(&__tmp_8);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| (*__tmp_8.iter_at(__x)).cmp(&*__tmp_8.iter_at(__y)));
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_8.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_8.iter_at(__i), __v);
        }
    };
    assert!(((frees[(0_usize)].v) == (1)));
    let mut ftwo: Free = Free { v: 2 };
    assert!(
        (((*{
            let mut __tmp_9 = { frees.begin() };
            let mut __tmp_10 = { frees.end() };
            let mut __it = (__tmp_9).clone();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_10)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &ftwo)
            {
                __it.iter_inc();
            }
            __it
        }
        .iter_deref())
        .v) == (2))
    );
    let mut m: UnsafeMap<Lt, (Lt, i32)> = UnsafeMap::new();
    {
        let mut __tmp_11: Lt;
        (*{
            __tmp_11 = Lt { v: 2 };
            &raw mut (*m.subscript_move((&mut __tmp_11), |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_12: Lt;
        (*{
            __tmp_12 = Lt { v: 1 };
            &raw mut (*m.subscript_move((&mut __tmp_12), |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 10
    };
    assert!((((*m.begin().iter_deref()).1) == (10)));
    {
        let mut __tmp_13: Lt;
        assert!(
            ((*{
                __tmp_13 = Lt { v: 2 };
                &raw mut (*m.subscript_move((&mut __tmp_13), |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (20))
        )
    };
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for Cmp {
    unsafe fn equal(this: *const Self, o: *const Cmp) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Eq {
    unsafe fn equal(this: *const Self, o: *const Eq) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Free {
    unsafe fn equal(a: *const Free, b: *const Free) -> bool {
        return (((*a).v) == ((*b).v));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
