extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(a, CxxVector<i32>, |a| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2,]))));
                            __tmp_1.decay()
                        },
                        2
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<i32>, |b| {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > );
        temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_3 = Rc::new(RefCell::new(Box::new([1, 2,]))));
                            __tmp_3.decay()
                        },
                        2
                    )))
                );
                __tmp_2.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(c, CxxVector<i32>, |c| {
        temporary!(__tmp_5: Value<Box<[ i32 ]> > );
        temporary!(__tmp_4: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (c.clone()),
            (({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_5 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                            __tmp_5.decay()
                        },
                        3
                    )))
                );
                __tmp_4.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (!(NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )) && (!(Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct ordering_Key {
    #[offset(0)]
    pub v: i32,
}
impl ordering_Key {
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<ordering_Key>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
operators!(
    ordering_Key,
    is_less = |__lhs, __rhs| { ({ ordering_Key::operator_lt((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn test_1() {
    object!(a, CxxVector<ordering_Key>, |a| {
        temporary!(__tmp_7: Value<Box<[ ordering_Key ]> > );
        temporary!(__tmp_6: Value<CxxInitializerList<ordering_Key> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_7 = Rc::new(RefCell::new(Box::new([
                                    ordering_Key { v: 1 },
                                    ordering_Key { v: 2 },
                                ])))
                            );
                            __tmp_7.decay()
                        },
                        2
                    )))
                );
                __tmp_6.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<ordering_Key>, |b| {
        temporary!(__tmp_9: Value<Box<[ ordering_Key ]> > );
        temporary!(__tmp_8: Value<CxxInitializerList<ordering_Key> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_9 = Rc::new(RefCell::new(Box::new([
                                    ordering_Key { v: 1 },
                                    ordering_Key { v: 3 },
                                ])))
                            );
                            __tmp_9.decay()
                        },
                        2
                    )))
                );
                __tmp_8.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(c, CxxVector<ordering_Key>, |c| {
        temporary!(__tmp_11: Value<Box<[ ordering_Key ]> > );
        temporary!(__tmp_10: Value<CxxInitializerList<ordering_Key> >);
        Constructor::constructor(
            (c.clone()),
            (({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_11 = Rc::new(RefCell::new(Box::new([
                                    ordering_Key { v: 1 },
                                    ordering_Key { v: 2 },
                                    ordering_Key { v: 0 },
                                ])))
                            );
                            __tmp_11.decay()
                        },
                        3
                    )))
                );
                __tmp_10.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!(
        ((LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (!(LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))) && (LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (GreaterThanComparable::is_greater(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (!(GreaterThanComparable::is_greater(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        ((LessEqualComparable::is_less_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (LessEqualComparable::is_less_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!(LessEqualComparable::is_less_equal(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        ((GreaterEqualComparable::is_greater_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )) && (GreaterEqualComparable::is_greater_equal(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (!(GreaterEqualComparable::is_greater_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
}
pub fn test_2() {
    object!(a, CxxVector<f64>, |a| {
        temporary!(__tmp_13: Value<Box<[ f64 ]> > );
        temporary!(__tmp_12: Value<CxxInitializerList<f64> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_12 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_13 =
                                    Rc::new(RefCell::new(Box::new([((f32::NAN) as f64), 1_f64,])))
                            );
                            __tmp_13.decay()
                        },
                        2
                    )))
                );
                __tmp_12.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<f64>, |b| {
        temporary!(__tmp_15: Value<Box<[ f64 ]> > );
        temporary!(__tmp_14: Value<CxxInitializerList<f64> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_14 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_15 =
                                    Rc::new(RefCell::new(Box::new([((f32::NAN) as f64), 2_f64,])))
                            );
                            __tmp_15.decay()
                        },
                        2
                    )))
                );
                __tmp_14.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!(
        (((LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (GreaterThanComparable::is_greater(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (LessEqualComparable::is_less_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!(GreaterEqualComparable::is_greater_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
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
    return 0;
}
pub fn __cpp2rust_init_globals() {}
