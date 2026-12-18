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
            ((Rc::new(RefCell::new(Box::<[_]>::from([true,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(r1, (Ptr<bool>), |r1| (r1.clone()).write(
        CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize))
    ));
    {
        temporary!(__tmp_0: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((*temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    (0_usize)
                ))
            )
            .upgrade()
            .deref())
            .read())
                && ((*r1.borrow()).read()))
        )
    };
    ({
        {
            (*r1.borrow()).write((false));
            ({ (*r1.borrow()).clone() })
        }
    });
    {
        temporary!(__tmp_1: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!((*temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    (0_usize)
                ))
            )
            .upgrade()
            .deref())
            .read()))
        )
    };
    object!(it, (RandomAccessIterator<bool>), |it| (it.clone())
        .write(CxxVector::begin((v1.as_pointer()).bind_lvalue())));
    object!(r2, (Ptr<bool>), |r2| (r2.clone()).write(
        Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
    ));
    ({
        {
            (*r2.borrow()).write((true));
            ({ (*r2.borrow()).clone() })
        }
    });
    {
        temporary!(__tmp_2: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    (0_usize)
                ))
            )
            .upgrade()
            .deref())
            .read())
        )
    };
    {
        temporary!(__tmp_4: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_4,
            (__tmp_4.as_pointer()).write(CxxVector::element(
                (v1.as_pointer()).bind_lvalue(),
                (0_usize)
            ))
        ),)
        {
            (__tmp_3,) => {
                ({
                    {
                        (*__tmp_3.upgrade().deref()).write((false));
                        ({ (*__tmp_3.upgrade().deref()).clone() })
                    }
                })
            }
        }
    };
    {
        temporary!(__tmp_5: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!((*temporary!(
                __tmp_5,
                (__tmp_5.as_pointer()).write(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    (0_usize)
                ))
            )
            .upgrade()
            .deref())
            .read()))
        )
    };
    {
        object!(v, (CxxVector<bool>), |v| Constructor::constructor(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([false, false, false,])))).decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        let mut i: i32 = 0;
        let mut b: bool = {
            temporary!(__tmp_7: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (match (temporary!(
                __tmp_7,
                (__tmp_7.as_pointer()).write(CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (i.postfix_inc() as usize)
                ))
            ),)
            {
                (__tmp_6,) => {
                    ({
                        {
                            (*__tmp_6.upgrade().deref()).write((true));
                            ({ (*__tmp_6.upgrade().deref()).clone() })
                        }
                    })
                }
            })
            .read()
        };
        assert!(((b) && (i == 1)));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
