extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl WeaklyEqualityComparableWith for Defaulted {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let _a0: Ptr<Defaulted> = this.clone().clone();
        let _a1: Ptr<Defaulted> = __rhs.clone();
        return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) })
            && ({ _a0.with(|__s| __s.b) } == { _a1.with(|__s| __s.b) });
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
#[byte_size(8)]
pub struct Defaulted {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn operator_cmp_0(_a0: Ptr<DefaultedOrd>, _a1: Ptr<DefaultedOrd>) -> std::cmp::Ordering {
    {
        let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
            &(_a0.with(|__s| __s.a)),
            &(_a1.with(|__s| __s.a)),
        )));
        if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
            return (*cmp.borrow_mut());
        }
    }
    return (*libcc2rs::strong_ordering_equal().upgrade().deref());
}
impl WeaklyEqualityComparableWith for DefaultedOrd {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let _a0: Ptr<DefaultedOrd> = this.clone().clone();
        let _a1: Ptr<DefaultedOrd> = __rhs.clone();
        return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) });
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
pub struct DefaultedOrd {
    #[offset(0)]
    pub a: i32,
}
impl CppLess for DefaultedOrd {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        operator_cmp_0(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl WeaklyEqualityComparableWith for Inline {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let x: Ptr<Inline> = this.clone().clone();
        let y: Ptr<Inline> = __rhs.clone();
        return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
    }
}
pub fn operator_lt_1(x: Ptr<Inline>, y: Ptr<Inline>) -> bool {
    return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) });
}
pub fn operator_add_2(x: Ptr<Inline>, y: Ptr<Inline>) -> Inline {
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
)]
#[byte_size(4)]
pub struct Inline {
    #[offset(0)]
    pub a: i32,
}
impl CppLess for Inline {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        operator_lt_1(__lhs.clone(), __rhs.clone())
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
pub struct OutOfLine {
    #[offset(0)]
    pub a: i32,
}
impl WeaklyEqualityComparableWith for OutOfLine {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let x: Ptr<OutOfLine> = this.clone().clone();
        let y: Ptr<OutOfLine> = __rhs.clone();
        return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
    }
}
pub fn operator_ne_3(x: Ptr<OutOfLine>, y: Ptr<OutOfLine>) -> bool {
    return !({ WeaklyEqualityComparableWith::equal((x).clone(), (y).clone()) });
}
impl WeaklyEqualityComparableWith for Tmpl_int_ {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let x: Ptr<Tmpl_int_> = this.clone().clone();
        let y: Ptr<Tmpl_int_> = __rhs.clone();
        return ({ x.with(|__s| __s.v) } == { y.with(|__s| __s.v) });
    }
}
pub fn operator_lt_4(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_int_>) -> bool {
    return ({ x.with(|__s| __s.v) } < { y.with(|__s| __s.v) });
}
pub fn operator_eq_5(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_long_>) -> bool {
    return ({ (x.with(|__s| __s.v) as i64) } == { y.with(|__s| __s.v) });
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
pub struct Tmpl_int_ {
    #[offset(0)]
    pub v: i32,
}
impl CppLess for Tmpl_int_ {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        operator_lt_4(__lhs.clone(), __rhs.clone())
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
#[byte_size(8)]
pub struct Tmpl_long_ {
    #[offset(0)]
    pub v: i64,
}
impl WeaklyEqualityComparableWith for TmplDefaulted_int_ {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let _a0: Ptr<TmplDefaulted_int_> = this.clone().clone();
        let _a1: Ptr<TmplDefaulted_int_> = __rhs.clone();
        return ({ _a0.with(|__s| __s.v) } == { _a1.with(|__s| __s.v) });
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
    assert!(({ operator_cmp_0(o1.as_pointer(), o2.as_pointer(),) }) == std::cmp::Ordering::Less);
    assert!(({ operator_cmp_0(o2.as_pointer(), o1.as_pointer(),) }) == std::cmp::Ordering::Greater);
    assert!(({ WeaklyEqualityComparableWith::equal(o1.as_pointer(), o1.as_pointer(),) }));
    assert!(
        ({ operator_cmp_0(o1.as_pointer(), o2.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) })
    );
    let i1: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    let i2: Value<Inline> = Rc::new(RefCell::new(Inline { a: 2 }));
    let i3: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    assert!(({ WeaklyEqualityComparableWith::equal(i1.as_pointer(), i3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(({ operator_lt_1(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(!({ operator_lt_1(i2.as_pointer(), i1.as_pointer(),) }));
    assert!(
        ({
            let _x: Value<Inline> = Rc::new(RefCell::new(
                ({ operator_add_2(i1.as_pointer(), i2.as_pointer()) }),
            ));
            let _y: Value<Inline> = Rc::new(RefCell::new(Inline { a: 3 }));
            WeaklyEqualityComparableWith::equal(_x.as_pointer(), _y.as_pointer())
        })
    );
    let f1: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f2: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f3: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 5 }));
    assert!(({ WeaklyEqualityComparableWith::equal(f1.as_pointer(), f2.as_pointer(),) }));
    assert!(({ operator_ne_3(f1.as_pointer(), f3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(f1.as_pointer(), f3.as_pointer(),) }));
    let t1: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    let t2: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 2 }));
    let t3: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    assert!(({ WeaklyEqualityComparableWith::equal(t1.as_pointer(), t3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(t1.as_pointer(), t2.as_pointer(),) }));
    assert!(({ operator_lt_4(t1.as_pointer(), t2.as_pointer(),) }));
    let u1: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 1_i64 }));
    let u2: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 2_i64 }));
    assert!(({ operator_eq_5(t1.as_pointer(), u1.as_pointer(),) }));
    assert!(!({ operator_eq_5(t1.as_pointer(), u2.as_pointer(),) }));
    let v1: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v2: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v3: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 8 }));
    assert!(({ WeaklyEqualityComparableWith::equal(v1.as_pointer(), v2.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(v1.as_pointer(), v3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(v1.as_pointer(), v3.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
