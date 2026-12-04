extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut default_constructions_0: std::cell::LazyCell<i32> =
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
pub struct Key {
    pub order: i32,
    pub identity: i32,
}
impl Cpp17EqualityComparableUnsafe for Key {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Key>>,
        __rhs: LvalueRefUnsafe<Const<Key>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Key);
        let __rhs = (__rhs.as_ptr() as *const Key);
        __return.write(
            (unsafe {
                let _a: *const Key = __lhs;
                operator_eq_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Key>>,
        __rhs: LvalueRefUnsafe<Const<Key>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Key);
        let __rhs = (__rhs.as_ptr() as *const Key);
        return (unsafe {
            let _a: *const Key = __lhs;
            operator_eq_1(_a, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for Key {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Key>>,
        __rhs: LvalueRefUnsafe<Const<Key>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Key);
        let __rhs = (__rhs.as_ptr() as *const Key);
        __return.write(
            (unsafe {
                let _a: *const Key = __lhs;
                operator_lt_2(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Key>>,
        __rhs: LvalueRefUnsafe<Const<Key>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Key);
        let __rhs = (__rhs.as_ptr() as *const Key);
        return (unsafe {
            let _a: *const Key = __lhs;
            operator_lt_2(_a, __rhs)
        });
    }
}
pub unsafe fn operator_lt_2(a: *const Key, b: *const Key) -> bool {
    return (((*a).order) < ((*b).order));
}
pub unsafe fn operator_eq_1(a: *const Key, b: *const Key) -> bool {
    return (((*a).identity) == ((*b).identity));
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
pub struct Mapped {
    pub value: i32,
}
impl Mapped {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)).prefix_inc();
    }
}
impl Default for Mapped {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Mapped = ZeroInitializationUnsafe::zero_init();
                Mapped::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = true;
    let distinct_a: Key = Key {
        order: 1,
        identity: 7,
    };
    let distinct_b: Key = Key {
        order: 2,
        identity: 7,
    };
    ok = ((ok as i32)
        & ((unsafe {
            let _a: *const Key = &distinct_a;
            operator_eq_1(_a, &distinct_b)
        }) as i32))
        != 0;
    let mut distinct: UnsafeMap<Key, (Key, Mapped)> = UnsafeMap::new();
    let a: *mut Mapped = &mut (*distinct.subscript(&distinct_a, || <Mapped>::default()));
    (*a).value = 11;
    let mut a_it: UnsafeBidirectionalIterator<(Key, Mapped)> = distinct.find(&distinct_a);
    let mut a_value: *mut Mapped = (&mut (*a_it.iter_deref()).1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (1))
            as i32))
        != 0;
    let b: *mut Mapped = &mut (*distinct.subscript(&distinct_b, || <Mapped>::default()));
    (*b).value = 22;
    let mut b_it: UnsafeBidirectionalIterator<(Key, Mapped)> = distinct.find(&distinct_b);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (2))
            as i32))
        != 0;
    ok = ((ok as i32) & (((distinct.len()) == (2_usize)) as i32)) != 0;
    ok = ((ok as i32) & (((a) != (b)) as i32)) != 0;
    ok = ((ok as i32) & (((((*a).value) == (11)) && (((*b).value) == (22))) as i32)) != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparableUnsafe::is_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(&a_it),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                &distinct.find(&distinct_a),
            ),
        )) as i32))
        != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparableUnsafe::is_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(&b_it),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                &distinct.find(&distinct_b),
            ),
        )) as i32))
        != 0;
    ok = ((ok as i32)
        & ((WeaklyEqualityComparableWithUnsafe::is_not_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(&b_it),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                &distinct.end(),
            ),
        )) as i32))
        != 0;
    ok = ((ok as i32) & (((&mut (*a_it.iter_deref()).1 as *mut Mapped) == (a_value)) as i32)) != 0;
    ok = ((ok as i32) & ((((*a_it.iter_deref()).1.value) == (11)) as i32)) != 0;
    ok = ((ok as i32)
        & ((unsafe {
            let _a: *const Key = &distinct_a;
            operator_eq_1(_a, &distinct_b)
        }) as i32))
        != 0;
    let mut distinct_count: usize = 0_usize;
    'loop_: for entry in IterRange::new(distinct.begin(), distinct.end()) {
        let entry: *const (Key, Mapped) = &(*entry.iter_deref());
        if ((distinct_count) == (0_usize)) {
            ok = ((ok as i32)
                & (((((*entry).0.order) == (1)) && (((*entry).1.value) == (11))) as i32))
                != 0;
        } else if ((distinct_count) == (1_usize)) {
            ok = ((ok as i32)
                & (((((*entry).0.order) == (2)) && (((*entry).1.value) == (22))) as i32))
                != 0;
        }
        distinct_count.prefix_inc();
    }
    ok = ((ok as i32) & (((distinct_count) == (2_usize)) as i32)) != 0;
    let equivalent_a: Key = Key {
        order: 3,
        identity: 8,
    };
    let equivalent_b: Key = Key {
        order: 3,
        identity: 9,
    };
    ok = ((ok as i32)
        & (!(unsafe {
            let _a: *const Key = &equivalent_a;
            operator_eq_1(_a, &equivalent_b)
        }) as i32))
        != 0;
    let mut equivalent: UnsafeMap<Key, (Key, Mapped)> = UnsafeMap::new();
    let before_equivalent: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0));
    let first: *mut Mapped = &mut (*equivalent.subscript(&equivalent_a, || <Mapped>::default()));
    (*first).value = 31;
    let mut first_it: UnsafeBidirectionalIterator<(Key, Mapped)> = equivalent.find(&equivalent_a);
    let mut first_value: *mut Mapped = (&mut (*first_it.iter_deref()).1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (1))) as i32))
        != 0;
    let second: *mut Mapped = &mut (*equivalent.subscript(&equivalent_b, || <Mapped>::default()));
    let reused: bool = ((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
        == ((before_equivalent) + (1)));
    ok = ((ok as i32) & (reused as i32)) != 0;
    ok = ((ok as i32) & (((equivalent.len()) == (1_usize)) as i32)) != 0;
    if reused {
        ok = ((ok as i32)
            & ((WeaklyEqualityComparableWithUnsafe::is_not_equal(
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &first_it,
                ),
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &equivalent.end(),
                ),
            )) as i32))
            != 0;
        ok = ((ok as i32) & (((first) == (second)) as i32)) != 0;
        ok = ((ok as i32)
            & ((Cpp17EqualityComparableUnsafe::is_equal(
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &first_it,
                ),
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &equivalent.find(&equivalent_a),
                ),
            )) as i32))
            != 0;
        ok = ((ok as i32)
            & ((Cpp17EqualityComparableUnsafe::is_equal(
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &first_it,
                ),
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &equivalent.find(&equivalent_b),
                ),
            )) as i32))
            != 0;
        ok = ((ok as i32)
            & (((&mut (*first_it.iter_deref()).1 as *mut Mapped) == (first_value)) as i32))
            != 0;
        ok = ((ok as i32)
            & (((((*first_it.iter_deref()).1.value) == (31)) && (((*second).value) == (31)))
                as i32))
            != 0;
        let mut equivalent_count: usize = 0_usize;
        'loop_: for entry in IterRange::new(equivalent.begin(), equivalent.end()) {
            let entry: *const (Key, Mapped) = &(*entry.iter_deref());
            ok = ((ok as i32)
                & (((((*entry).0.order) == (3)) && (((*entry).1.value) == (31))) as i32))
                != 0;
            equivalent_count.prefix_inc();
        }
        ok = ((ok as i32) & (((equivalent_count) == (1_usize)) as i32)) != 0;
    }
    ok = ((ok as i32)
        & (!(unsafe {
            let _a: *const Key = &equivalent_a;
            operator_eq_1(_a, &equivalent_b)
        }) as i32))
        != 0;
    let later_key: Key = Key {
        order: 4,
        identity: 10,
    };
    let later: *mut Mapped = &mut (*equivalent.subscript(&later_key, || <Mapped>::default()));
    (*later).value = 41;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (2))) as i32))
        != 0;
    ok = ((ok as i32) & (((equivalent.len()) == (2_usize)) as i32)) != 0;
    if reused {
        ok = ((ok as i32)
            & ((Cpp17EqualityComparableUnsafe::is_equal(
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &first_it,
                ),
                LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                    &equivalent.find(&equivalent_a),
                ),
            )) as i32))
            != 0;
        ok = ((ok as i32)
            & (((&mut (*first_it.iter_deref()).1 as *mut Mapped) == (first_value)) as i32))
            != 0;
        ok = ((ok as i32) & ((((*first_it.iter_deref()).1.value) == (31)) as i32)) != 0;
    }
    let matching_a: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_b: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_c: Key = Key {
        order: 6,
        identity: 6,
    };
    let before_matching: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0));
    let mut matching: UnsafeMap<Key, (Key, Mapped)> = UnsafeMap::new();
    let matched: *mut Mapped = &mut (*matching.subscript(&matching_a, || <Mapped>::default()));
    (*matched).value = 51;
    let mut matched_it: UnsafeBidirectionalIterator<(Key, Mapped)> = matching.find(&matching_a);
    let mut matched_value: *mut Mapped = (&mut (*matched_it.iter_deref()).1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    let matched_again: *mut Mapped =
        &mut (*matching.subscript(&matching_b, || <Mapped>::default()));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    ok = ((ok as i32) & (((matching.len()) == (1_usize)) as i32)) != 0;
    ok = ((ok as i32) & (((matched) == (matched_again)) as i32)) != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparableUnsafe::is_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(&matched_it),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                &matching.find(&matching_b),
            ),
        )) as i32))
        != 0;
    ok = ((ok as i32)
        & (((&mut (*matched_it.iter_deref()).1 as *mut Mapped) == (matched_value)) as i32))
        != 0;
    ok = ((ok as i32) & ((((*matched_it.iter_deref()).1.value) == (51)) as i32)) != 0;
    let other: *mut Mapped = &mut (*matching.subscript(&matching_c, || <Mapped>::default()));
    (*other).value = 61;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (2))) as i32))
        != 0;
    ok = ((ok as i32) & (((matching.len()) == (2_usize)) as i32)) != 0;
    ok = ((ok as i32)
        & ((Cpp17EqualityComparableUnsafe::is_equal(
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(&matched_it),
            LvalueRefUnsafe::<Const<UnsafeBidirectionalIterator<(Key, Mapped)>>>::bind(
                &matching.find(&matching_a),
            ),
        )) as i32))
        != 0;
    ok = ((ok as i32)
        & (((&mut (*matched_it.iter_deref()).1 as *mut Mapped) == (matched_value)) as i32))
        != 0;
    ok = ((ok as i32) & ((((*matched_it.iter_deref()).1.value) == (51)) as i32)) != 0;
    return if ok { 0 } else { 1 };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_constructions_0);
}
