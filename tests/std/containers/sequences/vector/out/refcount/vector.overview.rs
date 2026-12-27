extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut x: i32 = ((v).element((1_usize)).read());
    assert!((x == 2));
}
pub fn test_1() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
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
    object!(mut w, (CxxVector<i32>), |w| CxxVector::construct(
        (w),
        ((2_usize), (5), (a.as_pointer()).bind_lvalue_const())
    ));
    assert!((((w).size() == 2_usize) && (((w).element((1_usize)).read()) == 5)));
}
pub fn test_2() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut p: Ptr<i32> = (v).data();
    p.write(7);
    assert!((((v).element((0_usize)).read()) == 7));
    p.prefix_inc();
    assert!(((p.read()) == 2));
}
pub fn test_3() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut p: Ptr<i32> = (v).data();
    assert!((((elem!(p, 0).read()) == 1) && ((elem!(p, 2).read()) == 3)));
}
pub fn test_4() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let r: Ptr<i32> = (v).element((1_usize));
    r.write(8);
    assert!((((v).element((1_usize)).read()) == 8));
    (v).element((1_usize)).write(9);
    assert!(((r.read()) == 9));
}
pub fn test_5() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let r: Ptr<i32> = (v).element((2_usize));
    assert!(((r.read()) == 3));
    (v).element((2_usize)).write(6);
    assert!(((r.read()) == 6));
}
pub fn test_6() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut n: usize = (v).size();
    assert!((n == 3_usize));
    n = 0_usize;
    n.prefix_dec();
    assert!((n > (v).size()));
}
pub fn test_7() {
    let mut d: isize = 0_isize;
    d.prefix_dec();
    assert!((d < 0_isize));
    d = 3_isize;
    assert!((d == 3_isize));
}
pub fn test_8() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
    (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
        .as_pointer()
        .write(5);
    assert!((((v).element((0_usize)).read()) == 5));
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
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
}
pub fn test_9() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .const_cast()
            .read())
            == 1)
    );
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .const_cast()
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
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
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
