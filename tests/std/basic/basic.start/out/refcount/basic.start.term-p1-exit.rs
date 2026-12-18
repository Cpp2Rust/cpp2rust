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
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Tracker {
    #[offset(0)]
    pub tag: i32,
}
impl Tracker {
    pub fn constructor_1(this: Ptr<Self>, mut tag: i32) {
        field!(this, tag).write(tag);
        printf!(b"construct %d\n", tag);
    }
}
impl Destructible for Tracker {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"destroy %d\n", this.with(|__s| __s.tag));
    }
}
thread_local!(
    pub static global_0: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn exit_from_nested_call_1() {
    printf!(b"local static %d\n", {
        (*local_static_2.with(Value::clone).borrow()).tag
    });
    object!(automatic, Tracker::constructor_1(3));
    libcc2rs::cpp2rust_exit((0));
}
thread_local!(
    static local_static_2: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                local_static_2.with(Value::clone).as_pointer(),
            ))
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
pub fn __cpp2rust_init_globals() {
    let _ = global_0.with(|_| ());
}
