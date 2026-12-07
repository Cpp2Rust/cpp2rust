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
    let v1: Value<CxxVector<bool>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<bool, CxxStdAllocator<bool>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    (Rc::new(RefCell::new(CxxInitializerList::new([true]))).as_pointer())
                        .bind_parameter_object(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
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
    let mut r2: Ptr<bool> =
        Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer();
    {
        r2.write(true);
        (r2).clone()
    };
    assert!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read());
    match (Rc::new(RefCell::new(CxxVector::element(
        (v1.as_pointer()).bind_lvalue(),
        0_usize,
    )))
    .as_pointer(),)
    {
        (__tmp_0,) => {
            ({
                {
                    (*__tmp_0.upgrade().deref()).write(false);
                    ({ (*__tmp_0.upgrade().deref()).clone() })
                }
            })
        }
    };
    assert!(!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()));
    {
        let v: Value<CxxVector<bool>> = Rc::new(RefCell::new({
            object!(__v, CxxVector::<bool, CxxStdAllocator<bool>>, |__this| {
                Constructor::constructor(
                    __this,
                    (
                        (Rc::new(RefCell::new(CxxInitializerList::new([false, false, false])))
                            .as_pointer())
                        .bind_parameter_object(),
                    ),
                )
            });
            move_constructed(&__v.as_pointer())
        }));
        let i: Value<i32> = Rc::new(RefCell::new(0));
        let mut b: bool = match (Rc::new(RefCell::new(CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            ({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    Ptr::clone(&__v.as_pointer()),
                    (i.as_pointer()).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } as usize),
        )))
        .as_pointer(),)
        {
            (__tmp_1,) => {
                ({
                    {
                        (*__tmp_1.upgrade().deref()).write(true);
                        ({ (*__tmp_1.upgrade().deref()).clone() })
                    }
                })
            }
        }
        .read();
        assert!(({ (b) && ((*i.borrow()) == 1) }));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
