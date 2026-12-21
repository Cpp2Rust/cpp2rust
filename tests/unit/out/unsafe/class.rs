#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
impl Pair {
    pub unsafe fn NOP(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Pair);
    }
    pub unsafe fn GetFirst(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const Pair);
        return (*this).first;
    }
    pub unsafe fn GetSecond(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const Pair);
        return (*this).second;
    }
    pub unsafe fn Set(self: LvalueRef<Self>, field: LvalueRef<i32>, mut new_val: i32) -> i32 {
        let this = (self.as_ptr() as *mut Pair);
        let field = (field.as_ptr() as *mut i32);
        this.bind_lvalue().NOP();
        let mut old_val: i32 = (*field);
        (*field) = new_val;
        return old_val;
    }
    pub unsafe fn SetFirst(self: LvalueRef<Self>, mut new_first: i32) -> i32 {
        let this = (self.as_ptr() as *mut Pair);
        return (((this).cast_const().bind_lvalue_const().GetFirst())
            + ({
                let _field: *mut i32 = &mut (*this).first;
                this.bind_lvalue().Set(LvalueRef::bind(_field), new_first)
            }));
    }
    pub unsafe fn SetSecond(self: LvalueRef<Self>, mut new_second: i32) -> i32 {
        let this = (self.as_ptr() as *mut Pair);
        return (((this).cast_const().bind_lvalue_const().GetSecond())
            + ({
                let _field: *mut i32 = &mut (*this).second;
                this.bind_lvalue().Set(LvalueRef::bind(_field), new_second)
            }));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Route {
    pub path: Pair,
    pub cost: f64,
}
impl Route {
    pub unsafe fn SetCost(self: LvalueRef<Self>, mut new_cost: f64) -> f64 {
        let this = (self.as_ptr() as *mut Route);
        let mut old_cost: f64 = (*this).cost;
        (*this).cost = new_cost;
        return old_cost;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub v: i32,
    pub calls: i32,
}
impl Counter {
    pub unsafe fn Get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const Counter);
        (*(&raw const (*this).calls).cast_mut()).prefix_inc();
        return (*this).v;
    }
    pub unsafe fn operator_eq(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<Counter>>) -> bool {
        let this = (self.as_ptr() as *const Counter);
        let o = (o.as_ptr() as *const Counter);
        (*(&raw const (*this).calls).cast_mut()).prefix_inc();
        return (((*this).v) == ((*o).v));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tally {
    pub calls: i32,
}
impl Tally {
    pub unsafe fn SameNameBetweenConstAndNonConst_1(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut Tally);
        (*this).calls += 1;
        return 1;
    }
    pub unsafe fn SameNameBetweenConstAndNonConst_2(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const Tally);
        (*(&raw const (*this).calls).cast_mut()) += 10;
        return 2;
    }
}
pub unsafe fn RandomRoute_0(route: LvalueRef<Route>) -> i32 {
    let route = (route.as_ptr() as *mut Route);
    if ((((*route).path.first) % (2)) != 0) {
        return ({
            let _new_first: i32 = (&raw mut (*route).path).bind_lvalue().SetSecond(10);
            (&raw mut (*route).path).bind_lvalue().SetFirst(_new_first)
        });
    } else {
        return ({
            let _new_second: i32 = (&raw mut (*route).path).bind_lvalue().SetFirst(-10_i32);
            (&raw mut (*route).path)
                .bind_lvalue()
                .SetSecond(_new_second)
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
    let mut old_cost: f64 = (&raw mut route1)
        .bind_lvalue()
        .SetCost((&raw mut route2).bind_lvalue().SetCost(15_f64));
    assert!(
        (((((RandomRoute_0(LvalueRef::bind(&mut route1),))
            + (RandomRoute_0(LvalueRef::bind(&mut route2),))) as f64)
            + (old_cost))
            == (9_f64))
    );
    let mut c1: Counter = Counter { v: 3, calls: 0 };
    let c2: Counter = Counter { v: 3, calls: 0 };
    let mut pc: *const Counter = (&mut c1 as *mut Counter).cast_const();
    assert!((((&raw const c1).bind_lvalue_const().Get()) == (3)));
    assert!((((&raw const c2).bind_lvalue_const().Get()) == (3)));
    assert!((((&raw const (*pc)).bind_lvalue_const().Get()) == (3)));
    assert!(
        ((&raw const c1)
            .bind_lvalue_const()
            .operator_eq(LvalueRef::bind(&c2),))
    );
    assert!(
        ((&raw const c2)
            .bind_lvalue_const()
            .operator_eq(LvalueRef::bind(&c1),))
    );
    assert!(((c1.calls) == (3)));
    assert!(((c2.calls) == (2)));
    let mut t: Tally = Tally { calls: 0 };
    let ct: Tally = Tally { calls: 0 };
    let rt: *const Tally = &t;
    assert!(
        (((&raw mut t)
            .bind_lvalue()
            .SameNameBetweenConstAndNonConst_1())
            == (1))
    );
    assert!(
        (((&raw const ct)
            .bind_lvalue_const()
            .SameNameBetweenConstAndNonConst_2())
            == (2))
    );
    assert!(
        (((&raw const (*rt))
            .bind_lvalue_const()
            .SameNameBetweenConstAndNonConst_2())
            == (2))
    );
    assert!(((t.calls) == (11)));
    assert!(((ct.calls) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
