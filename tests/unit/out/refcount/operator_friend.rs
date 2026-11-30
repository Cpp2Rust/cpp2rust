extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_eq_0(_a0: Ptr<Defaulted>, _a1: Ptr<Defaulted>) -> bool {
    return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) })
        && ({ _a0.with(|__s| __s.b) } == { _a1.with(|__s| __s.b) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Defaulted {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl CppEq for Defaulted {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_eq_0(__lhs.clone(), __rhs.clone())
    }
}
pub fn operator_cmp_1(_a0: Ptr<DefaultedOrd>, _a1: Ptr<DefaultedOrd>) -> std::cmp::Ordering {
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
pub fn operator_eq_2(_a0: Ptr<DefaultedOrd>, _a1: Ptr<DefaultedOrd>) -> bool {
    return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct DefaultedOrd {
    #[offset(0)]
    pub a: i32,
}
impl CppLess for DefaultedOrd {
    fn less(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_cmp_1(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for DefaultedOrd {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_eq_2(__lhs.clone(), __rhs.clone())
    }
}
pub fn operator_eq_3(x: Ptr<Inline>, y: Ptr<Inline>) -> bool {
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
}
pub fn operator_lt_4(x: Ptr<Inline>, y: Ptr<Inline>) -> bool {
    return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) });
}
pub fn operator_add_5(x: Ptr<Inline>, y: Ptr<Inline>) -> Inline {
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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct Inline {
    #[offset(0)]
    pub a: i32,
}
impl CppLess for Inline {
    fn less(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_lt_4(__lhs.clone(), __rhs.clone())
    }
}
impl CppEq for Inline {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_eq_3(__lhs.clone(), __rhs.clone())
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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct OutOfLine {
    #[offset(0)]
    pub a: i32,
}
impl CppEq for OutOfLine {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_eq_6(__lhs.clone(), __rhs.clone())
    }
}
pub fn operator_eq_6(x: Ptr<OutOfLine>, y: Ptr<OutOfLine>) -> bool {
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
}
pub fn operator_ne_7(x: Ptr<OutOfLine>, y: Ptr<OutOfLine>) -> bool {
    return !({ operator_eq_6((x).clone(), (y).clone()) });
}
pub fn operator_eq_8(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_int_>) -> bool {
    return ({ x.with(|__s| __s.v) } == { y.with(|__s| __s.v) });
}
pub fn operator_lt_9(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_int_>) -> bool {
    return ({ x.with(|__s| __s.v) } < { y.with(|__s| __s.v) });
}
pub fn operator_eq_10(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_long_>) -> bool {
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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct Tmpl_int_ {
    #[offset(0)]
    pub v: i32,
}
impl CppLess for Tmpl_int_ {
    fn less(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_lt_9(__lhs.clone(), __rhs.clone())
    }
}
impl CppEq for Tmpl_int_ {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_eq_8(__lhs.clone(), __rhs.clone())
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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Tmpl_long_ {
    #[offset(0)]
    pub v: i64,
}
pub fn operator_eq_11(_a0: Ptr<TmplDefaulted_int_>, _a1: Ptr<TmplDefaulted_int_>) -> bool {
    return ({ _a0.with(|__s| __s.v) } == { _a1.with(|__s| __s.v) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct TmplDefaulted_int_ {
    #[offset(0)]
    pub v: i32,
}
impl CppEq for TmplDefaulted_int_ {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_eq_11(__lhs.clone(), __rhs.clone())
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d1: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d2: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d3: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 3 }));
    assert!(({ operator_eq_0(d1.as_pointer(), d2.as_pointer(),) }));
    assert!(!({ operator_eq_0(d1.as_pointer(), d3.as_pointer(),) }));
    assert!(!({ operator_eq_0(d1.as_pointer(), d3.as_pointer(),) }));
    let o1: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 1 }));
    let o2: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 2 }));
    assert!(({ operator_cmp_1(o1.as_pointer(), o2.as_pointer(),) }) == std::cmp::Ordering::Less);
    assert!(({ operator_cmp_1(o2.as_pointer(), o1.as_pointer(),) }) == std::cmp::Ordering::Greater);
    assert!(({ operator_eq_2(o1.as_pointer(), o1.as_pointer(),) }));
    assert!(
        ({ operator_cmp_1(o1.as_pointer(), o2.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) })
    );
    let i1: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    let i2: Value<Inline> = Rc::new(RefCell::new(Inline { a: 2 }));
    let i3: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    assert!(({ operator_eq_3(i1.as_pointer(), i3.as_pointer(),) }));
    assert!(!({ operator_eq_3(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(({ operator_lt_4(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(!({ operator_lt_4(i2.as_pointer(), i1.as_pointer(),) }));
    assert!(
        ({
            let _x: Value<Inline> = Rc::new(RefCell::new(
                ({ operator_add_5(i1.as_pointer(), i2.as_pointer()) }),
            ));
            let _y: Value<Inline> = Rc::new(RefCell::new(Inline { a: 3 }));
            operator_eq_3(_x.as_pointer(), _y.as_pointer())
        })
    );
    let f1: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f2: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f3: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 5 }));
    assert!(({ operator_eq_6(f1.as_pointer(), f2.as_pointer(),) }));
    assert!(({ operator_ne_7(f1.as_pointer(), f3.as_pointer(),) }));
    assert!(!({ operator_eq_6(f1.as_pointer(), f3.as_pointer(),) }));
    let t1: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    let t2: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 2 }));
    let t3: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    assert!(({ operator_eq_8(t1.as_pointer(), t3.as_pointer(),) }));
    assert!(!({ operator_eq_8(t1.as_pointer(), t2.as_pointer(),) }));
    assert!(({ operator_lt_9(t1.as_pointer(), t2.as_pointer(),) }));
    let u1: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 1_i64 }));
    let u2: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 2_i64 }));
    assert!(({ operator_eq_10(t1.as_pointer(), u1.as_pointer(),) }));
    assert!(!({ operator_eq_10(t1.as_pointer(), u2.as_pointer(),) }));
    let v1: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v2: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v3: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 8 }));
    assert!(({ operator_eq_11(v1.as_pointer(), v2.as_pointer(),) }));
    assert!(!({ operator_eq_11(v1.as_pointer(), v3.as_pointer(),) }));
    assert!(!({ operator_eq_11(v1.as_pointer(), v3.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
