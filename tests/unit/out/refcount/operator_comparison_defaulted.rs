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
}
impl LessThanComparable for Cmp {
    fn less(this: Ptr<Self>, _a0: Ptr<Self>) -> bool {
        Cmp::operator_cmp(this.clone(), _a0.clone()) == std::cmp::Ordering::Less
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
impl LessThanComparable for Both {
    fn less(this: Ptr<Self>, _a0: Ptr<Self>) -> bool {
        Both::operator_cmp(this.clone(), _a0.clone()) == std::cmp::Ordering::Less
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
impl LessThanComparable for OrdOnly {
    fn less(this: Ptr<Self>, _a0: Ptr<Self>) -> bool {
        OrdOnly::operator_cmp(this.clone(), _a0.clone()) == std::cmp::Ordering::Less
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
}
impl LessThanComparable for Inner {
    fn less(this: Ptr<Self>, _a0: Ptr<Self>) -> bool {
        Inner::operator_cmp(this.clone(), _a0.clone()) == std::cmp::Ordering::Less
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
}
impl LessThanComparable for Outer {
    fn less(this: Ptr<Self>, _a0: Ptr<Self>) -> bool {
        Outer::operator_cmp(this.clone(), _a0.clone()) == std::cmp::Ordering::Less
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
}
impl LessThanComparable for Secondary {
    fn less(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return ({ Secondary::operator_cmp((this).clone(), (_a0).clone()) })
            == std::cmp::Ordering::Less;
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
}
impl LessThanComparable for PtrMember {
    fn less(this: Ptr<Self>, _a0: Ptr<Self>) -> bool {
        PtrMember::operator_cmp(this.clone(), _a0.clone()) == std::cmp::Ordering::Less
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
    assert!(({ WeaklyEqualityComparableWith::equal(e1.as_pointer(), e2.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(e1.as_pointer(), e3.as_pointer(),) }));
    let c1: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 2 }));
    let c2: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 3 }));
    let c3: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 2, b: 0 }));
    let c4: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 9 }));
    assert!(({ Cmp::operator_cmp(c1.as_pointer(), c2.as_pointer(),) }) == std::cmp::Ordering::Less);
    assert!(
        ({ Cmp::operator_cmp(c3.as_pointer(), c4.as_pointer(),) }) == std::cmp::Ordering::Greater
    );
    assert!(({ WeaklyEqualityComparableWith::equal(c1.as_pointer(), c1.as_pointer(),) }));
    assert!(
        ({ Cmp::operator_cmp(c1.as_pointer(), c2.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) })
    );
    let b1: Value<Both> = Rc::new(RefCell::new(Both { a: 1 }));
    let b2: Value<Both> = Rc::new(RefCell::new(Both { a: 2 }));
    assert!(
        ({ Both::operator_cmp(b1.as_pointer(), b2.as_pointer(),) }) == std::cmp::Ordering::Less
    );
    assert!(({ WeaklyEqualityComparableWith::equal(b2.as_pointer(), b2.as_pointer(),) }));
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
    assert!(({ WeaklyEqualityComparableWith::equal(x1.as_pointer(), x3.as_pointer(),) }));
    assert!(
        ({ Outer::operator_cmp(x2.as_pointer(), x1.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) })
    );
    let s1: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 1 }));
    let s2: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 2 }));
    assert!(({ WeaklyEqualityComparableWith::not_equal(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ LessThanComparable::less(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::greater_equal(s2.as_pointer(), s1.as_pointer(),) }));
    assert!(!({ LessThanComparable::less(s2.as_pointer(), s1.as_pointer(),) }));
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
    assert!(({ WeaklyEqualityComparableWith::equal(p1.as_pointer(), p3.as_pointer(),) }));
    assert!(
        ({ PtrMember::operator_cmp(p2.as_pointer(), p1.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) })
    );
    return 0;
}
impl PartiallyOrderedWith for Both {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Both::operator_cmp(lhs.clone(), rhs.clone()) == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Both::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Both::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Less
    }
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
impl PartiallyOrderedWith for Inner {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Inner::operator_cmp(lhs.clone(), rhs.clone()) == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Inner::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Inner::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Less
    }
}
impl PartiallyOrderedWith for OrdOnly {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        OrdOnly::operator_cmp(lhs.clone(), rhs.clone()) == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        OrdOnly::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        OrdOnly::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Less
    }
}
impl PartiallyOrderedWith for Outer {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Outer::operator_cmp(lhs.clone(), rhs.clone()) == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Outer::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Outer::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Less
    }
}
impl PartiallyOrderedWith for PtrMember {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        PtrMember::operator_cmp(lhs.clone(), rhs.clone()) == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        PtrMember::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        PtrMember::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Less
    }
}
impl PartiallyOrderedWith for Secondary {
    fn greater_equal(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return ({ Secondary::operator_cmp((this).clone(), (_a0).clone()) })
            != std::cmp::Ordering::Less;
    }
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Secondary::operator_cmp(lhs.clone(), rhs.clone()) == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        Secondary::operator_cmp(lhs.clone(), rhs.clone()) != std::cmp::Ordering::Greater
    }
}
impl WeaklyEqualityComparableWith for Both {
    fn equal(this: Ptr<Self>, _a0: Ptr<Both>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
}
impl WeaklyEqualityComparableWith for Cmp {
    fn equal(this: Ptr<Self>, _a0: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
impl WeaklyEqualityComparableWith for Eq {
    fn equal(this: Ptr<Self>, _a0: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
impl WeaklyEqualityComparableWith for Inner {
    fn equal(this: Ptr<Self>, _a0: Ptr<Inner>) -> bool {
        return ({ this.with(|__s| __s.x) } == { _a0.with(|__s| __s.x) });
    }
}
impl WeaklyEqualityComparableWith for Outer {
    fn equal(this: Ptr<Self>, _a0: Ptr<Outer>) -> bool {
        return ({ WeaklyEqualityComparableWith::equal(field_ptr!(this, i), field_ptr!(_a0, i)) })
            && ({ this.with(|__s| __s.y) } == { _a0.with(|__s| __s.y) });
    }
}
impl WeaklyEqualityComparableWith for PtrMember {
    fn equal(this: Ptr<Self>, _a0: Ptr<PtrMember>) -> bool {
        return ({ this.with(|__s| __s.p.clone()) } == { _a0.with(|__s| __s.p.clone()) });
    }
}
impl WeaklyEqualityComparableWith for Secondary {
    fn equal(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    fn not_equal(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return !({ WeaklyEqualityComparableWith::equal((this).clone(), (_a0).clone()) });
    }
}
pub fn __cpp2rust_init_globals() {}
