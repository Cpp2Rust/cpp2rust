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
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4,])))).decay(),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    {
        let __r: Value<<RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), (it.as_pointer()).bind_lvalue());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    };
    let r: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase((v.as_pointer()).bind_lvalue(), {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CopyConstructible::copy_constructor(
                (__v.as_pointer()),
                (temporary!(
                    __tmp_0,
                    PostfixIncrement::postfix_increment(
                        (__tmp_0.as_pointer()),
                        (it.as_pointer()).bind_lvalue()
                    )
                ))
                .bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    }));
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (r.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer()
        .read())
            == 3)
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    let it2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (r.as_pointer()).bind_lvalue().as_pointer(),
            ((Rc::new(RefCell::new(CxxVector::insert_rvalue(
                (v.as_pointer()).bind_lvalue(),
                {
                    let __v: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    CopyConstructible::copy_constructor(
                        (__v.as_pointer()),
                        (temporary!(
                            __tmp_1,
                            PostfixIncrement::postfix_increment(
                                (__tmp_1.as_pointer()),
                                (it2.as_pointer()).bind_lvalue()
                            )
                        ))
                        .bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ((Rc::new(RefCell::new(9))).as_pointer()).bind_rvalue(),
            ))))
            .as_pointer())
            .bind_rvalue(),
        )
    };
    assert!(
        (((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (r.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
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
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([10, 20, 30, 40,])))).decay(),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let a: Value<RandomAccessIterator<i32>> =
        Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())));
    let ra: Ptr<RandomAccessIterator<i32>> = ({
        let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
        let __r: Value<<RandomAccessIterator<i32>  as SubtractionAssignment<isize>>::SubtractionAssignmentResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        SubtractionAssignment::subtraction_assignment(
            __r.as_pointer(),
            (a.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        );
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    });
    assert!(
        ({ (ra).clone() } == { (a.as_pointer()) })
            && ((({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), (a.as_pointer()).bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            })
            .as_pointer()
            .read())
                == 20)
    );
    let rb: Ptr<RandomAccessIterator<i32>> = {
        let __r: Value<<RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), (a.as_pointer()).bind_lvalue());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    };
    assert!(
        ({ (rb).clone() } == { (a.as_pointer()) })
            && ((({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), (a.as_pointer()).bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            })
            .as_pointer()
            .read())
                == 30)
    );
    let rc: Ptr<RandomAccessIterator<i32>> = {
        let __r: Value<<RandomAccessIterator<i32> as PrefixDecrement>::PrefixDecrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixDecrement::prefix_decrement(__r.as_pointer(), (a.as_pointer()).bind_lvalue());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    };
    assert!(
        ({ (rc).clone() } == { (a.as_pointer()) })
            && ((({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), (a.as_pointer()).bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            })
            .as_pointer()
            .read())
                == 20)
    );
    let rd: Ptr<RandomAccessIterator<i32>> = ({
        let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
        let __r: Value<
            <RandomAccessIterator<i32> as AdditionAssignment<isize>>::AdditionAssignmentResult,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        AdditionAssignment::addition_assignment(
            __r.as_pointer(),
            (a.as_pointer()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        );
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    });
    assert!(
        ({ (rd).clone() } == { (a.as_pointer()) })
            && ((({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), (a.as_pointer()).bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            })
            .as_pointer()
            .read())
                == 40)
    );
    let b: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (w.as_pointer()).bind_lvalue(),
    )));
    let mut x: i32 = (({
        let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Indirection::indirection(
            __r.as_pointer(),
            ({
                let __r: Value<
                    <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PrefixIncrement::prefix_increment(__r.as_pointer(), (b.as_pointer()).bind_lvalue());
                RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
            })
            .bind_lvalue_const(),
        );
        RefCell::replace(&__r, ZeroInitialization::zero_init())
    })
    .as_pointer()
    .read());
    assert!((x == 20));
    object!(k, (RandomAccessIterator<i32>), |k| {
        CopyConstructible::copy_constructor(
            (k.clone()),
            ({
                let __r: Value<
                    <RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PrefixIncrement::prefix_increment(__r.as_pointer(), (b.as_pointer()).bind_lvalue());
                RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
            })
            .bind_lvalue_const(),
        )
    });
    {
        let __r: Value<<RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), (k.as_pointer()).bind_lvalue());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    };
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (k.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer()
        .read())
            == 40)
            && ((({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), (b.as_pointer()).bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            })
            .as_pointer()
            .read())
                == 30)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
