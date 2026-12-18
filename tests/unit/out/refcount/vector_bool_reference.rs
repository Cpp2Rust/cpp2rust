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
    object!(v1, (CxxVector<bool>), |v1| Constructor::constructor(
        (v1.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([true,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut r1: Ptr<bool> = CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize);
    assert!((CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()) && (r1.read()));
    {
        let __this = (r1).bind_lvalue().as_pointer();
        __this.read().write(false);
        __this.bind_lvalue()
    };
    assert!(!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()));
    object!(it, (RandomAccessIterator<bool>), |it| (it.clone())
        .write(CxxVector::begin((v1.as_pointer()).bind_lvalue())));
    object!(r2, (Ptr<bool>), |r2| (r2.clone()).write(
        Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
    ));
    ({
        {
            let __this = (*r2.borrow()).bind_lvalue().as_pointer();
            __this.read().write(true);
            __this.bind_lvalue()
        }
    });
    assert!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read());
    {
        let __this = (CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize))
            .bind_lvalue()
            .as_pointer();
        __this.read().write(false);
        __this.bind_lvalue()
    };
    assert!(!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()));
    {
        object!(v, (CxxVector<bool>), |v| Constructor::constructor(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([false, false, false,])))).decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        let mut i: i32 = 0;
        let mut b: bool = (*({
            let __this =
                (CxxVector::element((v.as_pointer()).bind_lvalue(), (i.postfix_inc() as usize)))
                    .bind_lvalue()
                    .as_pointer();
            __this.read().write(true);
            __this.bind_lvalue()
        })
        .as_pointer()
        .upgrade()
        .deref())
        .read();
        assert!((b) && (i == 1));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
