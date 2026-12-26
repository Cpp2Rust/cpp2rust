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
    object!(p1, ((Value<f64>, Value<i32>)), |p1| (p1.clone()).write((
        Rc::new(RefCell::new((1 as f64))),
        Rc::new(RefCell::new((2)))
    )));
    assert!(({ ((*(*p1.borrow()).0.borrow()) == 1_f64) }));
    assert!(({ ((*(*p1.borrow()).1.borrow()) == 2) }));
    object!(p2, ((Value<f64>, Value<i32>)), |p2| (p2.clone()).write((
        Rc::new(RefCell::new((3 as f64))),
        Rc::new(RefCell::new((4)))
    )));
    assert!(({ ((*(*p2.borrow()).0.borrow()) == 3_f64) }));
    assert!(({ ((*(*p2.borrow()).1.borrow()) == 4) }));
    object!(p3, ((Value<f64>, Value<i32>)), |p3| {
        temporary!(__tmp_0: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct(
            (p3.clone()),
            ((temporary!(
                __tmp_0,
                (__tmp_0.as_pointer())
                    .write((Rc::new(RefCell::new((5))), Rc::new(RefCell::new((6)))))
            ))
            .bind_rvalue(),),
        )
    });
    assert!(({ ((*(*p3.borrow()).0.borrow()) == 5_f64) }));
    assert!(({ ((*(*p3.borrow()).1.borrow()) == 6) }));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    let mut n: u32 = 2_u32;
    object!(
        const_ptr_pairs,
        (CxxVector<(Value<Ptr<i32>>, Value<u64>)>),
        |const_ptr_pairs| Constructor::construct((const_ptr_pairs.clone()), ((1_usize),))
    );
    {
        temporary!(__tmp_2: Value<(Value<Ptr< i32 >>, Value<u32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_2,
            (__tmp_2.as_pointer()).write((
                Rc::new(RefCell::new((arr.decay().offset((1) as isize)))),
                Rc::new(RefCell::new((n)))
            ))
        ),)
        {
            (__tmp_1,) => AssignableFrom::assign_from(
                (CxxVector::element((const_ptr_pairs.as_pointer()).bind_lvalue(), (0_usize)))
                    .bind_lvalue(),
                ((__tmp_1).clone()).bind_rvalue(),
            )
            .as_pointer(),
        }
    };
    assert!(
        ({
            (((*(*CxxVector::element((const_ptr_pairs.as_pointer()).bind_lvalue(), (0_usize))
                .upgrade()
                .deref())
            .0
            .borrow())
            .read())
                == 2)
                && ((*(*CxxVector::element(
                    (const_ptr_pairs.as_pointer()).bind_lvalue(),
                    (0_usize),
                )
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2_u64)
        })
    );
    object!(p, ((Value<i32>, Value<i32>)), |p| (p.clone())
        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((2))))));
    object!(q, ((Value<i32>, Value<i32>)), |q| (q.clone())
        .write((Rc::new(RefCell::new((3))), Rc::new(RefCell::new((4))))));
    let mut f: Ptr<i32> = ((*p.borrow()).0.as_pointer());
    CopyAssignable::copy_assign(
        (p.as_pointer()).bind_lvalue(),
        (q.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(((f.read()) == 3));
    let alias: Ptr<(Value<i32>, Value<i32>)> = p.as_pointer();
    CopyAssignable::copy_assign(
        (p.as_pointer()).bind_lvalue(),
        ((alias).clone()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(((f.read()) == 3));
    object!(a, ((Value<i32>, Value<i32>)), |a| (a.clone())
        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((2))))));
    let mut pa: Ptr<i32> = ((*a.borrow()).0.as_pointer());
    object!(b, ((Value<i32>, Value<i32>)), |b| Constructor::construct(
        (b.clone()),
        ((a.as_pointer()).bind_rvalue(),)
    ));
    pa.write(9);
    assert!(({ ((*(*b.borrow()).0.borrow()) == 1) }));
    assert!(({ ((*(*a.borrow()).0.borrow()) == 9) }));
    object!(d, ((Value<i32>, Value<i32>)), |d| (d.clone())
        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((2))))));
    object!(s, ((Value<i32>, Value<i32>)), |s| (s.clone())
        .write((Rc::new(RefCell::new((3))), Rc::new(RefCell::new((4))))));
    let mut pd: Ptr<i32> = ((*d.borrow()).0.as_pointer());
    let mut ps: Ptr<i32> = ((*s.borrow()).0.as_pointer());
    MoveAssignable::move_assign(
        (d.as_pointer()).bind_lvalue(),
        (s.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(((pd.read()) == 3));
    ps.write(5);
    assert!(({ ((*(*d.borrow()).0.borrow()) == 3) }));
    assert!(({ ((*(*s.borrow()).0.borrow()) == 5) }));
    object!(w, ((Value<i64>, Value<i64>)), |w| (w.clone()).write((
        Rc::new(RefCell::new((1 as i64))),
        Rc::new(RefCell::new((2 as i64)))
    )));
    object!(narrow, ((Value<i32>, Value<i32>)), |narrow| (narrow
        .clone())
    .write((Rc::new(RefCell::new((3))), Rc::new(RefCell::new((4))))));
    let mut pw: Ptr<i64> = ((*w.borrow()).0.as_pointer());
    AssignableFrom::assign_from(
        (w.as_pointer()).bind_lvalue(),
        (narrow.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(((pw.read()) == 3_i64));
    object!(m, ((Value<i32>, Value<i32>)), |m| (m.clone())
        .write((Rc::new(RefCell::new((5))), Rc::new(RefCell::new((6))))));
    AssignableFrom::assign_from(
        (w.as_pointer()).bind_lvalue(),
        (m.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(((pw.read()) == 5_i64));
    (*(*CopyAssignable::copy_assign(
        (p.as_pointer()).bind_lvalue(),
        (q.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer()
    .upgrade()
    .deref())
    .1
    .borrow_mut()) = 7;
    assert!(({ ((*(*p.borrow()).1.borrow()) == 7) && ((*(*q.borrow()).1.borrow()) == 4) }));
    (*(*MoveAssignable::move_assign(
        (d.as_pointer()).bind_lvalue(),
        (q.as_pointer()).bind_rvalue(),
    )
    .as_pointer()
    .upgrade()
    .deref())
    .0
    .borrow_mut()) = 8;
    assert!(({ ((*(*d.borrow()).0.borrow()) == 8) && ((*(*d.borrow()).1.borrow()) == 4) }));
    (*(*AssignableFrom::assign_from(
        (w.as_pointer()).bind_lvalue(),
        (narrow.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer()
    .upgrade()
    .deref())
    .1
    .borrow_mut()) = 9_i64;
    assert!(({ ((*(*w.borrow()).0.borrow()) == 3_i64) && ((*(*w.borrow()).1.borrow()) == 9_i64) }));
    (*(*AssignableFrom::assign_from(
        (w.as_pointer()).bind_lvalue(),
        (narrow.as_pointer()).bind_rvalue(),
    )
    .as_pointer()
    .upgrade()
    .deref())
    .0
    .borrow_mut()) = 10_i64;
    assert!(({ ((pw.read()) == 10_i64) && ((*(*w.borrow()).1.borrow()) == 4_i64) }));
    object!(pairs, (CxxVector<(Value<i32>, Value<i32>)>), |pairs| {
        temporary!(__tmp_3: Value<Box<[ (Value<i32>, Value<i32>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::construct(
            (pairs.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_3, {
                    (__tmp_3.as_pointer().decay().offset(0))
                        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((2)))));
                    (__tmp_3.as_pointer().decay().offset(1))
                        .write((Rc::new(RefCell::new((3))), Rc::new(RefCell::new((4)))));
                })
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let mut first: Ptr<i32> =
        ((*CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
            .upgrade()
            .deref())
        .0
        .as_pointer());
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (pairs.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_4,
                    Constructor::construct(
                        (__tmp_4.as_pointer()),
                        ((temporary!(
                            __tmp_5,
                            (__tmp_5.as_pointer())
                                .write(CxxVector::begin((pairs.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(
        ({
            ((first.read()) == 3)
                && ((*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow())
                    == 4)
        })
    );
    first.write(5);
    assert!(
        ({
            ((*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
                .upgrade()
                .deref())
            .0
            .borrow())
                == 5)
        })
    );
    object!(left, ((Value<i32>, Value<i32>)), |left| (left.clone())
        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((2))))));
    object!(right, ((Value<i32>, Value<i32>)), |right| (right.clone())
        .write((Rc::new(RefCell::new((3))), Rc::new(RefCell::new((4))))));
    let mut pl: Ptr<i32> = ((*left.borrow()).0.as_pointer());
    let mut pr: Ptr<i32> = ((*right.borrow()).0.as_pointer());
    swap(
        (left.as_pointer()).bind_lvalue(),
        (right.as_pointer()).bind_lvalue(),
    );
    assert!((((pl.read()) == 3) && ((pr.read()) == 1)));
    assert!(({ ((*(*left.borrow()).1.borrow()) == 4) && ((*(*right.borrow()).1.borrow()) == 2) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
