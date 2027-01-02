extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn identity_0(mut x: i32) -> i32 {
    return x;
}
pub fn swap_by_ptr_1(mut a: Ptr<i32>, mut b: Ptr<i32>) {
    let mut tmp: i32 = (a.read());
    a.write((b.read()));
    b.write(tmp);
}
pub fn swap_by_ref_2(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    let mut tmp: i32 = (a.read());
    a.write((b.read()));
    b.write(tmp);
}
pub fn swap_scalars_3() {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    swap((&mut (*a.borrow_mut())), (&mut (*b.borrow_mut())));
    assert!(({ ((*a.borrow()) == 2) && ((*b.borrow()) == 1) }));
    swap(
        (a.as_pointer()).bind_lvalue(),
        (a.as_pointer()).bind_lvalue(),
    );
    assert!(({ ((*a.borrow()) == 2) }));
    let mut p: Ptr<i32> = (a.as_pointer());
    let mut q: Ptr<i32> = (b.as_pointer());
    swap((&mut p), (&mut q));
    swap(((p).clone()).bind_lvalue(), ((q).clone()).bind_lvalue());
    assert!(({ ((p.read()) == 2) && ((*a.borrow()) == 1) }));
    let captured: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
        {
            let a: Ptr<i32> = a.as_pointer();
            let b: Ptr<i32> = b.as_pointer();
        },
        || {
            swap(((a).clone()).bind_lvalue(), ((b).clone()).bind_lvalue());
        }
    )));
    ({ (*captured.borrow()).call() });
    assert!(({ ((*a.borrow()) == 2) && ((*b.borrow()) == 1) }));
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([5, 6, 7])));
    swap(
        (array.decay().offset(0)).bind_lvalue(),
        (array.decay().offset(2)).bind_lvalue(),
    );
    swap(
        (array.decay().offset(1)).bind_lvalue(),
        (a.as_pointer()).bind_lvalue(),
    );
    assert!(
        ({
            ((((*array.borrow())[(0) as usize] == 7) && ((*array.borrow())[(1) as usize] == 2))
                && ((*array.borrow())[(2) as usize] == 5))
                && ((*a.borrow()) == 6)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut local: i32 = 0;
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let c: Value<i32> = Rc::new(RefCell::new(({ identity_0(local) })));
    let mut p: Ptr<i32> = (a.as_pointer());
    p = (b.as_pointer());
    p = (a.as_pointer());
    ({ swap_by_ptr_1((p).clone(), (b.as_pointer())) });
    ({
        swap_by_ref_2(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(c.as_pointer()),
        )
    });
    assert!(({ ((*c.borrow()) == 2) }));
    ({ swap_scalars_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
