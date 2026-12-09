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
        let __tmp_0: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (v.clone()),
            (({
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3, 4])));
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(it, RandomAccessIterator<i32>, |it| (it.clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    object!(r, RandomAccessIterator<i32>, |r| {
        let __tmp_2: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (r.clone()).write(CxxVector::erase(
            (v.as_pointer()).bind_lvalue(),
            ({
                CopyConstructible::copy_constructor(
                    (__tmp_1.as_pointer()),
                    ({
                        PostfixIncrement::postfix_increment(
                            (__tmp_2.as_pointer()),
                            (it.as_pointer()).bind_lvalue(),
                        );
                        __tmp_2.as_pointer()
                    })
                    .bind_lvalue_const(),
                );
                __tmp_1.as_pointer()
            })
            .bind_parameter_object(),
        ))
    });
    assert!(
        ((Indirection::indirection((r.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .read())
            == 3)
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    object!(it2, RandomAccessIterator<i32>, |it2| (it2.clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    {
        let __tmp_6: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_5: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_4: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            ({
                let __tmp_7: Value<i32> = Rc::new(RefCell::new(9));
                (__tmp_4.as_pointer()).write(CxxVector::insert_rvalue(
                    (v.as_pointer()).bind_lvalue(),
                    ({
                        CopyConstructible::copy_constructor(
                            (__tmp_5.as_pointer()),
                            ({
                                PostfixIncrement::postfix_increment(
                                    (__tmp_6.as_pointer()),
                                    (it2.as_pointer()).bind_lvalue(),
                                );
                                __tmp_6.as_pointer()
                            })
                            .bind_lvalue_const(),
                        );
                        __tmp_5.as_pointer()
                    })
                    .bind_parameter_object(),
                    (__tmp_7.as_pointer()).bind_rvalue(),
                ))
            });
            __tmp_4.as_pointer()
        },)
        {
            (__tmp_3,) => MoveAssignable::move_assign(
                (r.as_pointer()).bind_lvalue().as_pointer(),
                ((__tmp_3).clone()).bind_rvalue(),
            ),
        }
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
        let __tmp_8: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (w.clone()),
            (({
                __tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new([10, 20, 30, 40])));
                __tmp_8.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(a, RandomAccessIterator<i32>, |a| (a.clone())
        .write(CxxVector::end((w.as_pointer()).bind_lvalue())));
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
    object!(b, RandomAccessIterator<i32>, |b| (b.clone())
        .write(CxxVector::begin((w.as_pointer()).bind_lvalue())));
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
