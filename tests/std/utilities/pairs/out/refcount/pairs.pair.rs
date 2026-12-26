extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let source: Value<(Value<Option<Value<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(((Ptr::alloc(1)).to_owned_opt()))),
        Rc::new(RefCell::new((2))),
    )));
    let _dtor_source = DestroyGuard::new(&source);
    object!(
        target,
        ((Value<Option<Value<i32>>>, Value<i32>)),
<<<<<<< HEAD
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
=======
        |target| Constructor::construct((target.clone()), ((source.as_pointer()).bind_rvalue(),))
>>>>>>> master
    );
    assert!(
        ((({
            (*({ (*target.borrow()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .upgrade()
                .deref())
            .as_pointer()
            .bind_lvalue()
        })
        .as_pointer()
        .read())
            == 1)
    );
    assert!(
        ((({ (*target.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        ({
            (*({ (*source.borrow()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .upgrade()
                .deref())
            .is_none()
        })
    );
    assert!(
        ((({ (*source.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 2)
    );
}
pub fn test_1() {
    let owner: Value<Option<Value<i32>>> = Rc::new(RefCell::new((Ptr::alloc(3)).to_owned_opt()));
    let _dtor_owner = DestroyGuard::new(&owner);
    let moved: Value<(Value<Option<Value<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((cpp_move!(owner.as_pointer())))),
        Rc::new(RefCell::new((1))),
    )));
<<<<<<< HEAD
    let _dtor_moved = std::mem::DropGuard::new(moved.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
<<<<<<< HEAD
    assert!(({ (*owner.borrow()).as_pointer() }).is_null());
    assert!(
        ((({
            (*({ (*moved.borrow()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .upgrade()
                .deref())
            .as_pointer()
            .bind_lvalue()
        })
        .as_pointer()
        .read())
            == 3)
    );
    assert!(
        ((({ (*moved.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 1)
    );
=======
=======
    let _dtor_moved = DestroyGuard::new(&moved);
>>>>>>> master
    assert!((({ (*owner.borrow()).as_pointer() }).is_null()));
    assert!(((({ (*(*moved.borrow()).0.borrow()).as_pointer() }).read()) == 3));
    assert!(({ ((*(*moved.borrow()).1.borrow()) == 1) }));
>>>>>>> master
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    let moved_text: Value<(Value<Vec<i8>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            (text
                .as_pointer()
                .with_mut(|__v| std::mem::replace(__v, vec![0]))),
        )),
        Rc::new(RefCell::new((2))),
    )));
    let _dtor_moved_text = DestroyGuard::new(&moved_text);
    assert!(
        ({
<<<<<<< HEAD
            Ptr::<i8>::from_string_literal(b"abc").with_c_str(|__s| {
                (*({ (*moved_text.borrow()).0.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .upgrade()
                    .deref())[..(*({ (*moved_text.borrow()).0.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .upgrade()
                    .deref())
                .len()
                .saturating_sub(1)]
=======
            (Ptr::<i8>::from_string_literal(b"abc")).with_c_str(|__s| {
                (*(*moved_text.borrow()).0.borrow())
                    [..(*(*moved_text.borrow()).0.borrow()).len().saturating_sub(1)]
>>>>>>> master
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
    let copied: Value<(Value<CxxVector<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ (*values.borrow()).clone() }))),
        Rc::new(RefCell::new((3))),
    )));
    let _dtor_copied = DestroyGuard::new(&copied);
    assert!((CxxVector::size((values.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
<<<<<<< HEAD
        (CxxVector::size(
            (({ (*copied.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                .bind_lvalue_const()
        ) == 2_usize)
            && (((CxxVector::element(
                (({ (*copied.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                    .bind_lvalue(),
                1_usize
=======
        ((CxxVector::size(({ (*copied.borrow()).0.as_pointer() }).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element(
                ({ (*copied.borrow()).0.as_pointer() }).bind_lvalue(),
                (1_usize)
>>>>>>> master
            )
            .bind_lvalue())
            .as_pointer()
            .read())
                == 7))
    );
    let referent: Value<i32> = Rc::new(RefCell::new(5));
    let bound: Value<(Value<LvalueRef<Const<i32>>>, Value<i8>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((referent.as_pointer()).bind_lvalue_const())),
        Rc::new(RefCell::new(('c' as i8))),
    )));
    (*referent.borrow_mut()) = 6;
    assert!(
        ((({ (*bound.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 6)
    );
    assert!(
        ({ (({ (*bound.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer()) } == {
            (referent.as_pointer())
        })
    );
    assert!(
        (((({ (*bound.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read()) as i32)
            == (('c' as i8) as i32))
    );
}
pub fn test_2() {
    let source: Value<(Value<i32>, Value<Option<Value<i32>>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((0))),
        Rc::new(RefCell::new(((Ptr::alloc(81)).to_owned_opt()))),
    )));
<<<<<<< HEAD
    let _dtor_source = std::mem::DropGuard::new(source.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
<<<<<<< HEAD
    });
    let mut original: Ptr<i32> = ({
        (*({ (*source.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .upgrade()
            .deref())
        .as_pointer()
=======
>>>>>>> master
    });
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
                __return.write(__arg0.with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
            };
        }
=======
    let _dtor_source = DestroyGuard::new(&source);
    let mut original: Ptr<i32> = ({ (*(*source.borrow()).1.borrow()).as_pointer() });
    object!(
        converted,
        ((Value<i64>, Value<Option<Value<i32>>>)),
        |converted| Constructor::construct(
            (converted.clone()),
            ((source.as_pointer()).bind_rvalue(),)
        )
>>>>>>> master
    );
<<<<<<< HEAD
    assert!(
        ((({ (*converted.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 0_i64)
    );
    assert!(
        ({
            ({
                (*({ (*converted.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .upgrade()
                    .deref())
                .as_pointer()
            })
        } == { (original).clone() })
    );
    assert!(
        ((({
            (*({ (*converted.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .upgrade()
                .deref())
            .as_pointer()
            .bind_lvalue()
        })
        .as_pointer()
        .read())
            == 81)
    );
    assert!(
        ({
            (*({ (*source.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .upgrade()
                .deref())
            .as_pointer()
        })
        .is_null()
    );
=======
    assert!(({ ((*(*converted.borrow()).0.borrow()) == 0_i64) }));
    assert!(({ ({ (*(*converted.borrow()).1.borrow()).as_pointer() }) } == { (original).clone() }));
    assert!(((({ (*(*converted.borrow()).1.borrow()).as_pointer() }).read()) == 81));
    assert!((({ (*(*source.borrow()).1.borrow()).as_pointer() }).is_null()));
>>>>>>> master
}
pub fn test_3() {
    let source: Value<(Value<i32>, Value<Option<Value<i32>>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((4))),
        Rc::new(RefCell::new(((Ptr::alloc(9)).to_owned_opt()))),
    )));
<<<<<<< HEAD
    let _dtor_source = std::mem::DropGuard::new(source.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
<<<<<<< HEAD
    });
    let mut original: Ptr<i32> = ({
        (*({ (*source.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .upgrade()
            .deref())
        .as_pointer()
=======
>>>>>>> master
    });
=======
    let _dtor_source = DestroyGuard::new(&source);
    let mut original: Ptr<i32> = ({ (*(*source.borrow()).1.borrow()).as_pointer() });
>>>>>>> master
    let target: Value<(Value<i64>, Value<Option<Value<i32>>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(0_i64)),
        Rc::new(RefCell::new(None)),
    )));
<<<<<<< HEAD
    let _dtor_target = std::mem::DropGuard::new(target.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({
        {
<<<<<<< HEAD
            let (__first, __second) = target
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            {
                let (__lhs, __arg0) = (__first, (*source.borrow()).0.as_pointer().bind_rvalue());
                let __arg0 = __arg0.as_pointer();
                __lhs.write(((__arg0.read()) as i64));
            };
            {
                let (__lhs, __arg0) = (__second, (*source.borrow()).1.as_pointer().bind_rvalue());
                let __arg0 = __arg0.as_pointer();
                match ((__lhs).clone(),) {
                    (__tmp_0,) => {
                        let __value = __arg0.with_mut(|__v: &mut Option<Value<i32>>| __v.take());
                        __tmp_0.write(__value);
                        (__tmp_0).clone().bind_lvalue()
                    }
                };
            };
            target.as_pointer().bind_lvalue()
        }
    });
    assert!(
        ((({ (*target.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 4_i64)
    );
    assert!(
        ({
            ({
                (*({ (*target.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .upgrade()
                    .deref())
                .as_pointer()
            })
        } == { (original).clone() })
    );
    assert!(
        ((({
            (*({ (*target.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .upgrade()
                .deref())
            .as_pointer()
            .bind_lvalue()
        })
        .as_pointer()
        .read())
            == 9)
    );
    assert!(
        ({
            (*({ (*source.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .upgrade()
                .deref())
            .as_pointer()
        })
        .is_null()
    );
=======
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
=======
    let _dtor_target = DestroyGuard::new(&target);
    AssignableFrom::assign_from(
        (target.as_pointer()).bind_lvalue(),
        (source.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
>>>>>>> master
    assert!(({ ((*(*target.borrow()).0.borrow()) == 4_i64) }));
    assert!(({ ({ (*(*target.borrow()).1.borrow()).as_pointer() }) } == { (original).clone() }));
    assert!(((({ (*(*target.borrow()).1.borrow()).as_pointer() }).read()) == 9));
    assert!((({ (*(*source.borrow()).1.borrow()).as_pointer() }).is_null()));
>>>>>>> master
}
pub fn test_4() {
    let a: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((2))),
    )));
    let b: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((3))),
    )));
    let c: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((2))),
        Rc::new(RefCell::new((0))),
    )));
    assert!(
        (NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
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
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((5))),
    )));
<<<<<<< HEAD
    ({
        {
            let (__first, __second) = to_x
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            assign!(*__first = (*to_y.borrow()).0);
            assign!(*__second = (*to_y.borrow()).1);
            to_x.as_pointer().bind_lvalue()
        }
    });
=======
    CopyAssignable::copy_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (to_y.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
>>>>>>> master
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(
        ({ (({ (*to_x.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer()) } == {
            (x.as_pointer())
        })
    );
    assert!(
        ((({ (*to_x.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 5)
    );
    (*y.borrow_mut()) = 9;
    assert!(
        ((({ (*to_x.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 2)
    );
    let u: Value<i32> = Rc::new(RefCell::new(1));
    let v: Value<i32> = Rc::new(RefCell::new(2));
    let at_u: Value<(Value<Ptr<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((u.as_pointer()))),
        Rc::new(RefCell::new((0))),
    )));
    let at_v: Value<(Value<Ptr<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((v.as_pointer()))),
        Rc::new(RefCell::new((5))),
    )));
<<<<<<< HEAD
    ({
        {
            let (__first, __second) = at_u
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            assign!(*__first = (*at_v.borrow()).0);
            assign!(*__second = (*at_v.borrow()).1);
            at_u.as_pointer().bind_lvalue()
        }
    });
=======
    CopyAssignable::copy_assign(
        (at_u.as_pointer()).bind_lvalue(),
        (at_v.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
>>>>>>> master
    assert!(({ ((*u.borrow()) == 1) }));
    assert!(
        ({
            (({ (*at_u.borrow()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
        } == { (v.as_pointer()) })
    );
}
pub fn test_6() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((5))),
    )));
<<<<<<< HEAD
    ({
        {
            let (__first, __second) = to_x
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            assign!(*__first = RvalueRef((*to_y.borrow()).0));
            assign!(*__second = RvalueRef((*to_y.borrow()).1));
            to_x.as_pointer().bind_lvalue()
        }
    });
=======
    MoveAssignable::move_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (to_y.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
>>>>>>> master
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ((*y.borrow()) == 2) }));
    assert!(
        ({ (({ (*to_x.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer()) } == {
            (x.as_pointer())
        })
    );
}
pub fn test_7() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    let y: Value<i32> = Rc::new(RefCell::new(4));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (to_x.as_pointer()).bind_lvalue_const(),
            (to_y.as_pointer()).bind_lvalue_const()
        ))
    );
    (*y.borrow_mut()) = 5;
    assert!(
        (NotEqualComparable::is_not_equal(
            (to_x.as_pointer()).bind_lvalue_const(),
            (to_y.as_pointer()).bind_lvalue_const()
        ))
    );
}
pub fn test_8() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    ({ (*to_x.borrow()).get_value::<0>().as_pointer().bind_lvalue() })
        .as_pointer()
        .write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    ({ (*to_x.borrow()).get_value::<1>().as_pointer().bind_lvalue() })
        .as_pointer()
        .write(3);
    assert!(
        ((({ (*to_x.borrow()).1.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 3)
    );
}
pub fn test_9() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let read_only: Value<(Value<LvalueRef<Const<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue_const())),
        Rc::new(RefCell::new((0))),
    )));
    (*x.borrow_mut()) = 5;
    assert!(
        ((({ (*read_only.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 5)
    );
    assert!(
        ({ (({ (*read_only.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer()) } == {
            (x.as_pointer())
        })
    );
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(2));
    let owned: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0))),
    )));
    ({ (*owned.borrow()).0.as_pointer().bind_lvalue_const() })
        .as_pointer()
        .write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    assert!(
        ({ (({ (*owned.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer()) } == {
            (x.as_pointer())
        })
    );
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let to_a: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((a.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_b: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((b.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0))),
    )));
<<<<<<< HEAD
    ({
        {
            let (__first, __second) = to_a
                .as_pointer()
                .with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            assign!(*__first = RvalueRef((*to_b.borrow()).0));
            assign!(*__second = RvalueRef((*to_b.borrow()).1));
            to_a.as_pointer().bind_lvalue()
        }
    });
=======
    MoveAssignable::move_assign(
        (to_a.as_pointer()).bind_lvalue(),
        (to_b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
>>>>>>> master
    assert!(({ ((*a.borrow()) == 2) }));
    assert!(
        ({ (({ (*to_a.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer()) } == {
            (a.as_pointer())
        })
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
    ({ test_10() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
