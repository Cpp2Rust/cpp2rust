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
)]
#[byte_size(4)]
pub struct Lt {
    #[offset(0)]
    pub v: i32,
}
impl LessThanComparable for Lt {
    fn less(this: Ptr<Self>, o: Ptr<Lt>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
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
)]
#[byte_size(4)]
pub struct Eq {
    #[offset(0)]
    pub v: i32,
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
)]
#[byte_size(4)]
pub struct Cmp {
    #[offset(0)]
    pub v: i32,
}
impl Cmp {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Cmp>) -> std::cmp::Ordering {
        return std::cmp::Ord::cmp(&(this.with(|__s| __s.v)), &(o.with(|__s| __s.v)));
    }
}
impl LessThanComparable for Cmp {
    fn less(this: Ptr<Self>, o: Ptr<Self>) -> bool {
        Cmp::operator_cmp(this.clone(), o.clone()) == std::cmp::Ordering::Less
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
)]
#[byte_size(4)]
pub struct Free {
    #[offset(0)]
    pub v: i32,
}
impl LessThanComparable for Free {
    fn less(a: Ptr<Free>, b: Ptr<Free>) -> bool {
        return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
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
)]
#[byte_size(4)]
pub struct Wrapped_int_ {
    #[offset(0)]
    pub v: i32,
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
            while <RandomAccessIterator<Eq>>::not_equal(__it.as_pointer(), __last.as_pointer())
                && !WeaklyEqualityComparableWith::equal(
                    __it.borrow().iter_deref(),
                    two.as_pointer().clone(),
                )
            {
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
            while <RandomAccessIterator<Eq>>::not_equal(__it.as_pointer(), __last.as_pointer())
                && !WeaklyEqualityComparableWith::equal(
                    __it.borrow().iter_deref(),
                    nine.as_pointer().clone(),
                )
            {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        }))
        .as_pointer(),
        Rc::new(RefCell::new(eqs.decay().end())).as_pointer(),
    ) {
        (__tmp_1, __tmp_2) => {
            WeaklyEqualityComparableWith::equal((__tmp_1).clone(), (__tmp_2).clone())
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
            while <RandomAccessIterator<Cmp>>::not_equal(__it.as_pointer(), __last.as_pointer())
                && !WeaklyEqualityComparableWith::equal(
                    __it.borrow().iter_deref(),
                    three.as_pointer().clone(),
                )
            {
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
            while <RandomAccessIterator<Free>>::not_equal(__it.as_pointer(), __last.as_pointer())
                && !WeaklyEqualityComparableWith::equal(
                    __it.borrow().iter_deref(),
                    ftwo.as_pointer().clone(),
                )
            {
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
impl PartiallyOrderedWith for Cmp {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Cmp::operator_cmp(lhs.clone(), rhs.clone()) == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Cmp::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Cmp::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Less
    }
}
impl WeaklyEqualityComparableWith for Cmp {
    fn equal(this: Ptr<Self>, o: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
impl WeaklyEqualityComparableWith for Eq {
    fn equal(this: Ptr<Self>, o: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
impl WeaklyEqualityComparableWith for Free {
    fn equal(a: Ptr<Free>, b: Ptr<Free>) -> bool {
        return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
    }
}
pub fn __cpp2rust_init_globals() {}
