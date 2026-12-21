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
        Constructor::construct((v.clone()), ())
    });
    CxxVector::emplace_back::<OrphanRuleMarker, _>((v.as_pointer()).bind_lvalue(), ());
    CxxVector::emplace_back::<OrphanRuleMarker, _>((v.as_pointer()).bind_lvalue(), ());
    object!(row, (CxxVector<Vec<i8>>), |row| Constructor::construct(
        (row.clone()),
        ()
    ));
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
    CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))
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
    CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))
        .with_mut(|__v: &mut Vec<CxxVector<Vec<i8>>>| __v.push(({ (*row.borrow()).clone() })));
    deque_emplace_back::<CxxVector<Vec<i8>>, CxxAllocator<CxxVector<Vec<i8>>>, OrphanRuleMarker, _>(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).bind_lvalue(),
        (),
    );
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ({
                match (CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (1_usize),
                ),)
                {
                    (__tmp_3,) => {
                        let __n = (*__tmp_3.upgrade().deref()).len() - 1;
                        __tmp_3.decay().offset((__n) as isize)
                    }
                }
            })
            .bind_lvalue(),
            (temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    let mut r = ({
                        (*CxxVector::element(
                            (match (CxxVector::element(
                                (v.as_pointer()).bind_lvalue(),
                                (0_usize),
                            ),)
                            {
                                (__tmp_5,) => __tmp_5.decay(),
                            })
                            .bind_lvalue(),
                            (1_usize),
                        )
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
            (match (CxxVector::element(
                (v.as_pointer()).bind_lvalue(),
                (0_usize)
            ),)
            {
                (__tmp_6,) => {
                    __tmp_6.decay()
                }
            })
            .bind_lvalue_const()
        ) == 2_usize)
    );
    assert!(
        ({
            (CxxVector::size(
                (match (CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (1_usize),
                ),)
                {
                    (__tmp_7,) => __tmp_7.decay(),
                })
                .bind_lvalue_const(),
            ) == 3_usize)
                && (match (CxxVector::element(
                    (match (CxxVector::element(
                        (v.as_pointer()).bind_lvalue(),
                        (1_usize),
                    ),)
                    {
                        (__tmp_9,) => __tmp_9.decay(),
                    })
                    .bind_lvalue(),
                    (2_usize),
                ),)
                {
                    (__tmp_8,) => (Ptr::<i8>::from_string_literal(b"def")).with_c_str(|__s| {
                        (*__tmp_8.upgrade().deref())
                            [..(*__tmp_8.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })
        })
    );
    assert!(
        ({
            match (CxxVector::element(
                ({
                    match (CxxVector::element(
                        (v.as_pointer()).bind_lvalue(),
                        (1_usize),
                    ),)
                    {
                        (__tmp_11,) => {
                            let __n = (*__tmp_11.upgrade().deref()).len() - 1;
                            __tmp_11.decay().offset((__n) as isize)
                        }
                    }
                })
                .bind_lvalue(),
                (0_usize),
            ),)
            {
                (__tmp_10,) => (Ptr::<i8>::from_string_literal(b"bcx")).with_c_str(|__s| {
                    (*__tmp_10.upgrade().deref())
                        [..(*__tmp_10.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
    object!(copy, (CxxVector<Vec<CxxVector<Vec<i8>>>>), |copy| {
        Constructor::construct((copy.clone()), ((v.as_pointer()).bind_lvalue_const(),))
    });
    {
        temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            CxxVector::element(
                (match (CxxVector::element(
                    (copy.as_pointer()).bind_lvalue(),
                    (0_usize),
                ),)
                {
                    (__tmp_13,) => __tmp_13.decay(),
                })
                .bind_lvalue(),
                (0_usize),
            ),
            temporary!(
                __tmp_15 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ),
        ) {
            (__tmp_12, __tmp_14) => __tmp_12.with_mut(|__b0| {
                (*__b0) = (__tmp_14.with_mut(|__v| std::mem::replace(__v, vec![0])));
            }),
        }
    };
    match (CxxVector::element(
        (match (CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            (0_usize),
        ),)
        {
            (__tmp_17,) => __tmp_17.decay(),
        })
        .bind_lvalue(),
        (1_usize),
    ),)
    {
        (__tmp_16,) => {
            if (0_usize) >= (*__tmp_16.upgrade().deref()).len() - 1 {
                panic!("out of bounds access")
            }
            __tmp_16.decay().offset((0_usize) as isize)
        }
    }
    .write(('B' as i8));
    assert!(
        ({
            (match (CxxVector::element(
                (match (CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (0_usize),
                ),)
                {
                    (__tmp_19,) => __tmp_19.decay(),
                })
                .bind_lvalue(),
                (0_usize),
            ),)
            {
                (__tmp_18,) => (Ptr::<i8>::from_string_literal(b"a")).with_c_str(|__s| {
                    (*__tmp_18.upgrade().deref())
                        [..(*__tmp_18.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }) && (match (CxxVector::element(
                (match (CxxVector::element(
                    (copy.as_pointer()).bind_lvalue(),
                    (0_usize),
                ),)
                {
                    (__tmp_21,) => __tmp_21.decay(),
                })
                .bind_lvalue(),
                (0_usize),
            ),)
            {
                (__tmp_20,) => (Ptr::<i8>::from_string_literal(b"z")).with_c_str(|__s| {
                    (*__tmp_20.upgrade().deref())
                        [..(*__tmp_20.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        })
    );
    assert!(
        ({
            (match (CxxVector::element(
                (match (CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (0_usize),
                ),)
                {
                    (__tmp_23,) => __tmp_23.decay(),
                })
                .bind_lvalue(),
                (1_usize),
            ),)
            {
                (__tmp_22,) => (Ptr::<i8>::from_string_literal(b"Bc")).with_c_str(|__s| {
                    (*__tmp_22.upgrade().deref())
                        [..(*__tmp_22.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }) && (match (CxxVector::element(
                (match (CxxVector::element(
                    (copy.as_pointer()).bind_lvalue(),
                    (0_usize),
                ),)
                {
                    (__tmp_25,) => __tmp_25.decay(),
                })
                .bind_lvalue(),
                (1_usize),
            ),)
            {
                (__tmp_24,) => (Ptr::<i8>::from_string_literal(b"bc")).with_c_str(|__s| {
                    (*__tmp_24.upgrade().deref())
                        [..(*__tmp_24.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
        })
    );
    CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))
        .with_mut(|__v: &mut Vec<CxxVector<Vec<i8>>>| __v.remove(0));
    assert!(
        ({
            match (CxxVector::element(
                (match (CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    (1_usize),
                ),)
                {
                    (__tmp_27,) => __tmp_27.decay(),
                })
                .bind_lvalue(),
                (0_usize),
            ),)
            {
                (__tmp_26,) => (Ptr::<i8>::from_string_literal(b"bcx")).with_c_str(|__s| {
                    (*__tmp_26.upgrade().deref())
                        [..(*__tmp_26.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
    assert!(
        (CxxVector::size(
            (match (CxxVector::element(
                (copy.as_pointer()).bind_lvalue(),
                (1_usize)
            ),)
            {
                (__tmp_28,) => {
                    __tmp_28.decay()
                }
            })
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
    let r: Ptr<i32> = d.decay();
    r.write(5);
    let c: Ptr<i32> = {
        let __n = (*d.borrow()).len() - 1;
        d.decay().offset((__n) as isize)
    };
    assert!((((d.decay().read()) == 5) && ((c.read()) == 2)));
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<CxxVector<Vec<i8>>>>, (), OrphanRuleMarker>
    for Vec<CxxVector<Vec<i8>>>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<CxxVector<Vec<i8>>>>>,
        p: Ptr<Vec<CxxVector<Vec<i8>>>>,
        __args: (),
    ) {
        let () = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<CxxVector<Vec<i8>>>>();
            (__p.clone()).write(Vec::new());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<CxxVector<Vec<i8>>>, (), OrphanRuleMarker>
    for CxxVector<Vec<i8>>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<Vec<i8>>>>,
        p: Ptr<CxxVector<Vec<i8>>>,
        __args: (),
    ) {
        let () = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<Vec<i8>>>();
            Constructor::construct((__p.clone()), ());
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
