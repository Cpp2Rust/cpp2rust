#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl Pair {
    pub fn NOP(self: LvalueRef<Self>) {
        let this = self.as_pointer();
    }
    pub fn GetFirst(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.first);
    }
    pub fn GetSecond(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.second);
    }
    pub fn Set(self: LvalueRef<Self>, field: LvalueRef<i32>, mut new_val: i32) -> i32 {
        let this = self.as_pointer();
        let field = field.as_pointer();
        ({ this.clone().bind_lvalue().NOP() });
        let mut old_val: i32 = (field.read());
        field.write(new_val);
        return old_val;
    }
    pub fn SetFirst(self: LvalueRef<Self>, mut new_first: i32) -> i32 {
        let this = self.as_pointer();
        return (({ this.clone().bind_lvalue_const().GetFirst() })
            + ({
                this.clone()
                    .bind_lvalue()
                    .Set(LvalueRef::bind(field_ptr!(this, first)), new_first)
            }));
    }
    pub fn SetSecond(self: LvalueRef<Self>, mut new_second: i32) -> i32 {
        let this = self.as_pointer();
        return (({ this.clone().bind_lvalue_const().GetSecond() })
            + ({
                this.clone()
                    .bind_lvalue()
                    .Set(LvalueRef::bind(field_ptr!(this, second)), new_second)
            }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Route {
    #[offset(0)]
    #[byte_size(8)]
    pub path: Pair,
    #[offset(8)]
    pub cost: f64,
}
impl Route {
    pub fn SetCost(self: LvalueRef<Self>, mut new_cost: f64) -> f64 {
        let this = self.as_pointer();
        let mut old_cost: f64 = this.with(|__s| __s.cost);
        field!(this, cost).write(new_cost);
        return old_cost;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Counter {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub calls: i32,
}
impl Counter {
    pub fn Get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        field!(this, calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return this.with(|__s| __s.v);
    }
    pub fn operator_eq(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<Counter>>) -> bool {
        let this = self.as_pointer();
        let o = o.as_pointer();
        field!(this, calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Tally {
    #[offset(0)]
    pub calls: i32,
}
impl Tally {
    pub fn SameNameBetweenConstAndNonConst_1(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        {
            field!(this, calls).with_mut(|__v| *__v = *__v + 1)
        };
        return 1;
    }
    pub fn SameNameBetweenConstAndNonConst_2(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        {
            field!(this, calls).with_mut(|__v| *__v = *__v + 10)
        };
        return 2;
    }
}
pub fn RandomRoute_0(route: LvalueRef<Route>) -> i32 {
    let route = route.as_pointer();
    if ((route.with(|__s| __s.path.first) % 2) != 0) {
        return ({
            field_ptr!(route, path)
                .bind_lvalue()
                .SetFirst(({ field_ptr!(route, path).bind_lvalue().SetSecond(10) }))
        });
    } else {
        return ({
            field_ptr!(route, path)
                .bind_lvalue()
                .SetSecond(({ field_ptr!(route, path).bind_lvalue().SetFirst(-10_i32) }))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let route1: Value<Route> = Rc::new(RefCell::new(Route {
        path: Pair {
            first: 0,
            second: 1,
        },
        cost: 5_f64,
    }));
    let route2: Value<Route> = Rc::new(RefCell::new(Route {
        path: Pair {
            first: 1,
            second: 0,
        },
        cost: 10_f64,
    }));
    let mut old_cost: f64 = ({
        route1
            .as_pointer()
            .bind_lvalue()
            .SetCost(({ route2.as_pointer().bind_lvalue().SetCost(15_f64) }))
    });
    assert!(
        ((((({ RandomRoute_0(LvalueRef::bind(route1.as_pointer()),) })
            + ({ RandomRoute_0(LvalueRef::bind(route2.as_pointer()),) })) as f64)
            + old_cost)
            == 9_f64)
    );
    let c1: Value<Counter> = Rc::new(RefCell::new(Counter { v: 3, calls: 0 }));
    let c2: Value<Counter> = Rc::new(RefCell::new(Counter { v: 3, calls: 0 }));
    let mut pc: Ptr<Counter> = (c1.as_pointer());
    assert!((({ c1.as_pointer().bind_lvalue_const().Get() }) == 3));
    assert!((({ c2.as_pointer().bind_lvalue_const().Get() }) == 3));
    assert!((({ (pc).clone().bind_lvalue_const().Get() }) == 3));
    assert!(
        ({
            c1.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(c2.as_pointer()))
        })
    );
    assert!(
        ({
            c2.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(c1.as_pointer()))
        })
    );
    assert!(({ (*c1.borrow()).calls } == 3));
    assert!(({ (*c2.borrow()).calls } == 2));
    let t: Value<Tally> = Rc::new(RefCell::new(Tally { calls: 0 }));
    let ct: Value<Tally> = Rc::new(RefCell::new(Tally { calls: 0 }));
    let rt: Ptr<Tally> = t.as_pointer();
    assert!(
        (({
            t.as_pointer()
                .bind_lvalue()
                .SameNameBetweenConstAndNonConst_1()
        }) == 1)
    );
    assert!(
        (({
            ct.as_pointer()
                .bind_lvalue_const()
                .SameNameBetweenConstAndNonConst_2()
        }) == 2)
    );
    assert!(
        (({
            (rt).clone()
                .bind_lvalue_const()
                .SameNameBetweenConstAndNonConst_2()
        }) == 2)
    );
    assert!(({ (*t.borrow()).calls } == 11));
    assert!(({ (*ct.borrow()).calls } == 10));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
