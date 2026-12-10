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
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (v.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3, 4,]))));
                            __tmp_1.decay()
                        },
                        4
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    let r: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase((v.as_pointer()).bind_lvalue(), {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CopyConstructible::copy_constructor(
                (__v.as_pointer()),
                ({
                    temporary!(
                        __tmp_2,
                        PostfixIncrement::postfix_increment(
                            (__tmp_2.as_pointer()),
                            (it.as_pointer()).bind_lvalue()
                        )
                    );
                    __tmp_2.as_pointer()
                })
                .bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    }));
    assert!(
        ((Indirection::indirection((r.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .read())
            == 3)
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    let it2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 >);
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> >);
        MoveAssignable::move_assign(
            (r.as_pointer()).bind_lvalue().as_pointer(),
            ({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(CxxVector::insert_rvalue(
                        (v.as_pointer()).bind_lvalue(),
                        {
                            let __v: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            CopyConstructible::copy_constructor(
                                (__v.as_pointer()),
                                ({
                                    temporary!(
                                        __tmp_4,
                                        PostfixIncrement::postfix_increment(
                                            (__tmp_4.as_pointer()),
                                            (it2.as_pointer()).bind_lvalue()
                                        )
                                    );
                                    __tmp_4.as_pointer()
                                })
                                .bind_lvalue_const(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        ({
                            temporary!(__tmp_5 = Rc::new(RefCell::new(9)));
                            __tmp_5.as_pointer()
                        })
                        .bind_rvalue()
                    )))
                );
                __tmp_3.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    assert!(
        (((Indirection::indirection((r.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .read())
            == 9)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 9))
            && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
    );
    let c: Ptr<CxxVector<i32>> = v.as_pointer();
    let mut i: i32 = 1;
    assert!(
        ((CxxVector::at_const(
            ((c).clone()).bind_lvalue_const(),
            (i.postfix_inc() as usize)
        )
        .read())
            == 1)
            && (i == 2)
    );
    object!(w, CxxVector<i32>, |w| {
        temporary!(__tmp_7: Value<Box<[ i32 ]> > );
        temporary!(__tmp_6: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (w.clone()),
            (({
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_7 = Rc::new(RefCell::new(Box::new([10, 20, 30, 40,])))
                            );
                            __tmp_7.decay()
                        },
                        4
                    )))
                );
                __tmp_6.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let a: Value<RandomAccessIterator<i32>> =
        Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())));
    let ra: Ptr<RandomAccessIterator<i32>> = ({
        let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
        SubtractionAssignment::subtraction_assignment(
            (a.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    });
    assert!(
        ({ (ra).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .read())
                == 20)
    );
    let rb: Ptr<RandomAccessIterator<i32>> =
        PrefixIncrement::prefix_increment((a.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        ({ (rb).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .read())
                == 30)
    );
    let rc: Ptr<RandomAccessIterator<i32>> =
        PrefixDecrement::prefix_decrement((a.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        ({ (rc).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .read())
                == 20)
    );
    let rd: Ptr<RandomAccessIterator<i32>> = ({
        let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
        AdditionAssignment::addition_assignment(
            (a.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    });
    assert!(
        ({ (rd).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .read())
                == 40)
    );
    let b: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (w.as_pointer()).bind_lvalue(),
    )));
    let mut x: i32 = (Indirection::indirection(
        (PrefixIncrement::prefix_increment((b.as_pointer()).bind_lvalue()).as_pointer())
            .bind_lvalue_const(),
    )
    .as_pointer()
    .read());
    assert!((x == 20));
    object!(k, RandomAccessIterator<i32>, |k| {
        CopyConstructible::copy_constructor(
            (k.clone()),
            (PrefixIncrement::prefix_increment((b.as_pointer()).bind_lvalue()).as_pointer())
                .bind_lvalue_const(),
        )
    });
    PrefixIncrement::prefix_increment((k.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        ((Indirection::indirection((k.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .read())
            == 40)
            && ((Indirection::indirection((b.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .read())
                == 30)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
