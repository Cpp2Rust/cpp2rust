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
    let p: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(new_object::<i32, _, _>(10))));
    let _dtor_p = DestroyGuard::new(&p);
    {
        ({ (*p.borrow()).as_pointer().bind_lvalue() })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 5)
    };
    {
        ({ (*p.borrow()).as_pointer().bind_lvalue() })
            .as_pointer()
            .with_mut(|__v| *__v = *__v - 3)
    };
    {
        ({ (*p.borrow()).as_pointer().bind_lvalue() })
            .as_pointer()
            .with_mut(|__v| *__v = *__v * 2)
    };
    let q: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(new_object::<i32, _, _>(1))));
    let _dtor_q = DestroyGuard::new(&q);
    let mut sum: i32 = ((({ (*p.borrow()).as_pointer().bind_lvalue() }).read())
        + (({ (*q.borrow()).as_pointer().bind_lvalue() }).read()));
    assert!((sum == 25));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
