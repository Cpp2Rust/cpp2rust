extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
pub struct Tracker {
    #[offset(0)]
    pub tag: i32,
}
thread_local!(
    pub static global_0: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            TrackerImpl::construct(&__v.as_pointer(), { 1 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(global_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn exit_from_nested_call_1() {
    printf!(b"local static %d\n", {
        (*local_static_2.with(Value::clone).borrow()).tag
    });
    let automatic: Value<Tracker> = Rc::new(RefCell::new({
        let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
        TrackerImpl::construct(&__v.as_pointer(), { 3 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let _dtor_automatic = std::mem::DropGuard::new(automatic.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    libcc2rs::cpp2rust_exit(0);
}
thread_local!(
    static local_static_2: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            TrackerImpl::construct(&__v.as_pointer(), { 2 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(local_static_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ exit_from_nested_call_1() });
    printf!(b"not reached\n");
    return 0;
}
pub trait TrackerImpl {
    fn construct(&self, tag: i32);
    fn destructor(&self);
}
impl TrackerImpl for Ptr<Tracker> {
    fn construct(&self, mut tag: i32) {
        field!((*self), tag).write(tag);
        printf!(b"construct %d\n", tag);
    }
    fn destructor(&self) {
        printf!(b"destroy %d\n", (*self).with(|__s| __s.tag));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = global_0.with(|_| ());
}
