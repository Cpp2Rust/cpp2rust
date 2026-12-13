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
        r1.write(false);
        (r1).clone()
    };
    assert!(!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()));
    let it: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new(CxxVector::begin(
        (v1.as_pointer()).bind_lvalue(),
    )));
    let mut r2: Ptr<bool> = {
        let __r: Value<<RandomAccessIterator<bool> as Indirection>::IndirectionResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
        RefCell::replace(&__r, ZeroInitialization::zero_init())
    };
    {
        r2.write(true);
        (r2).clone()
    };
    assert!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read());
    {
        temporary!(__tmp_1: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_1 = Rc::new(RefCell::new(CxxVector::element(
                (v1.as_pointer()).bind_lvalue(),
                0_usize
            )))
        ),)
        {
            (__tmp_0,) => {
                ({
                    {
                        (*__tmp_0.upgrade().deref()).write(false);
                        ({ (*__tmp_0.upgrade().deref()).clone() })
                    }
                })
            }
        }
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
        let mut b: bool = match ((Rc::new(RefCell::new(CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            (i.postfix_inc() as usize),
        ))))
        .as_pointer(),)
        {
            (__tmp_2,) => {
                ({
                    {
                        (*__tmp_2.upgrade().deref()).write(true);
                        ({ (*__tmp_2.upgrade().deref()).clone() })
                    }
                })
            }
        }
        .read();
        assert!((b) && (i == 1));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
