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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Eq {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Eq {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Eq>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
operators!(
    Eq,
    is_equal = |__lhs, __rhs| {
        ({
            Eq::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            Eq::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Cmp>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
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
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Cmp>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
operators!(
    Cmp,
    is_equal = |__lhs, __rhs| {
        ({
            Cmp::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            Cmp::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            Cmp::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Both {
    #[offset(0)]
    pub a: i32,
}
impl Both {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Both>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Both>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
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
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
}
operators!(
    Both,
    is_equal = |__lhs, __rhs| {
        ({
            Both::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            Both::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                Both::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                Both::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                Both::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                Both::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            Both::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct OrdOnly {
    #[offset(0)]
    pub a: i32,
}
impl OrdOnly {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<OrdOnly>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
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
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
}
operators!(
    OrdOnly,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                OrdOnly::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                OrdOnly::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                OrdOnly::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                OrdOnly::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
impl Inner {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Inner>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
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
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Inner>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.x) } == { _a0.with(|__s| __s.x) });
    }
}
operators!(
    Inner,
    is_equal = |__lhs, __rhs| {
        ({
            Inner::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            Inner::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                Inner::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                Inner::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                Inner::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                Inner::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            Inner::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Outer>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                ({
                    Inner::operator_cmp(
                        LvalueRef::bind(field_ptr!(this, i)),
                        LvalueRef::bind(field_ptr!(_a0, i)),
                    )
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
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Outer>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({
            Inner::operator_eq(
                LvalueRef::bind(field_ptr!(this, i)),
                LvalueRef::bind(field_ptr!(_a0, i)),
            )
        }) && ({ this.with(|__s| __s.y) } == { _a0.with(|__s| __s.y) });
    }
}
operators!(
    Outer,
    is_equal = |__lhs, __rhs| {
        ({
            Outer::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            Outer::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                Outer::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                Outer::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                Outer::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                Outer::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            Outer::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Secondary {
    #[offset(0)]
    pub a: i32,
}
impl Secondary {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return !({
            Secondary::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((_a0).clone()),
            )
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Secondary>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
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
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return libcc2rs::is_lt(
            ({
                Secondary::operator_cmp(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((_a0).clone()),
                )
            }),
        );
    }
    pub fn operator_ge(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Secondary>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return libcc2rs::is_gteq(
            ({
                Secondary::operator_cmp(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((_a0).clone()),
                )
            }),
        );
    }
}
operators!(
    Secondary,
    is_equal = |__lhs, __rhs| {
        ({
            Secondary::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            Secondary::operator_ne(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            Secondary::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                Secondary::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                Secondary::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            Secondary::operator_ge(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            Secondary::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<PtrMember>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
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
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<PtrMember>>) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } == { _a0.with(|__s| __s.p.clone()) });
    }
}
operators!(
    PtrMember,
    is_equal = |__lhs, __rhs| {
        ({
            PtrMember::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            PtrMember::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                PtrMember::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                PtrMember::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                PtrMember::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                PtrMember::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            PtrMember::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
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
            Eq::operator_eq(
                LvalueRef::bind(e1.as_pointer()),
                LvalueRef::bind(e2.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            Eq::operator_eq(
                LvalueRef::bind(e1.as_pointer()),
                LvalueRef::bind(e3.as_pointer()),
            )
        }))
    );
    let c1: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 2 }));
    let c2: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 3 }));
    let c3: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 2, b: 0 }));
    let c4: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 9 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind(c1.as_pointer()),
                    LvalueRef::bind(c2.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind(c3.as_pointer()),
                    LvalueRef::bind(c4.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            Cmp::operator_eq(
                LvalueRef::bind(c1.as_pointer()),
                LvalueRef::bind(c1.as_pointer()),
            )
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    Cmp::operator_cmp(
                        LvalueRef::bind(c1.as_pointer()),
                        LvalueRef::bind(c2.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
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
                Both::operator_cmp(
                    LvalueRef::bind(b1.as_pointer()),
                    LvalueRef::bind(b2.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            Both::operator_eq(
                LvalueRef::bind(b2.as_pointer()),
                LvalueRef::bind(b2.as_pointer()),
            )
        })
    );
    let o1: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 1 }));
    let o2: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 2 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                OrdOnly::operator_cmp(
                    LvalueRef::bind(o1.as_pointer()),
                    LvalueRef::bind(o2.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    OrdOnly::operator_cmp(
                        LvalueRef::bind(o2.as_pointer()),
                        LvalueRef::bind(o1.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_greater().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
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
                Outer::operator_cmp(
                    LvalueRef::bind(x1.as_pointer()),
                    LvalueRef::bind(x2.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            Outer::operator_eq(
                LvalueRef::bind(x1.as_pointer()),
                LvalueRef::bind(x3.as_pointer()),
            )
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    Outer::operator_cmp(
                        LvalueRef::bind(x2.as_pointer()),
                        LvalueRef::bind(x1.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_greater().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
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
            Secondary::operator_ne(
                LvalueRef::bind(s1.as_pointer()),
                LvalueRef::bind(s2.as_pointer()),
            )
        })
    );
    assert!(
        ({
            Secondary::operator_lt(
                LvalueRef::bind(s1.as_pointer()),
                LvalueRef::bind(s2.as_pointer()),
            )
        })
    );
    assert!(
        ({
            Secondary::operator_ge(
                LvalueRef::bind(s2.as_pointer()),
                LvalueRef::bind(s1.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            Secondary::operator_lt(
                LvalueRef::bind(s2.as_pointer()),
                LvalueRef::bind(s1.as_pointer()),
            )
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
                PtrMember::operator_cmp(
                    LvalueRef::bind(p1.as_pointer()),
                    LvalueRef::bind(p2.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            PtrMember::operator_eq(
                LvalueRef::bind(p1.as_pointer()),
                LvalueRef::bind(p3.as_pointer()),
            )
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    PtrMember::operator_cmp(
                        LvalueRef::bind(p2.as_pointer()),
                        LvalueRef::bind(p1.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_greater().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
