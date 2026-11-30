extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static ctorCount_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copyCount_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static useCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    MoveConstructible,
    MoveAssignable,
)]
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
}
impl Clone for LifetimeTracked {
    fn clone(&self) -> Self {
        let __src: Value<LifetimeTracked> = Rc::new(RefCell::new(LifetimeTracked {
            uses: self.uses.clone(),
        }));
        let __v: Value<LifetimeTracked> = Rc::new(RefCell::new(<LifetimeTracked>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl Default for LifetimeTracked {
    fn default() -> Self {
        {
            {
                let __v: Value<LifetimeTracked> =
                    Rc::new(RefCell::new(<LifetimeTracked>::zero_init()));
                LifetimeTrackedImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct AssertsDtorCountAtExit {
    #[offset(0)]
    pub expected: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(1)]
pub struct X {}
thread_local!(
    static local_4: Value<LifetimeTracked> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> = Rc::new(RefCell::new(<LifetimeTracked>::zero_init()));
            LifetimeTrackedImpl::construct(&__v.as_pointer());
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
        let __static = Rc::new(RefCell::new(AssertsDtorCountAtExit { expected: 1 }));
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
        XImpl::h(
            &x.as_pointer(),
            true,
            FnPtr::<fn()>::new(|| {
                ({ LifetimeTrackedImpl::use_(&local_4.with(|v| v.as_pointer())) });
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
        XImpl::h(
            &x.as_pointer(),
            true,
            FnPtr::<fn()>::new(|| {
                ({ LifetimeTrackedImpl::use_(&local_4.with(|v| v.as_pointer())) });
            }),
        )
    });
}
pub trait AssertsDtorCountAtExitImpl {
    fn destructor(&self);
}
impl AssertsDtorCountAtExitImpl for Ptr<AssertsDtorCountAtExit> {
    fn destructor(&self) {
        assert!((dtorCount_2.with(|rc| *rc.borrow()) == (*self).with(|__s| __s.expected)));
    }
}
pub trait LifetimeTrackedImpl {
    fn construct(&self);
    fn destructor(&self);
    fn use_(&self);
}
impl LifetimeTrackedImpl for Ptr<LifetimeTracked> {
    fn construct(&self) {
        field!((*self), uses).write(0);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    fn destructor(&self) {
        (*dtorCount_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    fn use_(&self) {
        field!((*self), uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for LifetimeTracked {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<LifetimeTracked>) -> Ptr<LifetimeTracked> {
        field!((*this), uses).write(_a0.with(|__s| __s.uses));
        return (*this).clone();
    }
}
impl CopyConstructible for LifetimeTracked {
    fn copy_constructor(this: &Ptr<Self>, _a0: Ptr<LifetimeTracked>) {
        field!((*this), uses).write(0);
        (*copyCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub trait XImpl {
    fn h(&self, cond: bool, p: FnPtr<fn()>);
}
impl XImpl for Ptr<X> {
    fn h(&self, mut cond: bool, mut p: FnPtr<fn()>) {
        if cond {
            ({
                XImpl::h(
                    self,
                    false,
                    FnPtr::<fn()>::new(|| {
                        ({ LifetimeTrackedImpl::use_(&local_4.with(|v| v.as_pointer())) });
                    }),
                )
            });
        } else {
            ({ p.call() });
        }
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = check_5.with(|_| ());
}
