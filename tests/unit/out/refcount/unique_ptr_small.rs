extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(n: LvalueRef<Option<Value<i32>>>) {
    let n = n.as_pointer();
    let m: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(20)))));
    let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    match ((n).clone(),) {
        (__tmp_0,) => {
            ({
                {
                    let __value = (*m.borrow_mut()).take();
                    (__tmp_0).write(__value);
                    ((__tmp_0).clone()).bind_lvalue()
                }
            })
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(10)))));
    let _dtor_n = std::mem::DropGuard::new(n.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ change_0(LvalueRef::bind(n.as_pointer())) });
    assert!(
        ((({ (*n.borrow()).as_pointer().bind_lvalue() })
            .as_pointer()
            .read())
            == 20)
    );
    let empty: Value<Option<Value<i32>>> = Rc::new(RefCell::new(None));
    let _dtor_empty = std::mem::DropGuard::new(empty.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    assert!(({ (*empty.borrow()).is_none() }));
    assert!(({ (*n.borrow()).is_some() }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
