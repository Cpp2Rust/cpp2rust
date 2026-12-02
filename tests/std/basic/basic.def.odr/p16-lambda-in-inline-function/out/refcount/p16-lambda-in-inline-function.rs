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
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Memberwise, Movable)]
#[memberwise(copy_assign)]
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
impl CopyConstructible for LifetimeTracked {
    fn copy_constructor(this: &Ptr<Self>, _a0: Ptr<LifetimeTracked>) {
        field!((*this), uses).write(0);
        (*copyCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for LifetimeTracked {
    fn destroy(this: &Ptr<Self>) {
        (*dtorCount_2.with(Value::clone).borrow_mut()).prefix_inc();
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
impl DefaultConstructible for LifetimeTracked {
    fn default_constructor(this: &Ptr<Self>) {
        {
            LifetimeTrackedImpl::construct(this);
        }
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
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
    Default,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct AssertsDtorCountAtExit {
    #[offset(0)]
    pub expected: i32,
}
impl Destructible for AssertsDtorCountAtExit {
    fn destroy(this: &Ptr<Self>) {
        assert!((dtorCount_2.with(|rc| *rc.borrow()) == (*this).with(|__s| __s.expected)));
    }
}
pub fn f_4(mut cond: bool, mut p: FnPtr<fn()>) {
    if cond {
        ({
            f_4(
                false,
                FnPtr::<fn()>::new(|| {
                    ({ LifetimeTrackedImpl::use_(&local_5.with(|v| v.as_pointer())) });
                }),
            )
        });
    } else {
        ({ p.call() });
    }
}
thread_local!(
    static local_5: Value<LifetimeTracked> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> = Rc::new(RefCell::new(<LifetimeTracked>::zero_init()));
            LifetimeTrackedImpl::construct(&__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(&local_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static check_6: Value<AssertsDtorCountAtExit> = {
        let __static = Rc::new(RefCell::new(AssertsDtorCountAtExit { expected: 1 }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(&check_6.with(Value::clone).as_pointer())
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
    ({ f_4(true, FnPtr::<fn()>::null()) });
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 1));
    assert!((useCount_3.with(|rc| *rc.borrow()) == 1));
    ({ b_call_7() });
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 1));
    assert!((useCount_3.with(|rc| *rc.borrow()) == 2));
    return 0;
}
pub fn b_call_7() {
    ({ f_4(true, FnPtr::<fn()>::null()) });
}
pub trait LifetimeTrackedImpl {
    fn construct(&self);
    fn use_(&self);
}
impl LifetimeTrackedImpl for Ptr<LifetimeTracked> {
    fn construct(&self) {
        field!((*self), uses).write(0);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    fn use_(&self) {
        field!((*self), uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = check_6.with(|_| ());
}
