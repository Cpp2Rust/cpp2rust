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
        temporary!(__tmp_1: Value<Box<[ bool ]> >  = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (v1.clone()),
            ((temporary!(
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([true,])))).decay(),
                    1
                )))
            ))
            .bind_parameter_object(),),
        )
    });
    let mut r1: Ptr<bool> = CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize);
    {
        temporary!(__tmp_2: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*temporary!(
                __tmp_2 = Rc::new(RefCell::new(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    0_usize
                )))
            )
            .upgrade()
            .deref())
            .read())
                && (r1.read())
        )
    };
    {
        r1.write(false);
        (r1).clone()
    };
    {
        temporary!(__tmp_3: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !((*temporary!(
                __tmp_3 = Rc::new(RefCell::new(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    0_usize
                )))
            )
            .upgrade()
            .deref())
            .read())
        )
    };
    let it: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new(CxxVector::begin(
        (v1.as_pointer()).bind_lvalue(),
    )));
    let mut r2: Ptr<bool> =
        Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer();
    {
        r2.write(true);
        (r2).clone()
    };
    {
        temporary!(__tmp_4: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (*temporary!(
                __tmp_4 = Rc::new(RefCell::new(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    0_usize
                )))
            )
            .upgrade()
            .deref())
            .read()
        )
    };
    {
        temporary!(__tmp_6: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_6 = Rc::new(RefCell::new(CxxVector::element(
                (v1.as_pointer()).bind_lvalue(),
                0_usize
            )))
        ),)
        {
            (__tmp_5,) => {
                ({
                    {
                        (*__tmp_5.upgrade().deref()).write(false);
                        ({ (*__tmp_5.upgrade().deref()).clone() })
                    }
                })
            }
        }
    };
    {
        temporary!(__tmp_7: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !((*temporary!(
                __tmp_7 = Rc::new(RefCell::new(CxxVector::element(
                    (v1.as_pointer()).bind_lvalue(),
                    0_usize
                )))
            )
            .upgrade()
            .deref())
            .read())
        )
    };
    {
        object!(v, CxxVector<bool>, |v| {
            temporary!(__tmp_9: Value<Box<[ bool ]> >  = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_8: Value<CxxInitializerList<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::constructor(
                (v.clone()),
                ((temporary!(
                    __tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_9 = Rc::new(RefCell::new(Box::new([false, false, false,])))
                        )
                        .decay(),
                        3
                    )))
                ))
                .bind_parameter_object(),),
            )
        });
        let mut i: i32 = 0;
        let mut b: bool = {
            temporary!(__tmp_11: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_11 = Rc::new(RefCell::new(CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (i.postfix_inc() as usize)
                )))
            ),)
            {
                (__tmp_10,) => {
                    ({
                        {
                            (*__tmp_10.upgrade().deref()).write(true);
                            ({ (*__tmp_10.upgrade().deref()).clone() })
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
