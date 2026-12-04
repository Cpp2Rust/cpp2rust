extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Lt {
    #[offset(0)]
    pub v: i32,
}
impl Lt {
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<Lt>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
impl LessThanComparable for Lt {
    type Result = bool;
    fn less(__return: Ptr<Self::Result>, __lhs: LvalueRef<Const<Lt>>, __rhs: LvalueRef<Const<Lt>>) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Lt::operator_lt((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Lt>>, __rhs: LvalueRef<Const<Lt>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Lt::operator_lt((__lhs).clone(), (__rhs).clone()) });
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Eq {
    #[offset(0)]
    pub v: i32,
}
impl Eq {
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
impl Cpp17EqualityComparable for Eq {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Eq>>,
        __rhs: LvalueRef<Const<Eq>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Eq>>, __rhs: LvalueRef<Const<Eq>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Eq {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Eq>>,
        __rhs: LvalueRef<Const<Eq>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Eq>>, __rhs: LvalueRef<Const<Eq>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Cmp {
    #[offset(0)]
    pub v: i32,
}
impl Cmp {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Cmp>) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.v)),
            &(o.with(|__s| __s.v)),
        ));
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
impl Cpp17EqualityComparable for Cmp {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Cmp {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Cmp {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for Cmp {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl ThreeWayComparable for Cmp {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) });
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Free {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for Free {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Free>>,
        __rhs: LvalueRef<Const<Free>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_0((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Free>>, __rhs: LvalueRef<Const<Free>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_0((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Free {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Free>>,
        __rhs: LvalueRef<Const<Free>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_0((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Free>>, __rhs: LvalueRef<Const<Free>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_0((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Free {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Free>>,
        __rhs: LvalueRef<Const<Free>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_1((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Free>>, __rhs: LvalueRef<Const<Free>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_1((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_lt_1(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_eq_0(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_eq_2(a: Ptr<Wrapped_int_>, b: Ptr<Wrapped_int_>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_lt_3(a: Ptr<Wrapped_int_>, b: Ptr<Wrapped_int_>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Wrapped_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for Wrapped_int_ {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Wrapped_int_>>,
        __rhs: LvalueRef<Const<Wrapped_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_2((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(
        __lhs: LvalueRef<Const<Wrapped_int_>>,
        __rhs: LvalueRef<Const<Wrapped_int_>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_2((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Wrapped_int_ {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Wrapped_int_>>,
        __rhs: LvalueRef<Const<Wrapped_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_2((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<Wrapped_int_>>,
        __rhs: LvalueRef<Const<Wrapped_int_>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_2((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Wrapped_int_ {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Wrapped_int_>>,
        __rhs: LvalueRef<Const<Wrapped_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_3((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(
        __lhs: LvalueRef<Const<Wrapped_int_>>,
        __rhs: LvalueRef<Const<Wrapped_int_>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_3((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!((w.v == 2));
    let lts: Value<Vec<Lt>> = Rc::new(RefCell::new(Vec::from([
        Lt { v: 3 },
        Lt { v: 1 },
        Lt { v: 2 },
    ])));
    {
        let mut __tmp_0 = { lts.decay().begin() };
        let __n = lts.decay().end().iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_0.iter_at(__x), &__tmp_0.iter_at(__y)));
        reorder(__order, |__i| __tmp_0.iter_at(__i));
    };
    assert!(
        (({ { (*lts.borrow())[0_usize] }.v } == 1) && ({ { (*lts.borrow())[1_usize] }.v } == 2))
            && ({ { (*lts.borrow())[2_usize] }.v } == 3)
    );
    let eqs: Value<Vec<Eq>> = Rc::new(RefCell::new(Vec::from([
        Eq { v: 1 },
        Eq { v: 2 },
        Eq { v: 3 },
    ])));
    let two: Value<Eq> = Rc::new(RefCell::new(Eq { v: 2 }));
    let nine: Value<Eq> = Rc::new(RefCell::new(Eq { v: 9 }));
    assert!(
        ({
            let __it: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(eqs.decay().begin()));
            let __last: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(eqs.decay().end()));
            while <RandomAccessIterator<Eq> as WeaklyEqualityComparableWith>::is_not_equal(
                LvalueRef::<Const<RandomAccessIterator<Eq>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<Eq>>>::bind(__last.as_pointer()),
            ) && !<Eq as Cpp17EqualityComparable<Eq>>::is_equal(
                LvalueRef::<Const<Eq>>::bind(__it.borrow().iter_deref()),
                LvalueRef::<Const<Eq>>::bind(two.as_pointer().clone()),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }
        .iter_deref()
        .with(|__s| __s.v)
            == 2)
    );
    assert!(match (
        Rc::new(RefCell::new({
            let __it: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(eqs.decay().begin()));
            let __last: Value<RandomAccessIterator<Eq>> = Rc::new(RefCell::new(eqs.decay().end()));
            while <RandomAccessIterator<Eq> as WeaklyEqualityComparableWith>::is_not_equal(
                LvalueRef::<Const<RandomAccessIterator<Eq>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<Eq>>>::bind(__last.as_pointer()),
            ) && !<Eq as Cpp17EqualityComparable<Eq>>::is_equal(
                LvalueRef::<Const<Eq>>::bind(__it.borrow().iter_deref()),
                LvalueRef::<Const<Eq>>::bind(nine.as_pointer().clone()),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }))
        .as_pointer(),
        Rc::new(RefCell::new(eqs.decay().end())).as_pointer(),
    ) {
        (__tmp_1, __tmp_2) => {
            Cpp17EqualityComparable::is_equal(
                LvalueRef::<Const<RandomAccessIterator<Eq>>>::bind((__tmp_1).clone()),
                LvalueRef::<Const<RandomAccessIterator<Eq>>>::bind((__tmp_2).clone()),
            )
        }
    });
    let cmps: Value<Vec<Cmp>> = Rc::new(RefCell::new(Vec::from([
        Cmp { v: 3 },
        Cmp { v: 1 },
        Cmp { v: 2 },
    ])));
    {
        let mut __tmp_3 = { cmps.decay().begin() };
        let __n = cmps.decay().end().iter_distance(&__tmp_3);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_3.iter_at(__x), &__tmp_3.iter_at(__y)));
        reorder(__order, |__i| __tmp_3.iter_at(__i));
    };
    assert!(
        ({ { (*cmps.borrow())[0_usize] }.v } == 1) && ({ { (*cmps.borrow())[2_usize] }.v } == 3)
    );
    let three: Value<Cmp> = Rc::new(RefCell::new(Cmp { v: 3 }));
    assert!(
        ({
            let __it: Value<RandomAccessIterator<Cmp>> =
                Rc::new(RefCell::new(cmps.decay().begin()));
            let __last: Value<RandomAccessIterator<Cmp>> =
                Rc::new(RefCell::new(cmps.decay().end()));
            while <RandomAccessIterator<Cmp> as WeaklyEqualityComparableWith>::is_not_equal(
                LvalueRef::<Const<RandomAccessIterator<Cmp>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<Cmp>>>::bind(__last.as_pointer()),
            ) && !<Cmp as Cpp17EqualityComparable<Cmp>>::is_equal(
                LvalueRef::<Const<Cmp>>::bind(__it.borrow().iter_deref()),
                LvalueRef::<Const<Cmp>>::bind(three.as_pointer().clone()),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }
        .iter_deref()
        .with(|__s| __s.v)
            == 3)
    );
    let frees: Value<Vec<Free>> = Rc::new(RefCell::new(Vec::from([Free { v: 2 }, Free { v: 1 }])));
    {
        let mut __tmp_4 = { frees.decay().begin() };
        let __n = frees.decay().end().iter_distance(&__tmp_4);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_4.iter_at(__x), &__tmp_4.iter_at(__y)));
        reorder(__order, |__i| __tmp_4.iter_at(__i));
    };
    assert!(({ { (*frees.borrow())[0_usize] }.v } == 1));
    let ftwo: Value<Free> = Rc::new(RefCell::new(Free { v: 2 }));
    assert!(
        ({
            let __it: Value<RandomAccessIterator<Free>> =
                Rc::new(RefCell::new(frees.decay().begin()));
            let __last: Value<RandomAccessIterator<Free>> =
                Rc::new(RefCell::new(frees.decay().end()));
            while <RandomAccessIterator<Free> as WeaklyEqualityComparableWith>::is_not_equal(
                LvalueRef::<Const<RandomAccessIterator<Free>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<Free>>>::bind(__last.as_pointer()),
            ) && !<Free as Cpp17EqualityComparable<Free>>::is_equal(
                LvalueRef::<Const<Free>>::bind(__it.borrow().iter_deref()),
                LvalueRef::<Const<Free>>::bind(ftwo.as_pointer().clone()),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }
        .iter_deref()
        .with(|__s| __s.v)
            == 2)
    );
    let m: Value<Map<Lt, (Value<Lt>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(Lt { v: 2 })).as_pointer(),) {
        (__tmp_5,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_5, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(20);
    match (Rc::new(RefCell::new(Lt { v: 1 })).as_pointer(),) {
        (__tmp_6,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_6, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(10);
    assert!(
        ((*(*m
            .as_pointer()
            .with(|__m: &Map<Lt, (Value<Lt>, Value<i32>)>| __m.begin())
            .iter_deref()
            .upgrade()
            .deref())
        .1
        .borrow())
            == 10)
    );
    assert!(
        ((match (Rc::new(RefCell::new(Lt { v: 2 })).as_pointer(),) {
            (__tmp_7,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_7, |__k| cpp_move!(__k), || 0_i32) })
            }
        }
        .read())
            == 20)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
