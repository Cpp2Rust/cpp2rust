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
    object!(v1, CxxVector<bool>, |v1| {
        let mut __tmp_0: Value<CxxInitializerList<bool>>;
        Constructor::constructor(
            (v1.clone()),
            (({
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new([true])));
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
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
    {
        let mut __tmp_2: Value<Ptr<bool>>;
        match ({
            __tmp_2 = Rc::new(RefCell::new(CxxVector::element(
                (v1.as_pointer()).bind_lvalue(),
                0_usize,
            )));
            __tmp_2.as_pointer()
        },)
        {
            (__tmp_1,) => {
                ({
                    {
                        (*__tmp_1.upgrade().deref()).write(false);
                        ({ (*__tmp_1.upgrade().deref()).clone() })
                    }
                })
            }
        }
    };
    assert!(!(CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize).read()));
    {
        object!(v, CxxVector<bool>, |v| {
            let mut __tmp_3: Value<CxxInitializerList<bool>>;
            Constructor::constructor(
                (v.clone()),
                (({
                    __tmp_3 = Rc::new(RefCell::new(CxxInitializerList::new([false, false, false])));
                    __tmp_3.as_pointer()
                })
                .bind_parameter_object(),),
            )
        });
        let mut i: i32 = 0;
        let mut b: bool = {
            let mut __tmp_5: Value<Ptr<bool>>;
            match ({
                __tmp_5 = Rc::new(RefCell::new(CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (i.postfix_inc() as usize),
                )));
                __tmp_5.as_pointer()
            },)
            {
                (__tmp_4,) => {
                    ({
                        {
                            (*__tmp_4.upgrade().deref()).write(true);
                            ({ (*__tmp_4.upgrade().deref()).clone() })
                        }
                    })
                }
            }
            .read()
        };
        assert!((b) && (i == 1));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
