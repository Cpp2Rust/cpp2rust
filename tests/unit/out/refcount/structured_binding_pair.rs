extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn make_std_pair_0(__return: Ptr<(Value<i32>, Value<bool>)>, mut x: i32) {
    __return.write((Rc::new(RefCell::new((x))), Rc::new(RefCell::new((x > 0)))));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(__decomp_1, ((Value<i32>, Value<bool>)), |__decomp_1| ({
        make_std_pair_0(__decomp_1.clone(), 5)
    }));
    let value: Ptr<i32> = ({
        (*__decomp_1.borrow())
            .get_value::<0>()
            .as_pointer()
            .bind_rvalue()
    })
    .as_pointer();
    let positive: Ptr<bool> = ({
        (*__decomp_1.borrow())
            .get_value::<1>()
            .as_pointer()
            .bind_rvalue()
    })
    .as_pointer();
    assert!(((value.read()) == 5));
    assert!(((positive.read()) as bool));
    let p: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((2))),
    )));
    object!(__decomp_2, ((Value<i32>, Value<i32>)), |__decomp_2| {
        CopyConstructible::copy_constructor(
            (__decomp_2.clone()).with(|__p| __p.0.as_pointer()),
            (*p.borrow()).0.as_pointer().bind_lvalue_const(),
        );
        CopyConstructible::copy_constructor(
            (__decomp_2.clone()).with(|__p| __p.1.as_pointer()),
            (*p.borrow()).1.as_pointer().bind_lvalue_const(),
        );
    });
    let a: Ptr<i32> = ({
        (*__decomp_2.borrow())
            .get_value::<0>()
            .as_pointer()
            .bind_rvalue()
    })
    .as_pointer();
    let b: Ptr<i32> = ({
        (*__decomp_2.borrow())
            .get_value::<1>()
            .as_pointer()
            .bind_rvalue()
    })
    .as_pointer();
    a.write(10);
    assert!(((a.read()) == 10));
    assert!(((b.read()) == 2));
    assert!(
        ((({ (*p.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 1)
    );
    let __decomp_3: Ptr<(Value<i32>, Value<i32>)> = p.as_pointer();
    let x: Ptr<i32> = ({
        (*__decomp_3.upgrade().deref())
            .get_value::<0>()
            .as_pointer()
            .bind_lvalue()
    })
    .as_pointer();
    let y: Ptr<i32> = ({
        (*__decomp_3.upgrade().deref())
            .get_value::<1>()
            .as_pointer()
            .bind_lvalue()
    })
    .as_pointer();
    x.write(3);
    {
        y.with_mut(|__v| *__v = *__v + 4)
    };
    assert!(
        ((({ (*p.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 3)
    );
    assert!(
        ((({ (*p.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 6)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
