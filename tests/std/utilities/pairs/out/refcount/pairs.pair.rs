extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(
        source,
        ((Value<Option<Value<i32>>>, Value<i32>)),
        |source| (source.clone()).write((
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Option<Value<i32>>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((Ptr::alloc(1)).to_owned_opt());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            )),
            Rc::new(RefCell::new((2)))
        ))
    );
    object!(
        target,
        ((Value<Option<Value<i32>>>, Value<i32>)),
        |target| {
            MoveConstructible::move_constructor(
                (target.clone()).with(|__p| __p.0.as_pointer()),
                (*source.borrow()).0.as_pointer().bind_rvalue(),
            );
            MoveConstructible::move_constructor(
                (target.clone()).with(|__p| __p.1.as_pointer()),
                (*source.borrow()).1.as_pointer().bind_rvalue(),
            );
        }
    );
    assert!(((({ (*(*target.borrow()).0.borrow()).as_pointer() }).read()) == 1));
    assert!(({ ((*(*target.borrow()).1.borrow()) == 2) }));
    assert!(({ (*(*source.borrow()).0.borrow()).is_none() }));
    assert!(({ ((*(*source.borrow()).1.borrow()) == 2) }));
}
pub fn test_1() {
    object!(owner, (Option<Value<i32>>), |owner| (owner.clone())
        .write((Ptr::alloc(3)).to_owned_opt()));
    object!(moved, ((Value<Option<Value<i32>>>, Value<i32>)), |moved| {
        (moved.clone()).write((
            Rc::new(RefCell::new((cpp_move!(owner.as_pointer())))),
            Rc::new(RefCell::new((1))),
        ))
    });
    assert!((({ (*owner.borrow()).as_pointer() }).is_null()));
    assert!(((({ (*(*moved.borrow()).0.borrow()).as_pointer() }).read()) == 3));
    assert!(({ ((*(*moved.borrow()).1.borrow()) == 1) }));
    object!(text, (Vec<i8>), |text| {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        (text.clone()).write(__bytes)
    });
    object!(moved_text, ((Value<Vec<i8>>, Value<i32>)), |moved_text| {
        (moved_text.clone()).write((
            Rc::new(RefCell::new(
                (text
                    .as_pointer()
                    .with_mut(|__v| std::mem::replace(__v, vec![0]))),
            )),
            Rc::new(RefCell::new((2))),
        ))
    });
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"abc")).with_c_str(|__s| {
                (*(*moved_text.borrow()).0.borrow())
                    [..(*(*moved_text.borrow()).0.borrow()).len().saturating_sub(1)]
                    == *__s
            })
        })
    );
    object!(values, (CxxVector<i32>), |values| Constructor::constructor(
        (values.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(7))).as_pointer()).bind_lvalue_const()
        )
    ));
    object!(copied, ((Value<CxxVector<i32>>, Value<i32>)), |copied| {
        (copied.clone()).write((
            Rc::new(RefCell::new(({ (*values.borrow()).clone() }))),
            Rc::new(RefCell::new((3))),
        ))
    });
    assert!((CxxVector::size((values.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        ((CxxVector::size(({ (*copied.borrow()).0.as_pointer() }).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element(
                ({ (*copied.borrow()).0.as_pointer() }).bind_lvalue(),
                (1_usize)
            )
            .read())
                == 7))
    );
    let referent: Value<i32> = Rc::new(RefCell::new(5));
    object!(
        bound,
        ((Value<LvalueRef<Const<i32>>>, Value<i8>)),
        |bound| (bound.clone()).write((
            Rc::new(RefCell::new((referent.as_pointer()).bind_lvalue_const())),
            Rc::new(RefCell::new(('c' as i8)))
        ))
    );
    (*referent.borrow_mut()) = 6;
    assert!(({ (((*bound.borrow()).0.borrow().as_pointer().read()) == 6) }));
    assert!(
        ({
            ({ ((*bound.borrow()).0.borrow().as_pointer()).clone() } == { (referent.as_pointer()) })
        })
    );
    assert!(({ (((*(*bound.borrow()).1.borrow()) as i32) == (('c' as i8) as i32)) }));
}
pub fn test_2() {
    object!(
        source,
        ((Value<i32>, Value<Option<Value<i32>>>)),
        |source| (source.clone()).write((
            Rc::new(RefCell::new((0))),
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Option<Value<i32>>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((Ptr::alloc(81)).to_owned_opt());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            ))
        ))
    );
    let mut original: Ptr<i32> = ({ (*(*source.borrow()).1.borrow()).as_pointer() });
    object!(
        converted,
        ((Value<i64>, Value<Option<Value<i32>>>)),
        |converted| {
            {
                let (__return, (__arg0,)) = (
                    (converted.clone()).with(|__p| __p.0.as_pointer()),
                    ((*source.borrow()).0.as_pointer().bind_rvalue(),),
                );
                let __arg0 = __arg0.as_pointer();
                __return.write(((__arg0.read()) as i64));
            };
            {
                let (__return, (__arg0,)) = (
                    (converted.clone()).with(|__p| __p.1.as_pointer()),
                    ((*source.borrow()).1.as_pointer().bind_rvalue(),),
                );
                let __arg0 = __arg0.as_pointer();
                (__return.clone())
                    .write(__arg0.with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
            };
        }
    );
    assert!(({ ((*(*converted.borrow()).0.borrow()) == 0_i64) }));
    assert!(({ ({ (*(*converted.borrow()).1.borrow()).as_pointer() }) } == { (original).clone() }));
    assert!(((({ (*(*converted.borrow()).1.borrow()).as_pointer() }).read()) == 81));
    assert!((({ (*(*source.borrow()).1.borrow()).as_pointer() }).is_null()));
}
pub fn test_3() {
    object!(
        source,
        ((Value<i32>, Value<Option<Value<i32>>>)),
        |source| (source.clone()).write((
            Rc::new(RefCell::new((4))),
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Option<Value<i32>>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((Ptr::alloc(9)).to_owned_opt());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            ))
        ))
    );
    let mut original: Ptr<i32> = ({ (*(*source.borrow()).1.borrow()).as_pointer() });
    object!(
        target,
        ((Value<i64>, Value<Option<Value<i32>>>)),
        |target| DefaultConstructible::default_constructor((target.clone()))
    );
    {
        {
            let (__lhs, __arg0) = (
                (*target.borrow()).0.as_pointer(),
                (*source.borrow()).0.as_pointer().bind_rvalue(),
            );
            let __arg0 = __arg0.as_pointer();
            __lhs.write(((__arg0.read()) as i64));
        };
        {
            let (__lhs, __arg0) = (
                (*target.borrow()).1.as_pointer(),
                (*source.borrow()).1.as_pointer().bind_rvalue(),
            );
            let __arg0 = __arg0.as_pointer();
            __lhs.with_mut(|__b0| {
                (*__b0) = __arg0.with_mut(|__v: &mut Option<Value<i32>>| __v.take());
            });
        };
    };
    assert!(({ ((*(*target.borrow()).0.borrow()) == 4_i64) }));
    assert!(({ ({ (*(*target.borrow()).1.borrow()).as_pointer() }) } == { (original).clone() }));
    assert!(((({ (*(*target.borrow()).1.borrow()).as_pointer() }).read()) == 9));
    assert!((({ (*(*source.borrow()).1.borrow()).as_pointer() }).is_null()));
}
pub fn test_4() {
    object!(a, ((Value<i32>, Value<i32>)), |a| (a.clone())
        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((2))))));
    object!(b, ((Value<i32>, Value<i32>)), |b| (b.clone())
        .write((Rc::new(RefCell::new((1))), Rc::new(RefCell::new((3))))));
    object!(c, ((Value<i32>, Value<i32>)), |c| (c.clone())
        .write((Rc::new(RefCell::new((2))), Rc::new(RefCell::new((0))))));
    assert!(
        (!(Cpp17EqualityComparable::is_equal(
            (*a.borrow()).0.as_pointer().bind_lvalue_const(),
            (*b.borrow()).0.as_pointer().bind_lvalue_const(),
        ) && Cpp17EqualityComparable::is_equal(
            (*a.borrow()).1.as_pointer().bind_lvalue_const(),
            (*b.borrow()).1.as_pointer().bind_lvalue_const(),
        )))
    );
    assert!(
        ({
            !(!(Cpp17EqualityComparable::is_equal(
                (*a.borrow()).0.as_pointer().bind_lvalue_const(),
                (*a.borrow()).0.as_pointer().bind_lvalue_const(),
            ) && Cpp17EqualityComparable::is_equal(
                (*a.borrow()).1.as_pointer().bind_lvalue_const(),
                (*a.borrow()).1.as_pointer().bind_lvalue_const(),
            )))
        })
    );
    assert!(
        (LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (!LessThanComparable::is_less(
            (c.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
    let mut ordered: bool = (LessThanComparable::is_less(
        (a.as_pointer()).bind_lvalue_const(),
        (b.as_pointer()).bind_lvalue_const(),
    )) && (LessThanComparable::is_less(
        (b.as_pointer()).bind_lvalue_const(),
        (c.as_pointer()).bind_lvalue_const(),
    ));
    assert!((ordered));
}
pub fn test_5() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    object!(to_x, ((Value<LvalueRef<i32>>, Value<i32>)), |to_x| (to_x
        .clone())
    .write((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0)))
    )));
    object!(to_y, ((Value<LvalueRef<i32>>, Value<i32>)), |to_y| (to_y
        .clone())
    .write((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((5)))
    )));
    {
        assign!((*to_x.borrow()).0 = (*to_y.borrow()).0);
        assign!((*to_x.borrow()).1 = (*to_y.borrow()).1);
    };
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ({ ((*to_x.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) }));
    assert!(({ ((*(*to_x.borrow()).1.borrow()) == 5) }));
    (*y.borrow_mut()) = 9;
    assert!(({ (((*to_x.borrow()).0.borrow().as_pointer().read()) == 2) }));
    let u: Value<i32> = Rc::new(RefCell::new(1));
    let v: Value<i32> = Rc::new(RefCell::new(2));
    object!(at_u, ((Value<Ptr<i32>>, Value<i32>)), |at_u| (at_u.clone())
        .write((
            Rc::new(RefCell::new((u.as_pointer()))),
            Rc::new(RefCell::new((0)))
        )));
    object!(at_v, ((Value<Ptr<i32>>, Value<i32>)), |at_v| (at_v.clone())
        .write((
            Rc::new(RefCell::new((v.as_pointer()))),
            Rc::new(RefCell::new((5)))
        )));
    {
        assign!((*at_u.borrow()).0 = (*at_v.borrow()).0);
        assign!((*at_u.borrow()).1 = (*at_v.borrow()).1);
    };
    assert!(({ ((*u.borrow()) == 1) }));
    assert!(({ ({ (*(*at_u.borrow()).0.borrow()).clone() } == { (v.as_pointer()) }) }));
}
pub fn test_6() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    object!(to_x, ((Value<LvalueRef<i32>>, Value<i32>)), |to_x| (to_x
        .clone())
    .write((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0)))
    )));
    object!(to_y, ((Value<LvalueRef<i32>>, Value<i32>)), |to_y| (to_y
        .clone())
    .write((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((5)))
    )));
    {
        assign!((*to_x.borrow()).0 = RvalueRef((*to_y.borrow()).0));
        assign!((*to_x.borrow()).1 = RvalueRef((*to_y.borrow()).1));
    };
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ((*y.borrow()) == 2) }));
    assert!(({ ({ ((*to_x.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) }));
}
pub fn test_7() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    let y: Value<i32> = Rc::new(RefCell::new(4));
    object!(to_x, ((Value<LvalueRef<i32>>, Value<i32>)), |to_x| (to_x
        .clone())
    .write((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0)))
    )));
    object!(to_y, ((Value<LvalueRef<i32>>, Value<i32>)), |to_y| (to_y
        .clone())
    .write((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0)))
    )));
    assert!(
        ({
            Cpp17EqualityComparable::is_equal(
                (*to_x.borrow()).0.as_pointer().bind_lvalue_const(),
                (*to_y.borrow()).0.as_pointer().bind_lvalue_const(),
            ) && Cpp17EqualityComparable::is_equal(
                (*to_x.borrow()).1.as_pointer().bind_lvalue_const(),
                (*to_y.borrow()).1.as_pointer().bind_lvalue_const(),
            )
        })
    );
    (*y.borrow_mut()) = 5;
    assert!(
        (!(Cpp17EqualityComparable::is_equal(
            (*to_x.borrow()).0.as_pointer().bind_lvalue_const(),
            (*to_y.borrow()).0.as_pointer().bind_lvalue_const(),
        ) && Cpp17EqualityComparable::is_equal(
            (*to_x.borrow()).1.as_pointer().bind_lvalue_const(),
            (*to_y.borrow()).1.as_pointer().bind_lvalue_const(),
        )))
    );
}
pub fn test_8() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    object!(to_x, ((Value<LvalueRef<i32>>, Value<i32>)), |to_x| (to_x
        .clone())
    .write((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0)))
    )));
    ({ (*to_x.borrow()).get_value::<0>().as_pointer() })
        .with(|__r| __r.as_pointer())
        .write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    ({ (*to_x.borrow()).get_value::<1>().as_pointer() }).write(3);
    assert!(({ ((*(*to_x.borrow()).1.borrow()) == 3) }));
}
pub fn test_9() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    object!(
        read_only,
        ((Value<LvalueRef<Const<i32>>>, Value<i32>)),
        |read_only| (read_only.clone()).write((
            Rc::new(RefCell::new((x.as_pointer()).bind_lvalue_const())),
            Rc::new(RefCell::new((0)))
        ))
    );
    (*x.borrow_mut()) = 5;
    assert!(({ (((*read_only.borrow()).0.borrow().as_pointer().read()) == 5) }));
    assert!(
        ({ ({ ((*read_only.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) })
    );
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(2));
    object!(owned, ((Value<RvalueRef<i32>>, Value<i32>)), |owned| {
        (owned.clone()).write((
            Rc::new(RefCell::new((x.as_pointer()).bind_rvalue())),
            Rc::new(RefCell::new((0))),
        ))
    });
    (*owned.borrow()).0.borrow().as_pointer().write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    assert!(
        ({ ({ ((*owned.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) })
    );
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    object!(to_a, ((Value<RvalueRef<i32>>, Value<i32>)), |to_a| (to_a
        .clone())
    .write((
        Rc::new(RefCell::new((a.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0)))
    )));
    object!(to_b, ((Value<RvalueRef<i32>>, Value<i32>)), |to_b| (to_b
        .clone())
    .write((
        Rc::new(RefCell::new((b.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0)))
    )));
    {
        assign!((*to_a.borrow()).0 = RvalueRef((*to_b.borrow()).0));
        assign!((*to_a.borrow()).1 = RvalueRef((*to_b.borrow()).1));
    };
    assert!(({ ((*a.borrow()) == 2) }));
    assert!(({ ({ ((*to_a.borrow()).0.borrow().as_pointer()).clone() } == { (a.as_pointer()) }) }));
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
    ({ test_10() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
