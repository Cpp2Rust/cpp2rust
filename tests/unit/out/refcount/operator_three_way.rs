extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let o = o.const_cast();
        if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_less().upgrade().deref());
        }
        if ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_greater().upgrade().deref());
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Defaulted {
    #[offset(0)]
    pub n: i32,
}
impl Defaulted {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Defaulted>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.n)), &(_a0.with(|__s| __s.n))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Defaulted>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ this.with(|__s| __s.n) } == { _a0.with(|__s| __s.n) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Descending {
    #[offset(0)]
    pub n: i32,
}
impl Descending {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Descending>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let o = o.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(o.with(|__s| __s.n)),
            &(this.with(|__s| __s.n)),
        ));
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Descending>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.n) } == { o.with(|__s| __s.n) });
    }
}
pub fn min_max_three_way_0() {
    let a: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { n: 1 }));
    let b: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { n: 2 }));
    assert!(
        (((libcc2rs::max(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
        .const_cast()
        .with(|__s| __s.n)
            == 2)
            && ((libcc2rs::min(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.n)
                == 1))
    );
    let c: Value<Descending> = Rc::new(RefCell::new(Descending { n: 1 }));
    let d: Value<Descending> = Rc::new(RefCell::new(Descending { n: 2 }));
    assert!(
        (((libcc2rs::max(
            (c.as_pointer()).bind_lvalue_const(),
            (d.as_pointer()).bind_lvalue_const()
        ))
        .const_cast()
        .with(|__s| __s.n)
            == 1)
            && ((libcc2rs::min(
                (c.as_pointer()).bind_lvalue_const(),
                (d.as_pointer()).bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.n)
                == 2))
    );
    let e: Value<Box<[Descending]>> = Rc::new(RefCell::new(Box::<[Descending]>::from(
        ([Descending { n: 1 }, Descending { n: 2 }]),
    )));
    let f: Value<Box<[Descending]>> = Rc::new(RefCell::new(Box::<[Descending]>::from(
        ([Descending { n: 1 }, Descending { n: 3 }]),
    )));
    assert!(
        ((elem!(
            (libcc2rs::max(
                (e.as_pointer()).bind_lvalue_const(),
                (f.as_pointer()).bind_lvalue_const()
            ))
            .const_cast()
            .decay(),
            1_usize
        )
        .with(|__s| __s.n)
            == 2)
            && (elem!(
                (libcc2rs::min(
                    (e.as_pointer()).bind_lvalue_const(),
                    (f.as_pointer()).bind_lvalue_const()
                ))
                .const_cast()
                .decay(),
                1_usize
            )
            .with(|__s| __s.n)
                == 3))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                S::operator_cmp(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                S::operator_cmp(
                    LvalueRef::bind(b.as_pointer()),
                    LvalueRef::bind(a.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                S::operator_cmp(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                S::operator_cmp(
                    LvalueRef::bind(b.as_pointer()),
                    LvalueRef::bind(a.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (!({
            S::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    S::operator_cmp(
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    ({ min_max_three_way_0() });
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Defaulted {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl ThreeWayComparable for Descending {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> libcc2rs::StrongOrdering {
        let a = a.const_cast();
        let b = b.const_cast();
        ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) })
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterResult = bool;
    fn greater(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_gt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type LessEqualResult = bool;
    fn less_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lteq(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterEqualResult = bool;
    fn greater_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_gteq(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            !({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
pub fn __cpp2rust_init_globals() {}
