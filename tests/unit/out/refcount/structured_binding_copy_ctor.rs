extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(value(i32), value(i32))]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl ConstructibleFrom<(i32, i32)> for Counted {
    fn constructor(this: Ptr<Self>, (mut x, mut y): (i32, i32)) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Counted {
    fn constructor(this: Ptr<Self>, (other,): (LvalueRef<Const<Counted>>,)) {
        let other = other.as_pointer();
        field!(this, x).write((other.with(|__s| __s.x) * 2));
        field!(this, y).write((other.with(|__s| __s.y) * 2));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for Counted {}
impl ConvertibleTo<Counted> for LvalueRef<Const<Counted>> {}
pub fn make_counted_1(__return: Ptr<Counted>) {
    <Counted as ConstructibleFrom<(i32, i32)>>::constructor(__return.clone(), (5, 6));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, Counted, (i32, i32,), (1, 2,));
    let __decomp_2: Value<Counted> = Rc::new(RefCell::new({
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        ConvertibleTo::convert(
            <LvalueRef<Const<Counted>>>::bind(s.as_pointer()),
            __v.as_pointer(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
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
    let __decomp_5: Value<Counted> = Rc::new(RefCell::new({
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        ({ make_counted_1(Ptr::clone(&__v.as_pointer())) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 1));
    assert!(({ (*__decomp_5.borrow()).x } == 5));
    assert!(({ (*__decomp_5.borrow()).y } == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
