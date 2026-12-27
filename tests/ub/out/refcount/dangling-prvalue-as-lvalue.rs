extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let a = a.const_cast();
    return LvalueRef::bind((a).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let b: Ptr<i32> = {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_0(LvalueRef::bind(
                (Indirection::indirection(
                    (temporary!(__tmp_0 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                ))
                .as_pointer(),
            ))
        })
        .const_cast()
    };
    CxxVector::clear((&mut v));
    return (b.read());
}
pub fn __cpp2rust_init_globals() {}
