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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct AssertsDtorCountAtExit {
    #[offset(0)]
    pub expected: i32,
}
impl Destructible for AssertsDtorCountAtExit {
    fn destroy(this: Ptr<Self>) {
        assert!((dtorCount_2.with(|rc| *rc.borrow()) == this.with(|__s| __s.expected)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct X {}
impl X {
    pub fn h(this: Ptr<Self>, mut cond: bool, mut p: FnPtr<fn()>) {
        if cond {
            ({
                X::h(
                    this.clone(),
                    false,
                    FnPtr::<fn()>::new(|| {
                        ({ LifetimeTracked::use_(local_4.with(|v| v.as_pointer())) });
                    }),
                )
            });
        } else {
            ({ p.call() });
        }
    }
}
thread_local!(
    static local_4: Value<LifetimeTracked> = {
        let __static: Value<LifetimeTracked> = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            LifetimeTracked::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(local_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static check_5: Value<AssertsDtorCountAtExit> = {
        let __static: Value<AssertsDtorCountAtExit> =
            Rc::new(RefCell::new(AssertsDtorCountAtExit { expected: 1 }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(check_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 0));
    let x: Value<X> = Rc::new(RefCell::new(<X>::default()));
    ({
        X::h(
            x.as_pointer(),
            true,
            FnPtr::<fn()>::new(|| {
                ({ LifetimeTracked::use_(local_4.with(|v| v.as_pointer())) });
            }),
        )
    });
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 1));
    assert!((useCount_3.with(|rc| *rc.borrow()) == 1));
    ({ b_call_6() });
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 1));
    assert!((useCount_3.with(|rc| *rc.borrow()) == 2));
    return 0;
}
pub fn b_call_6() {
    let x: Value<X> = Rc::new(RefCell::new(<X>::default()));
    ({
        X::h(
            x.as_pointer(),
            true,
            FnPtr::<fn()>::new(|| {
                ({ LifetimeTracked::use_(local_4.with(|v| v.as_pointer())) });
            }),
        )
    });
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = check_5.with(|_| ());
}
