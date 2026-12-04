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
#[byte_size(8)]
pub struct Defaulted {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl ThreeWayComparable for DefaultedOrd {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(_a0: Ptr<DefaultedOrd>, _a1: Ptr<DefaultedOrd>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(_a0.with(|__s| __s.a)), &(_a1.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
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
    PartiallyOrderedWith,
)]
#[three_way(ThreeWayComparable::three_way)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct DefaultedOrd {
    #[offset(0)]
    pub a: i32,
}
impl LessThanComparable for DefaultedOrd {
    fn less(_a0: Ptr<Self>, _a1: Ptr<Self>) -> bool {
        libcc2rs::is_lt(ThreeWayComparable::three_way(_a0, _a1.clone()))
    }
}
impl LessThanComparable for Inline {
    fn less(x: Ptr<Inline>, y: Ptr<Inline>) -> bool {
        return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) });
    }
}
pub fn operator_add_0(x: Ptr<Inline>, y: Ptr<Inline>) -> Inline {
    return Inline {
        a: ({ x.with(|__s| __s.a) } + { y.with(|__s| __s.a) }),
    };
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
pub struct Inline {
    #[offset(0)]
    pub a: i32,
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
pub struct OutOfLine {
    #[offset(0)]
    pub a: i32,
}
impl LessThanComparable for Tmpl_int_ {
    fn less(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_int_>) -> bool {
        return ({ x.with(|__s| __s.v) } < { y.with(|__s| __s.v) });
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
pub struct Tmpl_int_ {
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
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Tmpl_long_ {
    #[offset(0)]
    pub v: i64,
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
pub struct TmplDefaulted_int_ {
    #[offset(0)]
    pub v: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d1: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d2: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d3: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 3 }));
    assert!(({ WeaklyEqualityComparableWith::equal(d1.as_pointer(), d2.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(d1.as_pointer(), d3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(d1.as_pointer(), d3.as_pointer(),) }));
    let o1: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 1 }));
    let o2: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 2 }));
    assert!(libcc2rs::is_lt(
        ({ ThreeWayComparable::three_way(o1.as_pointer(), o2.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gt(
        ({ ThreeWayComparable::three_way(o2.as_pointer(), o1.as_pointer(),) })
    ));
    assert!(({ WeaklyEqualityComparableWith::equal(o1.as_pointer(), o1.as_pointer(),) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({ ThreeWayComparable::three_way(o1.as_pointer(), o2.as_pointer()) }),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let i1: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    let i2: Value<Inline> = Rc::new(RefCell::new(Inline { a: 2 }));
    let i3: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    assert!(({ WeaklyEqualityComparableWith::equal(i1.as_pointer(), i3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(({ LessThanComparable::less(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(!({ LessThanComparable::less(i2.as_pointer(), i1.as_pointer(),) }));
    assert!(
        ({
            let _x: Value<Inline> = Rc::new(RefCell::new(
                ({ operator_add_0(i1.as_pointer(), i2.as_pointer()) }),
            ));
            let _y: Value<Inline> = Rc::new(RefCell::new(Inline { a: 3 }));
            WeaklyEqualityComparableWith::equal(_x.as_pointer(), _y.as_pointer())
        })
    );
    let f1: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f2: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f3: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 5 }));
    assert!(({ WeaklyEqualityComparableWith::equal(f1.as_pointer(), f2.as_pointer(),) }));
    assert!(({ WeaklyEqualityComparableWith::not_equal(f1.as_pointer(), f3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(f1.as_pointer(), f3.as_pointer(),) }));
    let t1: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    let t2: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 2 }));
    let t3: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    assert!(({ WeaklyEqualityComparableWith::equal(t1.as_pointer(), t3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(t1.as_pointer(), t2.as_pointer(),) }));
    assert!(({ LessThanComparable::less(t1.as_pointer(), t2.as_pointer(),) }));
    let u1: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 1_i64 }));
    let u2: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 2_i64 }));
    assert!(({ WeaklyEqualityComparableWith::equal(t1.as_pointer(), u1.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(t1.as_pointer(), u2.as_pointer(),) }));
    let v1: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v2: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v3: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 8 }));
    assert!(({ WeaklyEqualityComparableWith::equal(v1.as_pointer(), v2.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(v1.as_pointer(), v3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(v1.as_pointer(), v3.as_pointer(),) }));
    return 0;
}
impl WeaklyEqualityComparableWith for Defaulted {
    fn equal(_a0: Ptr<Defaulted>, _a1: Ptr<Defaulted>) -> bool {
        return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) })
            && ({ _a0.with(|__s| __s.b) } == { _a1.with(|__s| __s.b) });
    }
}
impl WeaklyEqualityComparableWith for DefaultedOrd {
    fn equal(_a0: Ptr<DefaultedOrd>, _a1: Ptr<DefaultedOrd>) -> bool {
        return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) });
    }
}
impl WeaklyEqualityComparableWith for Inline {
    fn equal(x: Ptr<Inline>, y: Ptr<Inline>) -> bool {
        return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
    }
}
impl WeaklyEqualityComparableWith for OutOfLine {
    fn equal(x: Ptr<OutOfLine>, y: Ptr<OutOfLine>) -> bool {
        return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
    }
    fn not_equal(x: Ptr<OutOfLine>, y: Ptr<OutOfLine>) -> bool {
        return !({ WeaklyEqualityComparableWith::equal((x).clone(), (y).clone()) });
    }
}
impl WeaklyEqualityComparableWith for TmplDefaulted_int_ {
    fn equal(_a0: Ptr<TmplDefaulted_int_>, _a1: Ptr<TmplDefaulted_int_>) -> bool {
        return ({ _a0.with(|__s| __s.v) } == { _a1.with(|__s| __s.v) });
    }
}
impl WeaklyEqualityComparableWith for Tmpl_int_ {
    fn equal(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_int_>) -> bool {
        return ({ x.with(|__s| __s.v) } == { y.with(|__s| __s.v) });
    }
}
impl WeaklyEqualityComparableWith<Tmpl_int_> for Tmpl_long_ {
    fn equal(lhs: Ptr<Self>, rhs: Ptr<Tmpl_int_>) -> bool {
        <Tmpl_int_ as WeaklyEqualityComparableWith<Tmpl_long_>>::equal(rhs, lhs)
    }
}
impl WeaklyEqualityComparableWith<Tmpl_long_> for Tmpl_int_ {
    fn equal(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_long_>) -> bool {
        return ({ (x.with(|__s| __s.v) as i64) } == { y.with(|__s| __s.v) });
    }
}
pub fn __cpp2rust_init_globals() {}
