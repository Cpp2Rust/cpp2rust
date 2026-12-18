extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let g: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(2_usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )))));
    let _dtor_g = std::mem::DropGuard::new(g.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ (*g.borrow()).decay().offset((0_usize)).bind_lvalue() })
        .as_pointer()
        .write(11);
    ({ (*g.borrow()).decay().offset((1_usize)).bind_lvalue() })
        .as_pointer()
        .write(12);
    let mut g_ptr: Ptr<i32> = ({ (*g.borrow()).decay() });
    elem!(g_ptr, 0).write(13);
    elem!(g_ptr, 1).write(14);
    assert!(
        (((({ (*g.borrow()).decay().offset((0_usize)).bind_lvalue() })
            .as_pointer()
            .read())
            + (({ (*g.borrow()).decay().offset((1_usize)).bind_lvalue() })
                .as_pointer()
                .read()))
            == 27)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
