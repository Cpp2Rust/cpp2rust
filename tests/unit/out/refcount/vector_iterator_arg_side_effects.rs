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
    let v: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    (Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3, 4]))).as_pointer())
                        .bind_parameter_object(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    let r: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::erase(
        (v.as_pointer()).bind_lvalue(),
        <RandomAccessIterator<i32>>::from({
            object!(__r, RandomAccessIterator<i32>, |__this| {
                PostfixIncrement::postfix_increment(__this, (it.as_pointer()).bind_lvalue())
            });
            move_constructed(&__r.as_pointer())
        }),
    )));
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
        (*r.borrow_mut()) = ({
            let __tmp_0: Value<i32> = Rc::new(RefCell::new(9));
            CxxVector::insert_rvalue(
                (v.as_pointer()).bind_lvalue(),
                <RandomAccessIterator<i32>>::from({
                    object!(__r, RandomAccessIterator<i32>, |__this| {
                        PostfixIncrement::postfix_increment(
                            __this,
                            (it2.as_pointer()).bind_lvalue(),
                        )
                    });
                    move_constructed(&__r.as_pointer())
                }),
                (__tmp_0.as_pointer()).bind_rvalue(),
            )
        });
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
    let i: Value<i32> = Rc::new(RefCell::new(1));
    assert!(
        ({
            ((CxxVector::at_const(
                ((c).clone()).bind_lvalue_const(),
                ({
                    let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    PostfixIncrement::postfix_increment(
                        Ptr::clone(&__v.as_pointer()),
                        (i.as_pointer()).bind_lvalue(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                } as usize),
            )
            .read())
                == 1)
                && ((*i.borrow()) == 2)
        })
    );
    let w: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    (Rc::new(RefCell::new(CxxInitializerList::new([10, 20, 30, 40]))).as_pointer())
                        .bind_parameter_object(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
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
    let k: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
        (*PrefixIncrement::prefix_increment((b.as_pointer()).bind_lvalue())
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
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
