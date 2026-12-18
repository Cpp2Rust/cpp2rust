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
    let p1: Value<(Value<f64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as f64))),
        Rc::new(RefCell::new(2)),
    )));
    assert!(
        ((({ (*p1.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 1_f64)
    );
    assert!(
        ((({ (*p1.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 2)
    );
    let p2: Value<(Value<f64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((3 as f64))),
        Rc::new(RefCell::new(4)),
    )));
    assert!(
        ((({ (*p2.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 3_f64)
    );
    assert!(
        ((({ (*p2.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 4)
    );
    object!(p3, ((Value<f64>, Value<i32>)), |p3| {
        temporary!(__tmp_1: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_1 = Rc::new(RefCell::new((
                Rc::new(RefCell::new(5)),
                Rc::new(RefCell::new(6))
            )))
        ),)
        {
            (__tmp_0,) => {
                {
                    let (__return, (__arg0,)) = (
                        (p3.clone()).with(|__p| __p.0.as_pointer()),
                        ((*__tmp_0.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as f64));
                };
                {
                    let (__return, (__arg0,)) = (
                        (p3.clone()).with(|__p| __p.1.as_pointer()),
                        ((*__tmp_0.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __return.write((__arg0.read()));
                };
            }
        }
    });
    assert!(
        ((({ (*p3.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 5_f64)
    );
    assert!(
        ((({ (*p3.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 6)
    );
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    let mut n: u32 = 2_u32;
    object!(
        const_ptr_pairs,
        (CxxVector<(Value<Ptr<i32>>, Value<u64>)>),
        |const_ptr_pairs| Constructor::constructor((const_ptr_pairs.clone()), (1_usize,))
    );
    {
        temporary!(__tmp_4: Value<(Value<Ptr< i32 >>, Value<u32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            (CxxVector::element((const_ptr_pairs.as_pointer()).bind_lvalue(), 0_usize)
                .bind_lvalue())
            .as_pointer(),
            temporary!(
                __tmp_4 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(arr.decay().offset((1) as isize))),
                    Rc::new(RefCell::new(n))
                )))
            ),
        ) {
            (__tmp_2, __tmp_3) => {
                ({
                    {
                        let (__first, __second) =
                            __tmp_2.with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
                        {
                            let (__lhs, __arg0) = (
                                __first,
                                (*__tmp_3.upgrade().deref()).0.as_pointer().bind_rvalue(),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __lhs.write((__arg0.read()));
                        };
                        {
                            let (__lhs, __arg0) = (
                                __second,
                                (*__tmp_3.upgrade().deref()).1.as_pointer().bind_rvalue(),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __lhs.write(((__arg0.read()) as u64));
                        };
                        (__tmp_2).clone().bind_lvalue()
                    }
                })
            }
        }
    };
    assert!(
        (((({
            (*(CxxVector::element((const_ptr_pairs.as_pointer()).bind_lvalue(), 0_usize)
                .bind_lvalue())
            .as_pointer()
            .upgrade()
            .deref())
            .0
            .as_pointer()
            .bind_lvalue_const()
        })
        .as_pointer()
        .read())
        .read())
            == 2)
            && ((({
                (*(CxxVector::element((const_ptr_pairs.as_pointer()).bind_lvalue(), 0_usize)
                    .bind_lvalue())
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .as_pointer()
                .bind_lvalue_const()
            })
            .as_pointer()
            .read())
                == 2_u64)
    );
    let p: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let q: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let mut f: Ptr<i32> = (({ (*p.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer());
    ({
        {
            let (__first, __second) = p
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            assign!(*__first = (*q.borrow()).0);
            assign!(*__second = (*q.borrow()).1);
            p.as_pointer().bind_lvalue()
        }
    });
    assert!(((f.read()) == 3));
    let alias: Ptr<(Value<i32>, Value<i32>)> = p.as_pointer();
    ({
        {
            let (__first, __second) = p
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            assign!(*__first = (*alias.upgrade().deref()).0);
            assign!(*__second = (*alias.upgrade().deref()).1);
            p.as_pointer().bind_lvalue()
        }
    });
    assert!(((f.read()) == 3));
    let a: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let mut pa: Ptr<i32> = (({ (*a.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer());
    object!(b, ((Value<i32>, Value<i32>)), |b| {
        MoveConstructible::move_constructor(
            (b.clone()).with(|__p| __p.0.as_pointer()),
            (*a.borrow()).0.as_pointer().bind_rvalue(),
        );
        MoveConstructible::move_constructor(
            (b.clone()).with(|__p| __p.1.as_pointer()),
            (*a.borrow()).1.as_pointer().bind_rvalue(),
        );
    });
    pa.write(9);
    assert!(
        ((({ (*b.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 1)
    );
    assert!(
        ((({ (*a.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 9)
    );
    let d: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let s: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let mut pd: Ptr<i32> = (({ (*d.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer());
    let mut ps: Ptr<i32> = (({ (*s.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer());
    ({
        {
            let (__first, __second) = d
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            assign!(*__first = RvalueRef((*s.borrow()).0));
            assign!(*__second = RvalueRef((*s.borrow()).1));
            d.as_pointer().bind_lvalue()
        }
    });
    assert!(((pd.read()) == 3));
    ps.write(5);
    assert!(
        ((({ (*d.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 3)
    );
    assert!(
        ((({ (*s.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 5)
    );
    let w: Value<(Value<i64>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as i64))),
        Rc::new(RefCell::new((2 as i64))),
    )));
    let narrow: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let mut pw: Ptr<i64> = (({ (*w.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer());
    ({
        {
            let (__first, __second) = w
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            {
                let (__lhs, __arg0) = (
                    __first,
                    (*narrow.borrow()).0.as_pointer().bind_lvalue_const(),
                );
                let __arg0 = __arg0.as_pointer();
                __lhs.write(((__arg0.read()) as i64));
            };
            {
                let (__lhs, __arg0) = (
                    __second,
                    (*narrow.borrow()).1.as_pointer().bind_lvalue_const(),
                );
                let __arg0 = __arg0.as_pointer();
                __lhs.write(((__arg0.read()) as i64));
            };
            w.as_pointer().bind_lvalue()
        }
    });
    assert!(((pw.read()) == 3_i64));
    let m: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(5)),
        Rc::new(RefCell::new(6)),
    )));
    ({
        {
            let (__first, __second) = w
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            {
                let (__lhs, __arg0) = (__first, (*m.borrow()).0.as_pointer().bind_rvalue());
                let __arg0 = __arg0.as_pointer();
                __lhs.write(((__arg0.read()) as i64));
            };
            {
                let (__lhs, __arg0) = (__second, (*m.borrow()).1.as_pointer().bind_rvalue());
                let __arg0 = __arg0.as_pointer();
                __lhs.write(((__arg0.read()) as i64));
            };
            w.as_pointer().bind_lvalue()
        }
    });
    assert!(((pw.read()) == 5_i64));
    ({
        (*({
            {
                let (__first, __second) = p
                    .as_pointer()
                    .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
                assign!(*__first = (*q.borrow()).0);
                assign!(*__second = (*q.borrow()).1);
                p.as_pointer().bind_lvalue()
            }
        })
        .as_pointer()
        .upgrade()
        .deref())
        .1
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer()
    .write(7);
    assert!(
        ((({ (*p.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 7)
            && ((({ (*q.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 4)
    );
    ({
        (*({
            {
                let (__first, __second) = d
                    .as_pointer()
                    .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
                assign!(*__first = RvalueRef((*q.borrow()).0));
                assign!(*__second = RvalueRef((*q.borrow()).1));
                d.as_pointer().bind_lvalue()
            }
        })
        .as_pointer()
        .upgrade()
        .deref())
        .0
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer()
    .write(8);
    assert!(
        ((({ (*d.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 8)
            && ((({ (*d.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 4)
    );
    ({
        (*({
            {
                let (__first, __second) = w
                    .as_pointer()
                    .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
                {
                    let (__lhs, __arg0) = (
                        __first,
                        (*narrow.borrow()).0.as_pointer().bind_lvalue_const(),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __lhs.write(((__arg0.read()) as i64));
                };
                {
                    let (__lhs, __arg0) = (
                        __second,
                        (*narrow.borrow()).1.as_pointer().bind_lvalue_const(),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __lhs.write(((__arg0.read()) as i64));
                };
                w.as_pointer().bind_lvalue()
            }
        })
        .as_pointer()
        .upgrade()
        .deref())
        .1
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer()
    .write(9_i64);
    assert!(
        ((({ (*w.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 3_i64)
            && ((({ (*w.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 9_i64)
    );
    ({
        (*({
            {
                let (__first, __second) = w
                    .as_pointer()
                    .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
                {
                    let (__lhs, __arg0) =
                        (__first, (*narrow.borrow()).0.as_pointer().bind_rvalue());
                    let __arg0 = __arg0.as_pointer();
                    __lhs.write(((__arg0.read()) as i64));
                };
                {
                    let (__lhs, __arg0) =
                        (__second, (*narrow.borrow()).1.as_pointer().bind_rvalue());
                    let __arg0 = __arg0.as_pointer();
                    __lhs.write(((__arg0.read()) as i64));
                };
                w.as_pointer().bind_lvalue()
            }
        })
        .as_pointer()
        .upgrade()
        .deref())
        .0
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer()
    .write(10_i64);
    assert!(
        ((pw.read()) == 10_i64)
            && ((({ (*w.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 4_i64)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
