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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut x: i32 = 0;
    write!((libcc2rs::cout().bind_lvalue()).as_pointer(), "{:}\n", x,);
    let mut a: i32 = 1;
    let mut b: i32 = ({ identity_0(a) });
    write!((libcc2rs::cout().bind_lvalue()).as_pointer(), "{:}\n", b,);
    let c: Value<i32> = Rc::new(RefCell::new(2));
    let mut p: Ptr<i32> = (c.as_pointer());
    write!(
        (libcc2rs::cout().bind_lvalue()).as_pointer(),
        "{:}\n",
        (p.read()),
    );
    let d: Value<i32> = Rc::new(RefCell::new(3));
    let e: Value<i32> = Rc::new(RefCell::new(4));
    ({ swap_by_ptr_1((d.as_pointer()), (e.as_pointer())) });
    let f: Value<i32> = Rc::new(RefCell::new(4));
    let g: Value<i32> = Rc::new(RefCell::new(5));
    ({
        swap_by_ref_2(
            LvalueRef::bind(f.as_pointer()),
            LvalueRef::bind(g.as_pointer()),
        )
    });
    let mut h: Ptr<i32> = Ptr::alloc(6);
    write!(
        (libcc2rs::cout().bind_lvalue()).as_pointer(),
        "{:}\n",
        (h.read()),
    );
    h.delete();
    let mut i: Ptr<i32> = Ptr::alloc_array(Box::<[_]>::from([7, 8, 0_i32]));
    write!(
        (libcc2rs::cout().bind_lvalue()).as_pointer(),
        "{:} {:}\n",
        (elem!(i, 0).read()),
        (elem!(i, 1).read()),
    );
    i.delete();
    ({ swap_by_ptr_1(Ptr::alloc(7), Ptr::alloc(8)) });
    ({
        swap_by_ptr_1(
            Ptr::alloc(7).offset((0) as isize),
            Ptr::alloc(8).offset((0) as isize),
        )
    });
    ({
        swap_by_ref_2(
            LvalueRef::bind(Ptr::alloc(9)),
            LvalueRef::bind(Ptr::alloc(10)),
        )
    });
    ({
        swap_by_ref_2(
            LvalueRef::bind((Ptr::alloc(9)).offset((0) as isize)),
            LvalueRef::bind((Ptr::alloc(10)).offset((0) as isize)),
        )
    });
    let j: Value<Option<Value<i32>>> = Rc::new(RefCell::new((Ptr::alloc(11)).to_owned_opt()));
    let _dtor_j = std::mem::DropGuard::new(j.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let mut k: Ptr<i32> = ({ (*j.borrow()).as_pointer() });
    write!(
        (libcc2rs::cout().bind_lvalue()).as_pointer(),
        "{:}\n",
        (k.read()),
    );
    let l: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(11)))));
    let _dtor_l = std::mem::DropGuard::new(l.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let mut m: Ptr<i32> = ({ (*l.borrow()).as_pointer() });
    write!(
        (libcc2rs::cout().bind_lvalue()).as_pointer(),
        "{:}\n",
        (m.read()),
    );
    assert!(({ ((*c.borrow()) == 2) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
