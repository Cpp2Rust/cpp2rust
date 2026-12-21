#![feature(arbitrary_self_types)]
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Eq {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Eq {
    pub fn operator_eq(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Eq>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Cmp {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Cmp {
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Cmp>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.b)), &(_a0.with(|__s| __s.b))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Cmp>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Both {
    #[offset(0)]
    pub a: i32,
}
impl Both {
    pub fn operator_eq(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Both>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Both>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct OrdOnly {
    #[offset(0)]
    pub a: i32,
}
impl OrdOnly {
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<OrdOnly>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
impl Inner {
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Inner>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.x)), &(_a0.with(|__s| __s.x))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Inner>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.x) } == { _a0.with(|__s| __s.x) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(4)]
    pub i: Inner,
    #[offset(4)]
    pub y: i32,
}
impl Outer {
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Outer>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                ({
                    field_ptr!(this, i)
                        .bind_lvalue_const()
                        .operator_cmp(LvalueRef::bind(field_ptr!(_a0, i)))
                }),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.y)), &(_a0.with(|__s| __s.y))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Outer>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({
            field_ptr!(this, i)
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(field_ptr!(_a0, i)))
        }) && ({ this.with(|__s| __s.y) } == { _a0.with(|__s| __s.y) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Secondary {
    #[offset(0)]
    pub a: i32,
}
impl Secondary {
    pub fn operator_eq(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_ne(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return !({
            (this)
                .clone()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind((_a0).clone()))
        });
    }
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Secondary>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_lt(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return libcc2rs::is_lt(
            ({
                (this)
                    .clone()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind((_a0).clone()))
            }),
        );
    }
    pub fn operator_ge(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return libcc2rs::is_gteq(
            ({
                (this)
                    .clone()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind((_a0).clone()))
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct PtrMember {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl PtrMember {
    pub fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<PtrMember>>,
    ) -> libcc2rs::StrongOrdering {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &(this.with(|__s| __s.p.clone())),
                    &(_a0.with(|__s| __s.p.clone())),
                )),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(self: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<PtrMember>>) -> bool {
        let this = self.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } == { _a0.with(|__s| __s.p.clone()) });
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
    assert!(
        ({
            e1.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(e2.as_pointer()))
        })
    );
    assert!(
        (!({
            e1.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(e3.as_pointer()))
        }))
    );
    let c1: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 2 }));
    let c2: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 3 }));
    let c3: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 2, b: 0 }));
    let c4: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 9 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                c1.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(c2.as_pointer()))
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                c3.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(c4.as_pointer()))
            })
        ))
    );
    assert!(
        ({
            c1.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(c1.as_pointer()))
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    c1.as_pointer()
                        .bind_lvalue_const()
                        .operator_cmp(LvalueRef::bind(c2.as_pointer()))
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
    let b1: Value<Both> = Rc::new(RefCell::new(Both { a: 1 }));
    let b2: Value<Both> = Rc::new(RefCell::new(Both { a: 2 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                b1.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(b2.as_pointer()))
            })
        ))
    );
    assert!(
        ({
            b2.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(b2.as_pointer()))
        })
    );
    let o1: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 1 }));
    let o2: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 2 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                o1.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(o2.as_pointer()))
            })
        ))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    o2.as_pointer()
                        .bind_lvalue_const()
                        .operator_cmp(LvalueRef::bind(o1.as_pointer()))
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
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
        (libcc2rs::is_lt(
            ({
                x1.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(x2.as_pointer()))
            })
        ))
    );
    assert!(
        ({
            x1.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(x3.as_pointer()))
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    x2.as_pointer()
                        .bind_lvalue_const()
                        .operator_cmp(LvalueRef::bind(x1.as_pointer()))
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    let s1: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 1 }));
    let s2: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 2 }));
    assert!(
        ({
            s1.as_pointer()
                .bind_lvalue_const()
                .operator_ne(LvalueRef::bind(s2.as_pointer()))
        })
    );
    assert!(
        ({
            s1.as_pointer()
                .bind_lvalue_const()
                .operator_lt(LvalueRef::bind(s2.as_pointer()))
        })
    );
    assert!(
        ({
            s2.as_pointer()
                .bind_lvalue_const()
                .operator_ge(LvalueRef::bind(s1.as_pointer()))
        })
    );
    assert!(
        (!({
            s2.as_pointer()
                .bind_lvalue_const()
                .operator_lt(LvalueRef::bind(s1.as_pointer()))
        }))
    );
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    let p1: Value<PtrMember> = Rc::new(RefCell::new(PtrMember { p: arr.decay() }));
    let p2: Value<PtrMember> = Rc::new(RefCell::new(PtrMember {
        p: arr.decay().offset((1) as isize),
    }));
    let p3: Value<PtrMember> = Rc::new(RefCell::new(PtrMember { p: arr.decay() }));
    assert!(
        (libcc2rs::is_lt(
            ({
                p1.as_pointer()
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(p2.as_pointer()))
            })
        ))
    );
    assert!(
        ({
            p1.as_pointer()
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(p3.as_pointer()))
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    p2.as_pointer()
                        .bind_lvalue_const()
                        .operator_cmp(LvalueRef::bind(p1.as_pointer()))
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
