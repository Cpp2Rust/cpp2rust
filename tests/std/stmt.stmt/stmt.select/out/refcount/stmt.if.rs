extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static ctorCount_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ctorCount_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static copyCount_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(copyCount_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static dtorCount_2: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(dtorCount_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static useCount_3: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(useCount_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits, CppRecord, Memberwise, MoveConstructible, MoveAssignable, Swappable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<LifetimeTracked >>)]
#[byte_size(4)]
pub struct LifetimeTracked {
    #[offset(0)]
    pub uses: i32,
}
impl LifetimeTracked {
    pub fn reset() {
        ctorCount_0.with(|rc| {
            *rc.borrow_mut() = {
                copyCount_1.with(|rc| {
                    *rc.borrow_mut() = {
                        dtorCount_2.with(|rc| {
                            *rc.borrow_mut() = {
                                useCount_3.with(|rc| *rc.borrow_mut() = 0);
                                useCount_3.with(|rc| *rc.borrow())
                            }
                        });
                        dtorCount_2.with(|rc| *rc.borrow())
                    }
                });
                copyCount_1.with(|rc| *rc.borrow())
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, uses).write(0);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = _a0.as_pointer();
        field!(this, uses).write(0);
        (*copyCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn use_(this: Ptr<Self>) {
        field!(this, uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for LifetimeTracked {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
thread_local!(
    pub static then_runs_4: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0_i32));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(then_runs_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static else_runs_5: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0_i32));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(else_runs_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn test_6() {
    ({ LifetimeTracked::reset() });
    let mut choice: i32 = 9;
    {
        object!(guard, LifetimeTracked::constructor_1());
        let mut choice: i32 = 0;
        if (choice != 0) {
            (*then_runs_4.with(Value::clone).borrow_mut()).prefix_inc();
        } else {
            (*else_runs_5.with(Value::clone).borrow_mut()).prefix_inc();
            ({ LifetimeTracked::use_(guard.as_pointer()) });
            assert!(({ (*guard.borrow()).uses } == 1));
            assert!((choice == 0));
            assert!((dtorCount_2.with(|rc| *rc.borrow()) == 0));
        }
    }
    assert!((then_runs_4.with(|rc| *rc.borrow()) == 0));
    assert!((else_runs_5.with(|rc| *rc.borrow()) == 1));
    assert!((dtorCount_2.with(|rc| *rc.borrow()) == 1));
    {
        object!(guard, LifetimeTracked::constructor_1());
        let mut choice: i32 = 4;
        if (choice != 0) {
            (*then_runs_4.with(Value::clone).borrow_mut()).prefix_inc();
            ({ LifetimeTracked::use_(guard.as_pointer()) });
            assert!(({ (*guard.borrow()).uses } == 1));
            assert!((choice == 4));
            assert!((dtorCount_2.with(|rc| *rc.borrow()) == 1));
        }
    }
    assert!((then_runs_4.with(|rc| *rc.borrow()) == 1));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 2));
    assert!((dtorCount_2.with(|rc| *rc.borrow()) == 2));
    assert!((choice == 9));
}
pub fn pick_7() -> i32 {
    {
        return 2;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn only_then_8() -> i32 {
    let mut r: i32 = 3;
    {}
    return r;
}
pub fn test_9() {
    assert!((({ pick_7() }) == 2));
    assert!((({ only_then_8() }) == 3));
}
pub fn pick_10() -> i32 {
    {
        return 2;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn only_then_11() -> i32 {
    let mut r: i32 = 3;
    {
        r = 4;
    }
    return r;
}
pub fn test_12() {
    assert!((({ pick_10() }) == 2));
    assert!((({ only_then_11() }) == 4));
}
pub fn classify_13(mut x: i32) -> i32 {
    let r: Value<i32> = Rc::new(RefCell::new(0));
    if (x > 0) {
        (*r.borrow_mut()) = 1;
    } else {
        std::hint::cold_path();
    }
    if (x < -10_i32) {
        std::hint::cold_path();
        (*r.borrow_mut()) += 2;
    } else {
        (*r.borrow_mut()) += 3;
    }
    if (x == 5) {
        std::hint::cold_path();
        (*r.borrow_mut()) += 4;
    } else {
        (*r.borrow_mut()) += 5;
    }
    if (x == 7) {
        (*r.borrow_mut()) = 7;
    } else {
        std::hint::cold_path();
        if (x == 8) {
            (*r.borrow_mut()) = 8;
        }
    }
    return (*r.borrow());
}
pub fn test_14() {
    assert!((({ classify_13(1,) }) == 9));
    assert!((({ classify_13(5,) }) == 8));
    assert!((({ classify_13(-20_i32,) }) == 7));
    assert!((({ classify_13(7,) }) == 7));
    assert!((({ classify_13(8,) }) == 8));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_14() });
    ({ test_6() });
    ({ test_9() });
    ({ test_12() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = then_runs_4.with(|_| ());
    let _ = else_runs_5.with(|_| ());
}
