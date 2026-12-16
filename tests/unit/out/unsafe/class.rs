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
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
impl Pair {
    pub unsafe fn NOP(this: LvalueRef<Pair>) {
        let this = (this.as_ptr() as *mut Pair);
    }
    pub unsafe fn GetFirst(this: LvalueRef<Const<Pair>>) -> i32 {
        let this = (this.as_ptr() as *const Pair);
        return (*this).first;
    }
    pub unsafe fn GetSecond(this: LvalueRef<Const<Pair>>) -> i32 {
        let this = (this.as_ptr() as *const Pair);
        return (*this).second;
    }
    pub unsafe fn Set(this: LvalueRef<Pair>, field: LvalueRef<i32>, mut new_val: i32) -> i32 {
        let this = (this.as_ptr() as *mut Pair);
        let field = (field.as_ptr() as *mut i32);
        Pair::NOP(LvalueRef::bind(this));
        let mut old_val: i32 = (*field);
        (*field) = new_val;
        return old_val;
    }
    pub unsafe fn SetFirst(this: LvalueRef<Pair>, mut new_first: i32) -> i32 {
        let this = (this.as_ptr() as *mut Pair);
        return ((Pair::GetFirst(LvalueRef::bind((this).cast_const())))
            + ({
                let _field: *mut i32 = &mut (*this).first;
                Pair::Set(LvalueRef::bind(this), LvalueRef::bind(_field), new_first)
            }));
    }
    pub unsafe fn SetSecond(this: LvalueRef<Pair>, mut new_second: i32) -> i32 {
        let this = (this.as_ptr() as *mut Pair);
        return ((Pair::GetSecond(LvalueRef::bind((this).cast_const())))
            + ({
                let _field: *mut i32 = &mut (*this).second;
                Pair::Set(LvalueRef::bind(this), LvalueRef::bind(_field), new_second)
            }));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Route {
    pub path: Pair,
    pub cost: f64,
}
impl Route {
    pub unsafe fn SetCost(this: LvalueRef<Route>, mut new_cost: f64) -> f64 {
        let this = (this.as_ptr() as *mut Route);
        let mut old_cost: f64 = (*this).cost;
        (*this).cost = new_cost;
        return old_cost;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub v: i32,
    pub calls: i32,
}
impl Counter {
    pub unsafe fn Get(this: LvalueRef<Const<Counter>>) -> i32 {
        let this = (this.as_ptr() as *const Counter);
        (*(&raw const (*this).calls).cast_mut()).prefix_inc();
        return (*this).v;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Counter>>,
        o: LvalueRef<Const<Counter>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Counter);
        let o = (o.as_ptr() as *const Counter);
        (*(&raw const (*this).calls).cast_mut()).prefix_inc();
        return (((*this).v) == ((*o).v));
    }
}
operators!(
    Counter,
    is_equal = |__lhs, __rhs| {
        Counter::operator_eq(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tally {
    pub calls: i32,
}
impl Tally {
    pub unsafe fn SameNameBetweenConstAndNonConst_1(this: LvalueRef<Tally>) -> i32 {
        let this = (this.as_ptr() as *mut Tally);
        (*this).calls += 1;
        return 1;
    }
    pub unsafe fn SameNameBetweenConstAndNonConst_2(this: LvalueRef<Const<Tally>>) -> i32 {
        let this = (this.as_ptr() as *const Tally);
        (*(&raw const (*this).calls).cast_mut()) += 10;
        return 2;
    }
}
pub unsafe fn RandomRoute_0(route: LvalueRef<Route>) -> i32 {
    let route = (route.as_ptr() as *mut Route);
    if ((((*route).path.first) % (2)) != 0) {
        return ({
            let _new_first: i32 = Pair::SetSecond(LvalueRef::bind(&raw mut (*route).path), 10);
            Pair::SetFirst(LvalueRef::bind(&raw mut (*route).path), _new_first)
        });
    } else {
        return ({
            let _new_second: i32 = Pair::SetFirst(LvalueRef::bind(&raw mut (*route).path), -10_i32);
            Pair::SetSecond(LvalueRef::bind(&raw mut (*route).path), _new_second)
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
    let mut old_cost: f64 = Route::SetCost(
        LvalueRef::bind(&raw mut route1),
        Route::SetCost(LvalueRef::bind(&raw mut route2), 15_f64),
    );
    assert!(
        (((((RandomRoute_0(LvalueRef::bind(&mut route1),))
            + (RandomRoute_0(LvalueRef::bind(&mut route2),))) as f64)
            + (old_cost))
            == (9_f64))
    );
    let mut c1: Counter = Counter { v: 3, calls: 0 };
    let c2: Counter = Counter { v: 3, calls: 0 };
    let mut pc: *const Counter = (&mut c1 as *mut Counter).cast_const();
    assert!(((Counter::Get(LvalueRef::bind(&raw const c1),)) == (3)));
    assert!(((Counter::Get(LvalueRef::bind(&raw const c2),)) == (3)));
    assert!(((Counter::Get(LvalueRef::bind(&raw const (*pc)),)) == (3)));
    assert!(Counter::operator_eq(
        LvalueRef::bind(&raw const c1),
        LvalueRef::bind(&c2),
    ));
    assert!(Counter::operator_eq(
        LvalueRef::bind(&raw const c2),
        LvalueRef::bind(&c1),
    ));
    assert!(((c1.calls) == (3)));
    assert!(((c2.calls) == (2)));
    let mut t: Tally = Tally { calls: 0 };
    let ct: Tally = Tally { calls: 0 };
    let rt: *const Tally = &t;
    assert!(((Tally::SameNameBetweenConstAndNonConst_1(LvalueRef::bind(&raw mut t),)) == (1)));
    assert!(((Tally::SameNameBetweenConstAndNonConst_2(LvalueRef::bind(&raw const ct),)) == (2)));
    assert!(
        ((Tally::SameNameBetweenConstAndNonConst_2(LvalueRef::bind(&raw const (*rt)),)) == (2))
    );
    assert!(((t.calls) == (11)));
    assert!(((ct.calls) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
