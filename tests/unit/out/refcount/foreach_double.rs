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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    let mut square: i32 = 0;
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            let mut e1: i32 = (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                .as_pointer()
                .read());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let mut e2: i32 =
                        (Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer()
                            .read());
                    square += (e1 * e2);
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            let e1: Ptr<i32> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let e2: Ptr<i32> =
                        Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            let e1: Ptr<i32> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let e2: Ptr<i32> =
                        Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            let e1: Ptr<i32> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let e2: Ptr<i32> =
                        Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    object!(m, (CxxVector<CxxVector<i32>>), |m| {
        DefaultConstructible::default_constructor((m.clone()))
    });
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v1.as_pointer()).bind_rvalue(),
    );
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v2.as_pointer()).bind_rvalue(),
    );
    object!(v3, (CxxVector<i32>), |v3| {
        DefaultConstructible::default_constructor((v3.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v3.as_pointer()).bind_rvalue(),
    );
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((m.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((m.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            let row: Ptr<CxxVector<i32>> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin(((row).clone()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end(((row).clone()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let col: Ptr<i32> =
                        Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer();
                    square += (col.read());
                }
            }
        }
    }
    assert!((square == 144));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
