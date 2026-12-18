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
    object!(v, (CxxVector<Vec<CxxVector<Vec<i8>>>>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        let __init: Value<Vec<CxxVector<Vec<i8>>>> = Rc::new(RefCell::new(Vec::new()));
        object!(@guard __init);
        CxxVector::emplace_back(
            (v.as_pointer()).bind_lvalue(),
            (RvalueRef::<Vec<CxxVector<Vec<i8>>>>::bind(
                __init.as_pointer(),
            ),),
        )
        .bind_lvalue()
    };
    {
        let __init: Value<Vec<CxxVector<Vec<i8>>>> = Rc::new(RefCell::new(Vec::new()));
        object!(@guard __init);
        CxxVector::emplace_back(
            (v.as_pointer()).bind_lvalue(),
            (RvalueRef::<Vec<CxxVector<Vec<i8>>>>::bind(
                __init.as_pointer(),
            ),),
        )
        .bind_lvalue()
    };
    object!(row, (CxxVector<Vec<i8>>), |row| {
        DefaultConstructible::default_constructor((row.clone()))
    });
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"bc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .with_mut(|__v: &mut Vec<CxxVector<Vec<i8>>>| __v.push(({ (*row.borrow()).clone() })));
    {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"def")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .with_mut(|__v: &mut Vec<CxxVector<Vec<i8>>>| __v.push(({ (*row.borrow()).clone() })));
    match (
        (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue()).as_pointer(),
    ) {
        (__tmp_3,) => {
            let __init: CxxVector<Vec<i8>> = {
                let __v: Value<CxxVector<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                DefaultConstructible::default_constructor((__v.as_pointer()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            (__tmp_3).with_mut(|__v| __v.push(__init));
            let __n = (__tmp_3).with(|__v| __v.len()) - 1;
            (__tmp_3).decay().offset(__n).bind_lvalue()
        }
    };
    {
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ((match (
                (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer(),
            ) {
                (__tmp_4,) => {
                    let __n = (__tmp_4).with(|__v| __v.len()) - 1;
                    (__tmp_4).decay().offset(__n).bind_lvalue()
                }
            })
            .as_pointer())
            .bind_lvalue(),
            (temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    let mut r = ({
                        (*(CxxVector::element(
                            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))
                                .bind_lvalue())
                            .as_pointer())
                            .decay()
                            .bind_lvalue())
                            .as_pointer())
                            .bind_lvalue(),
                            (1_usize),
                        )
                        .bind_lvalue())
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .clone()
                    });
                    r.pop();
                    (Ptr::<i8>::from_string_literal(b"x"))
                        .with_c_str(|__s| r.extend_from_slice(__s));
                    r.push(0);
                    r
                }))
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (CxxVector::size(
            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer())
            .decay()
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 2_usize)
    );
    assert!(
        ({
            (CxxVector::size(
                ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer())
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue_const(),
            ) == 3_usize)
                && (match ((CxxVector::element(
                    ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))
                        .bind_lvalue())
                    .as_pointer())
                    .decay()
                    .bind_lvalue())
                    .as_pointer())
                    .bind_lvalue(),
                    (2_usize),
                )
                .bind_lvalue())
                .as_pointer(),)
                {
                    (__tmp_6,) => (Ptr::<i8>::from_string_literal(b"def")).with_c_str(|__s| {
                        (*__tmp_6.upgrade().deref())
                            [..(*__tmp_6.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })
        })
    );
    assert!(
        ({
            match ((CxxVector::element(
                ((match (
                    (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                        .as_pointer(),
                ) {
                    (__tmp_8,) => {
                        let __n = (__tmp_8).with(|__v| __v.len()) - 1;
                        (__tmp_8).decay().offset(__n).bind_lvalue()
                    }
                })
                .as_pointer())
                .bind_lvalue(),
                (0_usize),
            )
            .bind_lvalue())
            .as_pointer(),)
            {
                (__tmp_7,) => (Ptr::<i8>::from_string_literal(b"bcx")).with_c_str(|__s| {
                    (*__tmp_7.upgrade().deref())
                        [..(*__tmp_7.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
    object!(copy, (CxxVector<Vec<CxxVector<Vec<i8>>>>), |copy| {
        CopyConstructible::copy_constructor((copy.clone()), (v.as_pointer()).bind_lvalue_const())
    });
    {
        temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            (CxxVector::element(
                ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_pointer())
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (0_usize),
            )
            .bind_lvalue())
            .as_pointer(),
            temporary!(
                __tmp_11 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ),
        ) {
            (__tmp_9, __tmp_10) => {
                (__tmp_9).write((__tmp_10.with_mut(|__v| std::mem::replace(__v, vec![0]))));
                ((__tmp_9).clone()).bind_lvalue()
            }
        }
    };
    (match ((CxxVector::element(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer())
        .decay()
        .bind_lvalue())
        .as_pointer())
        .bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_pointer(),)
    {
        (__tmp_12,) => {
            let __n: usize = (0_usize);
            if __n >= (__tmp_12).with(|__v| __v.len()) - 1 {
                panic!("out of bounds access")
            }
            (__tmp_12).decay().offset(__n).bind_lvalue()
        }
    })
    .as_pointer()
    .write(('B' as i8));
    assert!(
        ({
            (match ((CxxVector::element(
                ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer())
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (0_usize),
            )
            .bind_lvalue())
            .as_pointer(),)
            {
                (__tmp_13,) => (Ptr::<i8>::from_string_literal(b"a")).with_c_str(|__s| {
                    (*__tmp_13.upgrade().deref())
                        [..(*__tmp_13.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }) && (match ((CxxVector::element(
                ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_pointer())
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (0_usize),
            )
            .bind_lvalue())
            .as_pointer(),)
            {
                (__tmp_14,) => (Ptr::<i8>::from_string_literal(b"z")).with_c_str(|__s| {
                    (*__tmp_14.upgrade().deref())
                        [..(*__tmp_14.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        })
    );
    assert!(
        ({
            (match ((CxxVector::element(
                ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer())
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (1_usize),
            )
            .bind_lvalue())
            .as_pointer(),)
            {
                (__tmp_15,) => (Ptr::<i8>::from_string_literal(b"Bc")).with_c_str(|__s| {
                    (*__tmp_15.upgrade().deref())
                        [..(*__tmp_15.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }) && (match ((CxxVector::element(
                ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_pointer())
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (1_usize),
            )
            .bind_lvalue())
            .as_pointer(),)
            {
                (__tmp_16,) => (Ptr::<i8>::from_string_literal(b"bc")).with_c_str(|__s| {
                    (*__tmp_16.upgrade().deref())
                        [..(*__tmp_16.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        })
    );
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .with_mut(|__v: &mut Vec<CxxVector<Vec<i8>>>| __v.remove(0));
    assert!(
        ({
            match ((CxxVector::element(
                ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer())
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (0_usize),
            )
            .bind_lvalue())
            .as_pointer(),)
            {
                (__tmp_17,) => (Ptr::<i8>::from_string_literal(b"bcx")).with_c_str(|__s| {
                    (*__tmp_17.upgrade().deref())
                        [..(*__tmp_17.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
    assert!(
        (CxxVector::size(
            ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer())
            .decay()
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!((CxxVector::size((row.as_pointer()).bind_lvalue_const()) == 3_usize));
    let d: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let _dtor_d = std::mem::DropGuard::new(d.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    (*d.borrow_mut()).push((first));
    (*d.borrow_mut()).push((last));
    let r: Ptr<i32> = ((d.as_pointer()).decay().bind_lvalue()).as_pointer();
    r.write(5);
    let c: Ptr<i32> = ({
        let __n = (d.as_pointer()).with(|__v| __v.len()) - 1;
        (d.as_pointer()).decay().offset(__n).bind_lvalue()
    })
    .as_pointer();
    assert!(
        (((((d.as_pointer()).decay().bind_lvalue()).as_pointer().read()) == 5)
            && ((c.read()) == 2))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
