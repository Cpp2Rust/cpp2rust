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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn sum_0(mut p: Point) -> i32 {
    return (p.x + p.y);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<Option<Value<Point>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(Point {
            x: 3,
            y: 4,
        })))));
    let _dtor_p = std::mem::DropGuard::new(p.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        field!(({ (*p.borrow()).as_pointer() }), x).with_mut(|__v| *__v = *__v + 10)
    };
    field!(({ (*p.borrow()).as_pointer() }), y).write(
        (({ (*p.borrow()).as_pointer() }).with(|__s| __s.x)
            + ({ (*p.borrow()).as_pointer() }).with(|__s| __s.y)),
    );
    let mut s: i32 = ({
        sum_0({
            (*({ (*p.borrow()).as_pointer().bind_lvalue() })
                .as_pointer()
                .upgrade()
                .deref())
        })
    });
    assert!((s == 30));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
