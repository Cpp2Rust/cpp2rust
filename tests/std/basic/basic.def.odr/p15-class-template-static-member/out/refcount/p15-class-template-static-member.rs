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
    FnPtrArg,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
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
    pub fn use_(this: Ptr<Self>) {
        field!(this, uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl ConstructibleFrom<()> for LifetimeTracked {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, uses).write(0);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for LifetimeTracked {
    fn constructor(this: Ptr<Self>, (_a0,): (LvalueRef<Const<LifetimeTracked>>,)) {
        let _a0 = _a0.as_pointer();
        field!(this, uses).write(0);
        (*copyCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for LifetimeTracked {}
impl ConvertibleTo<LifetimeTracked> for LvalueRef<Const<LifetimeTracked>> {}
impl Destructible for LifetimeTracked {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
thread_local!(
    pub static member_4: Value<LifetimeTracked> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> = Rc::new(RefCell::new(<LifetimeTracked>::zero_init()));
            <LifetimeTracked as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(member_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct HasStaticMember_int_ {}
thread_local!(
    pub static member_5: Value<LifetimeTracked> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<LifetimeTracked> = Rc::new(RefCell::new(<LifetimeTracked>::zero_init()));
            <LifetimeTracked as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(member_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct HasStaticMember_long_ {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ LifetimeTracked::use_(member_4.with(|v| v.as_pointer())) });
    ({ b_use_int_6() });
    ({ b_use_long_7() });
    assert!(({ (*member_4.with(Value::clone).borrow()).uses } == 2));
    assert!(({ (*member_5.with(Value::clone).borrow()).uses } == 1));
    assert!(((member_4.with(|v| v.as_pointer())) == ({ b_int_address_8() })));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 2));
    assert!((copyCount_1.with(|rc| *rc.borrow()) == 0));
    return 0;
}
pub fn b_use_int_6() {
    ({ LifetimeTracked::use_(member_4.with(|v| v.as_pointer())) });
}
pub fn b_use_long_7() {
    ({ LifetimeTracked::use_(member_5.with(|v| v.as_pointer())) });
}
pub fn b_int_address_8() -> Ptr<LifetimeTracked> {
    return (member_4.with(|v| v.as_pointer()));
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = member_4.with(|_| ());
    let _ = member_5.with(|_| ());
}
