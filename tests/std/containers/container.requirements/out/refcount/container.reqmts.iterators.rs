extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(src, CxxVector<i32>, |src| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (src.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                            __tmp_1.decay()
                        },
                        3
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (src.as_pointer()).bind_lvalue(),
    )));
    object!(dst, CxxVector<i32>, |dst| {
        MoveConstructible::move_constructor((dst.clone()), (src.as_pointer()).bind_rvalue())
    });
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer())
            == (CxxVector::element((dst.as_pointer()).bind_lvalue(), 0_usize)))
    );
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .read())
            == 1)
    );
}
pub fn test_1() {
    object!(src, CxxVector<i32>, |src| {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > );
        temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (src.clone()),
            (({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_3 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                            __tmp_3.decay()
                        },
                        3
                    )))
                );
                __tmp_2.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(dst, CxxVector<i32>, |dst| {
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
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer())
            == (CxxVector::element((dst.as_pointer()).bind_lvalue(), 0_usize)))
    );
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .read())
            == 2)
    );
}
pub fn test_2() {
    object!(a, CxxVector<i32>, |a| {
        temporary!(__tmp_5: Value<Box<[ i32 ]> > );
        temporary!(__tmp_4: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_5 = Rc::new(RefCell::new(Box::new([1, 2,]))));
                            __tmp_5.decay()
                        },
                        2
                    )))
                );
                __tmp_4.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<i32>, |b| {
        temporary!(__tmp_7: Value<Box<[ i32 ]> > );
        temporary!(__tmp_6: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_7 = Rc::new(RefCell::new(Box::new([3,]))));
                            __tmp_7.decay()
                        },
                        1
                    )))
                );
                __tmp_6.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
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
        ((Indirection::indirection((it_a.as_pointer()).bind_lvalue_const()).as_pointer())
            == (CxxVector::element((b.as_pointer()).bind_lvalue(), 0_usize)))
    );
    assert!(
        ((Indirection::indirection((it_b.as_pointer()).bind_lvalue_const()).as_pointer())
            == (CxxVector::element((a.as_pointer()).bind_lvalue(), 0_usize)))
    );
    Indirection::indirection((it_a.as_pointer()).bind_lvalue_const())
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
