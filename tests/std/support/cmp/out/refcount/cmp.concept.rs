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
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_defaulted_three_way_Version {
    #[offset(0)]
    pub major: i32,
    #[offset(4)]
    pub minor: i32,
}
impl p1_defaulted_three_way_Version {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.major)), &(_a0.with(|__s| __s.major))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.minor)), &(_a0.with(|__s| __s.minor))),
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
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.major) } == { _a0.with(|__s| __s.major) })
            && ({ this.with(|__s| __s.minor) } == { _a0.with(|__s| __s.minor) });
    }
}
operators!(
    p1_defaulted_three_way_Version,
    is_equal = |__lhs, __rhs| {
        ({
            p1_defaulted_three_way_Version::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_defaulted_three_way_Version::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
const _: () = assert!(true, "std::three_way_comparable<Version>");
const _: () = assert!(
    true,
    "std::three_way_comparable<Version, std::strong_ordering>"
);
pub fn test_0() {
    let old_version: Value<p1_defaulted_three_way_Version> =
        Rc::new(RefCell::new(p1_defaulted_three_way_Version {
            major: 1,
            minor: 9,
        }));
    let new_version: Value<p1_defaulted_three_way_Version> =
        Rc::new(RefCell::new(p1_defaulted_three_way_Version {
            major: 2,
            minor: 0,
        }));
    let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
        ({
            p1_defaulted_three_way_Version::operator_cmp(
                LvalueRef::bind(old_version.as_pointer()),
                LvalueRef::bind(new_version.as_pointer()),
            )
        }),
    ));
    assert!((libcc2rs::is_lt(({ (*order.borrow()) }))));
    assert!(
        (libcc2rs::is_gt(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind(new_version.as_pointer()),
                    LvalueRef::bind(old_version.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind(old_version.as_pointer()),
                    LvalueRef::bind(old_version.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            p1_defaulted_three_way_Version::operator_eq(
                LvalueRef::bind(old_version.as_pointer()),
                LvalueRef::bind(old_version.as_pointer()),
            )
        })
    );
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind(old_version.as_pointer()),
                    LvalueRef::bind(new_version.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                p1_defaulted_three_way_Version::operator_cmp(
                    LvalueRef::bind(new_version.as_pointer()),
                    LvalueRef::bind(old_version.as_pointer()),
                )
            })
        ))
    );
}
thread_local!(
    pub static three_way_calls_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_user_written_three_way_Money {
    #[offset(0)]
    pub cents: i32,
}
impl p1_user_written_three_way_Money {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.cents) } == { other.with(|__s| __s.cents) });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        (*three_way_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.cents)),
            &(other.with(|__s| __s.cents)),
        ));
    }
}
operators!(
    p1_user_written_three_way_Money,
    is_equal = |__lhs, __rhs| {
        ({
            p1_user_written_three_way_Money::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_user_written_three_way_Money::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            p1_user_written_three_way_Money::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
const _: () = assert!(true, "std::three_way_comparable<Money>");
pub fn test_2() {
    let small: Value<p1_user_written_three_way_Money> =
        Rc::new(RefCell::new(p1_user_written_three_way_Money { cents: 150 }));
    let large: Value<p1_user_written_three_way_Money> =
        Rc::new(RefCell::new(p1_user_written_three_way_Money { cents: 900 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind(small.as_pointer()),
                    LvalueRef::bind(large.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind(small.as_pointer()),
                    LvalueRef::bind(large.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind(large.as_pointer()),
                    LvalueRef::bind(small.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind(small.as_pointer()),
                    LvalueRef::bind(small.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                p1_user_written_three_way_Money::operator_cmp(
                    LvalueRef::bind(large.as_pointer()),
                    LvalueRef::bind(small.as_pointer()),
                )
            })
        ))
    );
    assert!((three_way_calls_1.with(|rc| *rc.borrow()) == 5));
    assert!(
        ({
            p1_user_written_three_way_Money::operator_eq(
                LvalueRef::bind(small.as_pointer()),
                LvalueRef::bind(small.as_pointer()),
            )
        })
    );
    assert!((three_way_calls_1.with(|rc| *rc.borrow()) == 5));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_weaker_category_Temperature {
    #[offset(0)]
    pub degrees: f64,
}
impl p1_weaker_category_Temperature {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.degrees) } == { other.with(|__s| __s.degrees) });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> libcc2rs::PartialOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
            &(this.with(|__s| __s.degrees)),
            &(other.with(|__s| __s.degrees)),
        ));
    }
}
operators!(
    p1_weaker_category_Temperature,
    is_equal = |__lhs, __rhs| {
        ({
            p1_weaker_category_Temperature::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_weaker_category_Temperature::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_weaker_category_Temperature::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p1_weaker_category_Temperature::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_weaker_category_Temperature::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_weaker_category_Temperature::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::PartialOrdering {
        ({
            p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
const _: () = assert!(true, "std::three_way_comparable<Temperature>");
const _: () = assert!(
    !(false),
    "!std::three_way_comparable<Temperature, std::strong_ordering>"
);
pub fn test_3() {
    let cold: Value<p1_weaker_category_Temperature> =
        Rc::new(RefCell::new(p1_weaker_category_Temperature {
            degrees: -5_f64,
        }));
    let warm: Value<p1_weaker_category_Temperature> =
        Rc::new(RefCell::new(p1_weaker_category_Temperature {
            degrees: 21.5_f64,
        }));
    let order: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        ({
            p1_weaker_category_Temperature::operator_cmp(
                LvalueRef::bind(cold.as_pointer()),
                LvalueRef::bind(warm.as_pointer()),
            )
        }),
    ));
    assert!((libcc2rs::is_lt(({ (*order.borrow()) }))));
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_weaker_category_Temperature::operator_cmp(
                    LvalueRef::bind(cold.as_pointer()),
                    LvalueRef::bind(warm.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                p1_weaker_category_Temperature::operator_cmp(
                    LvalueRef::bind(warm.as_pointer()),
                    LvalueRef::bind(cold.as_pointer()),
                )
            })
        ))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_three_way_without_equality_Rank {
    #[offset(0)]
    pub value: i32,
}
impl p1_three_way_without_equality_Rank {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.value)),
            &(other.with(|__s| __s.value)),
        ));
    }
}
operators!(
    p1_three_way_without_equality_Rank,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_three_way_without_equality_Rank::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_three_way_without_equality_Rank::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
);
const _: () = assert!(!(false), "!std::three_way_comparable<Rank>");
pub fn test_4() {
    let low: Value<p1_three_way_without_equality_Rank> =
        Rc::new(RefCell::new(p1_three_way_without_equality_Rank {
            value: 1,
        }));
    let high: Value<p1_three_way_without_equality_Rank> =
        Rc::new(RefCell::new(p1_three_way_without_equality_Rank {
            value: 2,
        }));
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp(
                    LvalueRef::bind(low.as_pointer()),
                    LvalueRef::bind(high.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp(
                    LvalueRef::bind(low.as_pointer()),
                    LvalueRef::bind(high.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                p1_three_way_without_equality_Rank::operator_cmp(
                    LvalueRef::bind(high.as_pointer()),
                    LvalueRef::bind(low.as_pointer()),
                )
            })
        ))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = three_way_calls_1.with(|_| ());
}
