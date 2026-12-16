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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl Pair {
    pub fn NOP(this: LvalueRef<Pair>) {
        let this = this.as_pointer();
    }
    pub fn GetFirst(this: LvalueRef<Const<Pair>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.first);
    }
    pub fn GetSecond(this: LvalueRef<Const<Pair>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.second);
    }
    pub fn Set(this: LvalueRef<Pair>, field: LvalueRef<i32>, mut new_val: i32) -> i32 {
        let this = this.as_pointer();
        let field = field.as_pointer();
        ({ Pair::NOP(LvalueRef::bind(this.clone())) });
        let mut old_val: i32 = (field.read());
        field.write(new_val);
        return old_val;
    }
    pub fn SetFirst(this: LvalueRef<Pair>, mut new_first: i32) -> i32 {
        let this = this.as_pointer();
        return (({ Pair::GetFirst(LvalueRef::bind(this.clone())) })
            + ({
                Pair::Set(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(field_ptr!(this, first)),
                    new_first,
                )
            }));
    }
    pub fn SetSecond(this: LvalueRef<Pair>, mut new_second: i32) -> i32 {
        let this = this.as_pointer();
        return (({ Pair::GetSecond(LvalueRef::bind(this.clone())) })
            + ({
                Pair::Set(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(field_ptr!(this, second)),
                    new_second,
                )
            }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
    pub fn SetCost(this: LvalueRef<Route>, mut new_cost: f64) -> f64 {
        let this = this.as_pointer();
        let mut old_cost: f64 = this.with(|__s| __s.cost);
        field!(this, cost).write(new_cost);
        return old_cost;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Counter {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub calls: i32,
}
impl Counter {
    pub fn Get(this: LvalueRef<Const<Counter>>) -> i32 {
        let this = this.as_pointer();
        field!(this, calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return this.with(|__s| __s.v);
    }
    pub fn operator_eq(this: LvalueRef<Const<Counter>>, o: LvalueRef<Const<Counter>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, calls).with_mut(|__v| {
            __v.prefix_inc();
        });
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
operators!(
    Counter,
    is_equal = |__lhs, __rhs| {
        ({
            Counter::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Tally {
    #[offset(0)]
    pub calls: i32,
}
impl Tally {
    pub fn SameNameBetweenConstAndNonConst_1(this: LvalueRef<Tally>) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, calls).with_mut(|__v| *__v = *__v + 1)
        };
        return 1;
    }
    pub fn SameNameBetweenConstAndNonConst_2(this: LvalueRef<Const<Tally>>) -> i32 {
        let this = this.as_pointer();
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
            Pair::SetFirst(
                LvalueRef::bind(field_ptr!(route, path)),
                ({ Pair::SetSecond(LvalueRef::bind(field_ptr!(route, path)), 10) }),
            )
        });
    } else {
        return ({
            Pair::SetSecond(
                LvalueRef::bind(field_ptr!(route, path)),
                ({ Pair::SetFirst(LvalueRef::bind(field_ptr!(route, path)), -10_i32) }),
            )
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
        Route::SetCost(
            LvalueRef::bind(route1.as_pointer()),
            ({ Route::SetCost(LvalueRef::bind(route2.as_pointer()), 15_f64) }),
        )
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
    assert!((({ Counter::Get(LvalueRef::bind(c1.as_pointer()),) }) == 3));
    assert!((({ Counter::Get(LvalueRef::bind(c2.as_pointer()),) }) == 3));
    assert!((({ Counter::Get(LvalueRef::bind((pc).clone()),) }) == 3));
    assert!(
        ({
            Counter::operator_eq(
                LvalueRef::bind(c1.as_pointer()),
                LvalueRef::bind(c2.as_pointer()),
            )
        })
    );
    assert!(
        ({
            Counter::operator_eq(
                LvalueRef::bind(c2.as_pointer()),
                LvalueRef::bind(c1.as_pointer()),
            )
        })
    );
    assert!(({ (*c1.borrow()).calls } == 3));
    assert!(({ (*c2.borrow()).calls } == 2));
    let t: Value<Tally> = Rc::new(RefCell::new(Tally { calls: 0 }));
    let ct: Value<Tally> = Rc::new(RefCell::new(Tally { calls: 0 }));
    let rt: Ptr<Tally> = t.as_pointer();
    assert!(
        (({ Tally::SameNameBetweenConstAndNonConst_1(LvalueRef::bind(t.as_pointer()),) }) == 1)
    );
    assert!(
        (({ Tally::SameNameBetweenConstAndNonConst_2(LvalueRef::bind(ct.as_pointer()),) }) == 2)
    );
    assert!((({ Tally::SameNameBetweenConstAndNonConst_2(LvalueRef::bind((rt).clone()),) }) == 2));
    assert!(({ (*t.borrow()).calls } == 11));
    assert!(({ (*ct.borrow()).calls } == 10));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
