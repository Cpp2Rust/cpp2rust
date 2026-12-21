extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut x: i32 = (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read());
    assert!((x == 2));
}
pub fn test_1() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(a, (CxxAllocator<i32>), |a| Constructor::construct(
        (a.clone()),
        (CxxVector::get_allocator(
            (v.as_pointer()).bind_lvalue_const()
        ),)
    ));
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(5))).as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )
    ));
    assert!(
        ((CxxVector::size((w.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), (1_usize)).read()) == 5))
    );
}
pub fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut p: Ptr<i32> = CxxVector::data((v.as_pointer()).bind_lvalue());
    p.write(7);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 7));
    p.prefix_inc();
    assert!(((p.read()) == 2));
}
pub fn test_3() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut p: Ptr<i32> = CxxVector::data_const((v.as_pointer()).bind_lvalue_const());
    assert!((((elem!(p, 0).read()) == 1) && ((elem!(p, 2).read()) == 3)));
}
pub fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let r: Ptr<i32> = CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize));
    r.write(8);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 8));
    CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).write(9);
    assert!(((r.read()) == 9));
}
pub fn test_5() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let r: Ptr<i32> = CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize));
    assert!(((r.read()) == 3));
    CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).write(6);
    assert!(((r.read()) == 6));
}
pub fn test_6() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut n: usize = CxxVector::size((v.as_pointer()).bind_lvalue_const());
    assert!((n == 3_usize));
    n = 0_usize;
    n.prefix_dec();
    assert!((n > CxxVector::size((v.as_pointer()).bind_lvalue_const())));
}
pub fn test_7() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut d: isize = {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ),
            temporary!(
                __tmp_3,
                (__tmp_3.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ),
        ) {
            (__tmp_0, __tmp_2) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_0).clone()).bind_lvalue_const(),
                    ((__tmp_2).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
    assert!((d == 3_isize));
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        d = match (
            temporary!(
                __tmp_5,
                (__tmp_5.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ),
            temporary!(
                __tmp_7,
                (__tmp_7.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ),
        ) {
            (__tmp_4, __tmp_6) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_4).clone()).bind_lvalue_const(),
                    ((__tmp_6).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
    assert!((d == (-3_i32 as isize)));
}
pub fn test_8() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it.clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
        .as_pointer()
        .write(5);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 5));
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 2)
    );
    {
        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
        AdditionAssignment::addition_assignment(
            (it.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (__tmp_8.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
pub fn test_9() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it.clone()).write(
        CxxVector::begin_const((v.as_pointer()).bind_lvalue_const())
    ));
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 1)
    );
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 2)
    );
    {
        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
        AdditionAssignment::addition_assignment(
            (it.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (__tmp_9.as_pointer())
                        .write(CxxVector::end_const((v.as_pointer()).bind_lvalue_const()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_9() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
