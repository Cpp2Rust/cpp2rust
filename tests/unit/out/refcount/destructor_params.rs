extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static destroyed_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static last_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for S {
    fn destroy(this: Ptr<Self>) {
        (*destroyed_0.with(Value::clone).borrow_mut()).postfix_inc();
        last_1.with(|rc| *rc.borrow_mut() = this.with(|__s| __s.v));
    }
}
impl IsNothrowMoveConstructible for S {
    type Type = TrueType;
}
impl IsCopyConstructible for S {
    type Type = TrueType;
}
pub fn by_value_2(s: ParameterObject<S>) -> i32 {
    let s = s.as_pointer();
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 0));
    return s.with(|__s| __s.v);
}
pub fn with_default_3(s: ParameterObject<S>) -> i32 {
    let s = s.as_pointer();
    return s.with(|__s| __s.v);
}
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, ParameterObject<S >)]
#[byte_size(4)]
pub struct Holder {
    #[offset(0)]
    pub v: i32,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<S>) {
        let s = s.as_pointer();
        field!(this, v).write(s.with(|__s| __s.v));
    }
    pub fn add(this: Ptr<Self>, s: ParameterObject<S>) -> i32 {
        let s = s.as_pointer();
        return (this.with(|__s| __s.v) + s.with(|__s| __s.v));
    }
}
impl IsNothrowMoveConstructible for Holder {
    type Type = TrueType;
}
impl IsCopyConstructible for Holder {
    type Type = TrueType;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let s: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
        let _dtor_s =
            std::mem::DropGuard::new(s.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!(
            ({
                (({
                    let _s: Value<S> = Rc::new(RefCell::new((*s.borrow()).clone()));
                    by_value_2(ParameterObject::bind(_s.as_pointer()))
                }) == 1)
            })
        );
        assert!(
            (destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 1)
        );
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 2));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    assert!(
        (({
            let _s: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
            by_value_2(ParameterObject::bind(_s.as_pointer()))
        }) == 2)
    );
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 2));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    assert!(
        (({
            let _s: Value<S> = Rc::new(RefCell::new(S { v: 5 }));
            with_default_3(ParameterObject::bind(_s.as_pointer()))
        }) == 5)
    );
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 5));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        object!(h, Holder, |h| {
            let __tmp_0: Value<S> = Rc::new(RefCell::new(S { v: 3 }));
            Holder::constructor_1(h.clone(), ParameterObject::bind(__tmp_0.as_pointer()))
        });
        assert!(
            (destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 3)
        );
        assert!(
            (({
                let _s: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
                Holder::add(h.as_pointer(), ParameterObject::bind(_s.as_pointer()))
            }) == 7)
        );
        assert!(
            (destroyed_0.with(|rc| *rc.borrow()) == 2) && (last_1.with(|rc| *rc.borrow()) == 4)
        );
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_0.with(|_| ());
    let _ = last_1.with(|_| ());
}
