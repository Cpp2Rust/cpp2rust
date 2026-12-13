extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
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
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::constructor(
        (c.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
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
pub fn test_1() {
    object!(a, (CxxVector<ordering_Key>), |a| Constructor::constructor(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<ordering_Key>), |b| Constructor::constructor(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 3 },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<ordering_Key>), |c| Constructor::constructor(
        (c.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
                ordering_Key { v: 0 },
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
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
    object!(a, (CxxVector<f64>), |a| Constructor::constructor(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 1_f64,]
            ))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::constructor(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 2_f64,]
            ))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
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
impl
    LessThanComparable<ordering_Key, LvalueRef<Const<ordering_Key>>, LvalueRef<Const<ordering_Key>>>
    for ordering_Key
{
    type Result = bool;
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<ordering_Key>>,
        b: LvalueRef<Const<ordering_Key>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ ordering_Key::operator_lt((a).clone(), (b).clone()) }));
    }
    fn is_less(a: LvalueRef<Const<ordering_Key>>, b: LvalueRef<Const<ordering_Key>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_0: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(
                            ({ ordering_Key::operator_lt((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_0.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {}
