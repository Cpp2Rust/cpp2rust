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
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
impl Pair {
    pub unsafe fn NOP(this: *mut Self) {}
    pub unsafe fn GetFirst(this: *const Self) -> i32 {
        return (*this).first;
    }
    pub unsafe fn GetSecond(this: *const Self) -> i32 {
        return (*this).second;
    }
    pub unsafe fn Set(this: *mut Self, field: *mut i32, mut new_val: i32) -> i32 {
        (unsafe { Pair::NOP(this) });
        let mut old_val: i32 = (*field);
        (*field) = new_val;
        return old_val;
    }
    pub unsafe fn SetFirst(this: *mut Self, mut new_first: i32) -> i32 {
        return ((unsafe { Pair::GetFirst((this).cast_const()) })
            + (unsafe {
                let _field: *mut i32 = &mut (*this).first;
                Pair::Set(this, _field, new_first)
            }));
    }
    pub unsafe fn SetSecond(this: *mut Self, mut new_second: i32) -> i32 {
        return ((unsafe { Pair::GetSecond((this).cast_const()) })
            + (unsafe {
                let _field: *mut i32 = &mut (*this).second;
                Pair::Set(this, _field, new_second)
            }));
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
pub struct Route {
    pub path: Pair,
    pub cost: f64,
}
impl Route {
    pub unsafe fn SetCost(this: *mut Self, mut new_cost: f64) -> f64 {
        let mut old_cost: f64 = (*this).cost;
        (*this).cost = new_cost;
        return old_cost;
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
pub struct Counter {
    pub v: i32,
    pub calls: i32,
}
impl Counter {
    pub unsafe fn Get(this: *const Self) -> i32 {
        (*(&raw const (*this).calls).cast_mut()).prefix_inc();
        return (*this).v;
    }
    pub unsafe fn operator_eq(this: *const Self, o: *const Counter) -> bool {
        (*(&raw const (*this).calls).cast_mut()).prefix_inc();
        return (((*this).v) == ((*o).v));
    }
}
impl Cpp17EqualityComparableUnsafe for Counter {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Counter>>,
        __rhs: LvalueRefUnsafe<Const<Counter>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Counter);
        let __rhs = (__rhs.as_ptr() as *const Counter);
        __return.write((unsafe { Counter::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Counter>>,
        __rhs: LvalueRefUnsafe<Const<Counter>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Counter);
        let __rhs = (__rhs.as_ptr() as *const Counter);
        return (unsafe { Counter::operator_eq(&raw const (*__lhs), __rhs) });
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
pub struct Tally {
    pub calls: i32,
}
impl Tally {
    pub unsafe fn SameNameBetweenConstAndNonConst_1(this: *mut Self) -> i32 {
        (*this).calls += 1;
        return 1;
    }
    pub unsafe fn SameNameBetweenConstAndNonConst_2(this: *const Self) -> i32 {
        (*(&raw const (*this).calls).cast_mut()) += 10;
        return 2;
    }
}
pub unsafe fn RandomRoute_0(route: *mut Route) -> i32 {
    if ((((*route).path.first) % (2)) != 0) {
        return (unsafe {
            let _new_first: i32 = (unsafe { Pair::SetSecond(&raw mut (*route).path, 10) });
            Pair::SetFirst(&raw mut (*route).path, _new_first)
        });
    } else {
        return (unsafe {
            let _new_second: i32 = (unsafe { Pair::SetFirst(&raw mut (*route).path, -10_i32) });
            Pair::SetSecond(&raw mut (*route).path, _new_second)
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut route1: Route = Route {
        path: Pair {
            first: 0,
            second: 1,
        },
        cost: 5_f64,
    };
    let mut route2: Route = Route {
        path: Pair {
            first: 1,
            second: 0,
        },
        cost: 10_f64,
    };
    let mut old_cost: f64 = (unsafe {
        Route::SetCost(
            &raw mut route1,
            (unsafe { Route::SetCost(&raw mut route2, 15_f64) }),
        )
    });
    assert!(
        (((((unsafe { RandomRoute_0(&mut route1,) }) + (unsafe { RandomRoute_0(&mut route2,) }))
            as f64)
            + (old_cost))
            == (9_f64))
    );
    let mut c1: Counter = Counter { v: 3, calls: 0 };
    let c2: Counter = Counter { v: 3, calls: 0 };
    let mut pc: *const Counter = (&mut c1 as *mut Counter).cast_const();
    assert!(((unsafe { Counter::Get(&raw const c1,) }) == (3)));
    assert!(((unsafe { Counter::Get(&raw const c2,) }) == (3)));
    assert!(((unsafe { Counter::Get(&raw const (*pc),) }) == (3)));
    assert!((unsafe { Counter::operator_eq(&raw const c1, &c2,) }));
    assert!((unsafe { Counter::operator_eq(&raw const c2, &c1,) }));
    assert!(((c1.calls) == (3)));
    assert!(((c2.calls) == (2)));
    let mut t: Tally = Tally { calls: 0 };
    let ct: Tally = Tally { calls: 0 };
    let rt: *const Tally = &t;
    assert!(((unsafe { Tally::SameNameBetweenConstAndNonConst_1(&raw mut t,) }) == (1)));
    assert!(((unsafe { Tally::SameNameBetweenConstAndNonConst_2(&raw const ct,) }) == (2)));
    assert!(((unsafe { Tally::SameNameBetweenConstAndNonConst_2(&raw const (*rt),) }) == (2)));
    assert!(((t.calls) == (11)));
    assert!(((ct.calls) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
