extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static greater_calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static less_equal_calls_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static greater_equal_calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_each_relation_is_an_operator_Score {
    #[offset(0)]
    pub points: i32,
}
impl p1_each_relation_is_an_operator_Score {
    pub fn operator_eq(
        this: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.points) } == { other.with(|__s| __s.points) });
    }
    pub fn operator_lt(
        this: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.points) } < { other.with(|__s| __s.points) });
    }
    pub fn operator_gt(
        this: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        (*greater_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } > { other.with(|__s| __s.points) });
    }
    pub fn operator_le(
        this: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        (*less_equal_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } <= { other.with(|__s| __s.points) });
    }
    pub fn operator_ge(
        this: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        other: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        (*greater_equal_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } >= { other.with(|__s| __s.points) });
    }
}
operators!(
    p1_each_relation_is_an_operator_Score,
    is_equal = |__lhs, __rhs| {
        ({
            p1_each_relation_is_an_operator_Score::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_each_relation_is_an_operator_Score::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            p1_each_relation_is_an_operator_Score::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            p1_each_relation_is_an_operator_Score::operator_gt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            p1_each_relation_is_an_operator_Score::operator_le(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            p1_each_relation_is_an_operator_Score::operator_ge(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_3() {
    let low: Value<p1_each_relation_is_an_operator_Score> =
        Rc::new(RefCell::new(p1_each_relation_is_an_operator_Score {
            points: 10,
        }));
    let high: Value<p1_each_relation_is_an_operator_Score> =
        Rc::new(RefCell::new(p1_each_relation_is_an_operator_Score {
            points: 20,
        }));
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_lt(
                LvalueRef::bind(low.as_pointer()),
                LvalueRef::bind(high.as_pointer()),
            )
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_gt(
                LvalueRef::bind(high.as_pointer()),
                LvalueRef::bind(low.as_pointer()),
            )
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_le(
                LvalueRef::bind(low.as_pointer()),
                LvalueRef::bind(high.as_pointer()),
            )
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_le(
                LvalueRef::bind(low.as_pointer()),
                LvalueRef::bind(low.as_pointer()),
            )
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_ge(
                LvalueRef::bind(high.as_pointer()),
                LvalueRef::bind(low.as_pointer()),
            )
        })
    );
    assert!(
        !({
            p1_each_relation_is_an_operator_Score::operator_ge(
                LvalueRef::bind(low.as_pointer()),
                LvalueRef::bind(high.as_pointer()),
            )
        })
    );
    assert!((greater_calls_0.with(|rc| *rc.borrow()) == 1));
    assert!((less_equal_calls_1.with(|rc| *rc.borrow()) == 2));
    assert!((greater_equal_calls_2.with(|rc| *rc.borrow()) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_relations_from_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub fn operator_eq(
        this: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        other: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.depth) } == { other.with(|__s| __s.depth) });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        other: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        ));
    }
}
operators!(
    p1_relations_from_three_way_Level,
    is_equal = |__lhs, __rhs| {
        ({
            p1_relations_from_three_way_Level::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_relations_from_three_way_Level::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_relations_from_three_way_Level::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p1_relations_from_three_way_Level::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_relations_from_three_way_Level::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_relations_from_three_way_Level::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_4() {
    let shallow: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 1 }));
    let deep: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 5 }));
    assert!(libcc2rs::is_lt(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(shallow.as_pointer()),
                LvalueRef::bind(deep.as_pointer()),
            )
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(deep.as_pointer()),
                LvalueRef::bind(shallow.as_pointer()),
            )
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(shallow.as_pointer()),
                LvalueRef::bind(deep.as_pointer()),
            )
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(shallow.as_pointer()),
                LvalueRef::bind(shallow.as_pointer()),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                LvalueRef::bind(deep.as_pointer()),
                LvalueRef::bind(shallow.as_pointer()),
            )
        })
    ));
    assert!(
        !(libcc2rs::is_gteq(
            ({
                p1_relations_from_three_way_Level::operator_cmp(
                    LvalueRef::bind(shallow.as_pointer()),
                    LvalueRef::bind(deep.as_pointer()),
                )
            })
        ))
    );
}
thread_local!(
    pub static greater_calls_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_operator_preferred_over_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub fn operator_cmp(
        this: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        other: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        ));
    }
    pub fn operator_gt(
        this: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        other: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        (*greater_calls_5.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.depth) } > { other.with(|__s| __s.depth) });
    }
}
operators!(
    p1_operator_preferred_over_three_way_Level,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        ({
            p1_operator_preferred_over_three_way_Level::operator_gt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
);
pub fn test_6() {
    let shallow: Value<p1_operator_preferred_over_three_way_Level> =
        Rc::new(RefCell::new(p1_operator_preferred_over_three_way_Level {
            depth: 1,
        }));
    let deep: Value<p1_operator_preferred_over_three_way_Level> =
        Rc::new(RefCell::new(p1_operator_preferred_over_three_way_Level {
            depth: 5,
        }));
    assert!(
        ({
            p1_operator_preferred_over_three_way_Level::operator_gt(
                LvalueRef::bind(deep.as_pointer()),
                LvalueRef::bind(shallow.as_pointer()),
            )
        })
    );
    assert!((greater_calls_5.with(|rc| *rc.borrow()) == 1));
    assert!(libcc2rs::is_lt(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                LvalueRef::bind(shallow.as_pointer()),
                LvalueRef::bind(deep.as_pointer()),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                LvalueRef::bind(deep.as_pointer()),
                LvalueRef::bind(shallow.as_pointer()),
            )
        })
    ));
    assert!((greater_calls_5.with(|rc| *rc.borrow()) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_some_relations_Deadline {
    #[offset(0)]
    pub day: i32,
}
impl p1_some_relations_Deadline {
    pub fn operator_gt(
        this: LvalueRef<Const<p1_some_relations_Deadline>>,
        other: LvalueRef<Const<p1_some_relations_Deadline>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.day) } > { other.with(|__s| __s.day) });
    }
    pub fn operator_le(
        this: LvalueRef<Const<p1_some_relations_Deadline>>,
        other: LvalueRef<Const<p1_some_relations_Deadline>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.day) } <= { other.with(|__s| __s.day) });
    }
}
operators!(
    p1_some_relations_Deadline,
    is_greater = |__lhs, __rhs| {
        ({
            p1_some_relations_Deadline::operator_gt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            p1_some_relations_Deadline::operator_le(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
const _: () = assert!(!(false), "!std::totally_ordered<Deadline>");
pub fn test_7() {
    let early: Value<p1_some_relations_Deadline> =
        Rc::new(RefCell::new(p1_some_relations_Deadline { day: 3 }));
    let late: Value<p1_some_relations_Deadline> =
        Rc::new(RefCell::new(p1_some_relations_Deadline { day: 9 }));
    assert!(
        ({
            p1_some_relations_Deadline::operator_gt(
                LvalueRef::bind(late.as_pointer()),
                LvalueRef::bind(early.as_pointer()),
            )
        })
    );
    assert!(
        !({
            p1_some_relations_Deadline::operator_gt(
                LvalueRef::bind(early.as_pointer()),
                LvalueRef::bind(late.as_pointer()),
            )
        })
    );
    assert!(
        ({
            p1_some_relations_Deadline::operator_le(
                LvalueRef::bind(early.as_pointer()),
                LvalueRef::bind(late.as_pointer()),
            )
        })
    );
    assert!(
        ({
            p1_some_relations_Deadline::operator_le(
                LvalueRef::bind(early.as_pointer()),
                LvalueRef::bind(early.as_pointer()),
            )
        })
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_one_direction_with_other_type_Temperature {
    #[offset(0)]
    pub degrees: i32,
}
impl p1_one_direction_with_other_type_Temperature {
    pub fn operator_lt(
        this: LvalueRef<Const<p1_one_direction_with_other_type_Temperature>>,
        other: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.degrees) } < { (other.read()) });
    }
    pub fn operator_ge(
        this: LvalueRef<Const<p1_one_direction_with_other_type_Temperature>>,
        other: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.degrees) } >= { (other.read()) });
    }
}
operators!(
    p1_one_direction_with_other_type_Temperature,
    i32,
    is_less = |__lhs, __rhs| {
        ({
            p1_one_direction_with_other_type_Temperature::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            p1_one_direction_with_other_type_Temperature::operator_ge(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
const _: () = assert!(!(false), "!std::totally_ordered_with<Temperature, int>");
pub fn test_8() {
    let cold: Value<p1_one_direction_with_other_type_Temperature> =
        Rc::new(RefCell::new(p1_one_direction_with_other_type_Temperature {
            degrees: -5_i32,
        }));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0)));
                p1_one_direction_with_other_type_Temperature::operator_lt(
                    LvalueRef::bind(cold.as_pointer()),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !({
                temporary!(__tmp_1 = Rc::new(RefCell::new(-10_i32)));
                p1_one_direction_with_other_type_Temperature::operator_lt(
                    LvalueRef::bind(cold.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(-5_i32)));
                p1_one_direction_with_other_type_Temperature::operator_ge(
                    LvalueRef::bind(cold.as_pointer()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !({
                temporary!(__tmp_3 = Rc::new(RefCell::new(0)));
                p1_one_direction_with_other_type_Temperature::operator_ge(
                    LvalueRef::bind(cold.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_3() });
    ({ test_4() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = greater_calls_0.with(|_| ());
    let _ = less_equal_calls_1.with(|_| ());
    let _ = greater_equal_calls_2.with(|_| ());
    let _ = greater_calls_5.with(|_| ());
}
