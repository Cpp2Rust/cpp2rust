extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(copies_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32, i32)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Counted>>) {
        let other = other.as_pointer();
        field!(this, x).write((other.with(|__s| __s.x) * 2));
        field!(this, y).write((other.with(|__s| __s.y) * 2));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn make_counted_1(__return: Ptr<Counted>) {
    Counted::constructor_1(__return.clone(), 5, 6);
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, Counted::constructor_1(1, 2));
    object!(
        __decomp_2,
        Counted::constructor_2(LvalueRef::bind(s.as_pointer()))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!(({ (*__decomp_2.borrow()).x } == 2));
    assert!(({ (*__decomp_2.borrow()).y } == 4));
    let __decomp_3: Ptr<Counted> = s.as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!((__decomp_3.with(|__s| __s.x) == 1));
    assert!((__decomp_3.with(|__s| __s.y) == 2));
    let __decomp_4: Ptr<Counted> = s.as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!((__decomp_4.with(|__s| __s.x) == 1));
    object!(__decomp_5, Counted, |__decomp_5| ({
        make_counted_1(__decomp_5.clone())
    }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!(({ (*__decomp_5.borrow()).x } == 5));
    assert!(({ (*__decomp_5.borrow()).y } == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
