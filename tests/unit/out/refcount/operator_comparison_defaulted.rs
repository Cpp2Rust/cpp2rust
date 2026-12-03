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
#[byte_size(8)]
pub struct Eq {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Eq {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
impl CppEq for Eq {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Eq::operator_eq(__lhs.clone(), __rhs.clone())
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
pub struct Cmp {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Cmp {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Cmp>) -> std::cmp::Ordering {
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.a)),
                &(_a0.with(|__s| __s.a)),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.b)),
                &(_a0.with(|__s| __s.b)),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
impl CppLess for Cmp {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Cmp::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for Cmp {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Cmp::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Equal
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
pub struct Both {
    #[offset(0)]
    pub a: i32,
}
impl Both {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Both>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Both>) -> std::cmp::Ordering {
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.a)),
                &(_a0.with(|__s| __s.a)),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
}
impl CppLess for Both {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Both::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for Both {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Both::operator_eq(__lhs.clone(), __rhs.clone())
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
pub struct OrdOnly {
    #[offset(0)]
    pub a: i32,
}
impl OrdOnly {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<OrdOnly>) -> std::cmp::Ordering {
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.a)),
                &(_a0.with(|__s| __s.a)),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
}
impl CppLess for OrdOnly {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        OrdOnly::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for OrdOnly {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        OrdOnly::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Equal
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
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
impl Inner {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Inner>) -> std::cmp::Ordering {
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.x)),
                &(_a0.with(|__s| __s.x)),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Inner>) -> bool {
        return ({ this.with(|__s| __s.x) } == { _a0.with(|__s| __s.x) });
    }
}
impl CppLess for Inner {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Inner::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for Inner {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Inner::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Equal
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
pub struct Outer {
    #[offset(0)]
    #[byte_size(4)]
    pub i: Inner,
    #[offset(4)]
    pub y: i32,
}
impl Outer {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Outer>) -> std::cmp::Ordering {
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(
                ({ Inner::operator_cmp(field_ptr!(this, i), field_ptr!(_a0, i)) }),
            ));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.y)),
                &(_a0.with(|__s| __s.y)),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Outer>) -> bool {
        return ({ Inner::operator_eq(field_ptr!(this, i), field_ptr!(_a0, i)) })
            && ({ this.with(|__s| __s.y) } == { _a0.with(|__s| __s.y) });
    }
}
impl CppLess for Outer {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Outer::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for Outer {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Outer::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Equal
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
pub struct Secondary {
    #[offset(0)]
    pub a: i32,
}
impl Secondary {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_ne(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return !({ Secondary::operator_eq((this).clone(), (_a0).clone()) });
    }
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Secondary>) -> std::cmp::Ordering {
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.a)),
                &(_a0.with(|__s| __s.a)),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_lt(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return ({ Secondary::operator_cmp((this).clone(), (_a0).clone()) })
            == std::cmp::Ordering::Less;
    }
    pub fn operator_ge(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return ({ Secondary::operator_cmp((this).clone(), (_a0).clone()) })
            != std::cmp::Ordering::Less;
    }
}
impl CppLess for Secondary {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Secondary::operator_lt(__lhs.clone(), __rhs.clone())
    }
}
impl CppEq for Secondary {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        Secondary::operator_eq(__lhs.clone(), __rhs.clone())
    }
}
#[derive(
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
pub struct PtrMember {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl PtrMember {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<PtrMember>) -> std::cmp::Ordering {
        {
            let cmp: Value<std::cmp::Ordering> = Rc::new(RefCell::new(std::cmp::Ord::cmp(
                &(this.with(|__s| __s.p.clone())),
                &(_a0.with(|__s| __s.p.clone())),
            )));
            if !(({ (*cmp.borrow()) }) == std::cmp::Ordering::Equal) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<PtrMember>) -> bool {
        return ({ this.with(|__s| __s.p.clone()) } == { _a0.with(|__s| __s.p.clone()) });
    }
}
impl CppLess for PtrMember {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        PtrMember::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for PtrMember {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        PtrMember::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Equal
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let e1: Value<Eq> = Rc::new(RefCell::new(Eq { a: 1, b: 2 }));
    let e2: Value<Eq> = Rc::new(RefCell::new(Eq { a: 1, b: 2 }));
    let e3: Value<Eq> = Rc::new(RefCell::new(Eq { a: 1, b: 3 }));
    assert!(({ Eq::operator_eq(e1.as_pointer(), e2.as_pointer(),) }));
    assert!(!({ Eq::operator_eq(e1.as_pointer(), e3.as_pointer(),) }));
    let c1: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 2 }));
    let c2: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 3 }));
    let c3: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 2, b: 0 }));
    let c4: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 9 }));
    assert!(({ Cmp::operator_cmp(c1.as_pointer(), c2.as_pointer(),) }) == std::cmp::Ordering::Less);
    assert!(
        ({ Cmp::operator_cmp(c3.as_pointer(), c4.as_pointer(),) }) == std::cmp::Ordering::Greater
    );
    assert!(({ Cmp::operator_eq(c1.as_pointer(), c1.as_pointer(),) }));
    assert!(
        ({ Cmp::operator_cmp(c1.as_pointer(), c2.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) })
    );
    let b1: Value<Both> = Rc::new(RefCell::new(Both { a: 1 }));
    let b2: Value<Both> = Rc::new(RefCell::new(Both { a: 2 }));
    assert!(
        ({ Both::operator_cmp(b1.as_pointer(), b2.as_pointer(),) }) == std::cmp::Ordering::Less
    );
    assert!(({ Both::operator_eq(b2.as_pointer(), b2.as_pointer(),) }));
    let o1: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 1 }));
    let o2: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 2 }));
    assert!(
        ({ OrdOnly::operator_cmp(o1.as_pointer(), o2.as_pointer(),) }) == std::cmp::Ordering::Less
    );
    assert!(
        ({ OrdOnly::operator_cmp(o2.as_pointer(), o1.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) })
    );
    let x1: Value<Outer> = Rc::new(RefCell::new(Outer {
        i: Inner { x: 1 },
        y: 9,
    }));
    let x2: Value<Outer> = Rc::new(RefCell::new(Outer {
        i: Inner { x: 2 },
        y: 0,
    }));
    let x3: Value<Outer> = Rc::new(RefCell::new(Outer {
        i: Inner { x: 1 },
        y: 9,
    }));
    assert!(
        ({ Outer::operator_cmp(x1.as_pointer(), x2.as_pointer(),) }) == std::cmp::Ordering::Less
    );
    assert!(({ Outer::operator_eq(x1.as_pointer(), x3.as_pointer(),) }));
    assert!(
        ({ Outer::operator_cmp(x2.as_pointer(), x1.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) })
    );
    let s1: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 1 }));
    let s2: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 2 }));
    assert!(({ Secondary::operator_ne(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ Secondary::operator_lt(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ Secondary::operator_ge(s2.as_pointer(), s1.as_pointer(),) }));
    assert!(!({ Secondary::operator_lt(s2.as_pointer(), s1.as_pointer(),) }));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 0])));
    let p1: Value<PtrMember> = Rc::new(RefCell::new(PtrMember { p: arr.decay() }));
    let p2: Value<PtrMember> = Rc::new(RefCell::new(PtrMember {
        p: arr.decay().offset((1) as isize),
    }));
    let p3: Value<PtrMember> = Rc::new(RefCell::new(PtrMember { p: arr.decay() }));
    assert!(
        ({ PtrMember::operator_cmp(p1.as_pointer(), p2.as_pointer(),) })
            == std::cmp::Ordering::Less
    );
    assert!(({ PtrMember::operator_eq(p1.as_pointer(), p3.as_pointer(),) }));
    assert!(
        ({ PtrMember::operator_cmp(p2.as_pointer(), p1.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
