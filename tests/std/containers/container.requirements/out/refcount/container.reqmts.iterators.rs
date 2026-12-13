extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(src, (CxxVector<i32>), |src| Constructor::constructor(
        (src.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (src.as_pointer()).bind_lvalue(),
    )));
    object!(dst, (CxxVector<i32>), |dst| {
        MoveConstructible::move_constructor((dst.clone()), (src.as_pointer()).bind_rvalue())
    });
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer())
            == (CxxVector::element((dst.as_pointer()).bind_lvalue(), 0_usize)))
    );
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer()
        .read())
            == 1)
    );
}
pub fn test_1() {
    object!(src, (CxxVector<i32>), |src| Constructor::constructor(
        (src.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(dst, (CxxVector<i32>), |dst| {
        DefaultConstructible::default_constructor((dst.clone()))
    });
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (src.as_pointer()).bind_lvalue(),
    )));
    MoveAssignable::move_assign(
        (dst.as_pointer()).bind_lvalue().as_pointer(),
        (src.as_pointer()).bind_rvalue(),
    );
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer())
            == (CxxVector::element((dst.as_pointer()).bind_lvalue(), 0_usize)))
    );
    {
        let __r: Value<<RandomAccessIterator<i32> as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), (it.as_pointer()).bind_lvalue());
        RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
    };
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer()
        .read())
            == 2)
    );
}
pub fn test_2() {
    object!(a, (CxxVector<i32>), |a| Constructor::constructor(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::constructor(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([3,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it_a: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (a.as_pointer()).bind_lvalue(),
    )));
    let it_b: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (b.as_pointer()).bind_lvalue(),
    )));
    Swappable::swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it_a.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer())
            == (CxxVector::element((b.as_pointer()).bind_lvalue(), 0_usize)))
    );
    assert!(
        ((({
            let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), (it_b.as_pointer()).bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer())
            == (CxxVector::element((a.as_pointer()).bind_lvalue(), 0_usize)))
    );
    ({
        let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Indirection::indirection(__r.as_pointer(), (it_a.as_pointer()).bind_lvalue_const());
        RefCell::replace(&__r, ZeroInitialization::zero_init())
    })
    .as_pointer()
    .write(10);
    assert!(((CxxVector::element((b.as_pointer()).bind_lvalue(), 0_usize).read()) == 10));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
