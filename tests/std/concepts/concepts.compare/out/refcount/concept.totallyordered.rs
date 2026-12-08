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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_each_relation_is_an_operator_Score {
    #[offset(0)]
    pub points: i32,
}
impl p1_each_relation_is_an_operator_Score {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        return ({ this.with(|__s| __s.points) } == { other.with(|__s| __s.points) });
    }
    pub fn operator_lt(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        return ({ this.with(|__s| __s.points) } < { other.with(|__s| __s.points) });
    }
    pub fn operator_gt(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*greater_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } > { other.with(|__s| __s.points) });
    }
    pub fn operator_le(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*less_equal_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } <= { other.with(|__s| __s.points) });
    }
    pub fn operator_ge(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*greater_equal_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } >= { other.with(|__s| __s.points) });
    }
}
comparisons!(
    p1_each_relation_is_an_operator_Score,
    is_equal = |__lhs, __rhs| {
        ({ p1_each_relation_is_an_operator_Score::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p1_each_relation_is_an_operator_Score::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_less = |__lhs, __rhs| {
        ({ p1_each_relation_is_an_operator_Score::operator_lt((__lhs).clone(), (__rhs).clone()) })
    },
    is_greater = |__lhs, __rhs| {
        ({ p1_each_relation_is_an_operator_Score::operator_gt((__lhs).clone(), (__rhs).clone()) })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ p1_each_relation_is_an_operator_Score::operator_le((__lhs).clone(), (__rhs).clone()) })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ p1_each_relation_is_an_operator_Score::operator_ge((__lhs).clone(), (__rhs).clone()) })
    },
);
impl IsNothrowMoveConstructible for p1_each_relation_is_an_operator_Score {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_each_relation_is_an_operator_Score {
    type Type = TrueType;
}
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
            p1_each_relation_is_an_operator_Score::operator_lt(low.as_pointer(), high.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_gt(high.as_pointer(), low.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_le(low.as_pointer(), high.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_le(low.as_pointer(), low.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_ge(high.as_pointer(), low.as_pointer())
        })
    );
    assert!(
        !({
            p1_each_relation_is_an_operator_Score::operator_ge(low.as_pointer(), high.as_pointer())
        })
    );
    assert!((greater_calls_0.with(|rc| *rc.borrow()) == 1));
    assert!((less_equal_calls_1.with(|rc| *rc.borrow()) == 2));
    assert!((greater_equal_calls_2.with(|rc| *rc.borrow()) == 2));
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_relations_from_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_relations_from_three_way_Level>) -> bool {
        return ({ this.with(|__s| __s.depth) } == { other.with(|__s| __s.depth) });
    }
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_relations_from_three_way_Level>,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        ));
    }
}
comparisons!(
    p1_relations_from_three_way_Level,
    is_equal = |__lhs, __rhs| {
        ({ p1_relations_from_three_way_Level::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p1_relations_from_three_way_Level::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) })
    },
);
impl IsNothrowMoveConstructible for p1_relations_from_three_way_Level {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_relations_from_three_way_Level {
    type Type = TrueType;
}
pub fn test_4() {
    let shallow: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 1 }));
    let deep: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 5 }));
    assert!(libcc2rs::is_lt(
        ({
            p1_relations_from_three_way_Level::operator_cmp(shallow.as_pointer(), deep.as_pointer())
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            p1_relations_from_three_way_Level::operator_cmp(deep.as_pointer(), shallow.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(shallow.as_pointer(), deep.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                shallow.as_pointer(),
                shallow.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(deep.as_pointer(), shallow.as_pointer())
        })
    ));
    assert!(
        !(libcc2rs::is_gteq(
            ({
                p1_relations_from_three_way_Level::operator_cmp(
                    shallow.as_pointer(),
                    deep.as_pointer(),
                )
            })
        ))
    );
}
thread_local!(
    pub static greater_calls_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_operator_preferred_over_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_operator_preferred_over_three_way_Level>,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        ));
    }
    pub fn operator_gt(
        this: Ptr<Self>,
        other: Ptr<p1_operator_preferred_over_three_way_Level>,
    ) -> bool {
        (*greater_calls_5.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.depth) } > { other.with(|__s| __s.depth) });
    }
}
comparisons!(
    p1_operator_preferred_over_three_way_Level,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        ({
            p1_operator_preferred_over_three_way_Level::operator_gt(
                (__lhs).clone(),
                (__rhs).clone(),
            )
        })
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        )
    },
);
impl IsNothrowMoveConstructible for p1_operator_preferred_over_three_way_Level {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_operator_preferred_over_three_way_Level {
    type Type = TrueType;
}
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
                deep.as_pointer(),
                shallow.as_pointer(),
            )
        })
    );
    assert!((greater_calls_5.with(|rc| *rc.borrow()) == 1));
    assert!(libcc2rs::is_lt(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                shallow.as_pointer(),
                deep.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                deep.as_pointer(),
                shallow.as_pointer(),
            )
        })
    ));
    assert!((greater_calls_5.with(|rc| *rc.borrow()) == 1));
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_some_relations_Deadline {
    #[offset(0)]
    pub day: i32,
}
impl p1_some_relations_Deadline {
    pub fn operator_gt(this: Ptr<Self>, other: Ptr<p1_some_relations_Deadline>) -> bool {
        return ({ this.with(|__s| __s.day) } > { other.with(|__s| __s.day) });
    }
    pub fn operator_le(this: Ptr<Self>, other: Ptr<p1_some_relations_Deadline>) -> bool {
        return ({ this.with(|__s| __s.day) } <= { other.with(|__s| __s.day) });
    }
}
comparisons!(
    p1_some_relations_Deadline,
    is_greater = |__lhs, __rhs| {
        ({ p1_some_relations_Deadline::operator_gt((__lhs).clone(), (__rhs).clone()) })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ p1_some_relations_Deadline::operator_le((__lhs).clone(), (__rhs).clone()) })
    },
);
impl IsNothrowMoveConstructible for p1_some_relations_Deadline {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_some_relations_Deadline {
    type Type = TrueType;
}
const _: () = assert!(!(false), "!std::totally_ordered<Deadline>");
pub fn test_7() {
    let early: Value<p1_some_relations_Deadline> =
        Rc::new(RefCell::new(p1_some_relations_Deadline { day: 3 }));
    let late: Value<p1_some_relations_Deadline> =
        Rc::new(RefCell::new(p1_some_relations_Deadline { day: 9 }));
    assert!(({ p1_some_relations_Deadline::operator_gt(late.as_pointer(), early.as_pointer(),) }));
    assert!(!({ p1_some_relations_Deadline::operator_gt(early.as_pointer(), late.as_pointer(),) }));
    assert!(({ p1_some_relations_Deadline::operator_le(early.as_pointer(), late.as_pointer(),) }));
    assert!(({ p1_some_relations_Deadline::operator_le(early.as_pointer(), early.as_pointer(),) }));
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_one_direction_with_other_type_Temperature {
    #[offset(0)]
    pub degrees: i32,
}
impl p1_one_direction_with_other_type_Temperature {
    pub fn operator_lt(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.degrees) } < { (other.read()) });
    }
    pub fn operator_ge(this: Ptr<Self>, other: Ptr<i32>) -> bool {
        return ({ this.with(|__s| __s.degrees) } >= { (other.read()) });
    }
}
comparisons!(
    p1_one_direction_with_other_type_Temperature,
    i32,
    is_less = |__lhs, __rhs| {
        ({
            p1_one_direction_with_other_type_Temperature::operator_lt(
                (__lhs).clone(),
                (__rhs).clone(),
            )
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            p1_one_direction_with_other_type_Temperature::operator_ge(
                (__lhs).clone(),
                (__rhs).clone(),
            )
        })
    },
);
impl IsNothrowMoveConstructible for p1_one_direction_with_other_type_Temperature {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_one_direction_with_other_type_Temperature {
    type Type = TrueType;
}
const _: () = assert!(!(false), "!std::totally_ordered_with<Temperature, int>");
pub fn test_8() {
    let cold: Value<p1_one_direction_with_other_type_Temperature> =
        Rc::new(RefCell::new(p1_one_direction_with_other_type_Temperature {
            degrees: -5_i32,
        }));
    assert!(
        ({
            let _other: Value<i32> = Rc::new(RefCell::new(0));
            p1_one_direction_with_other_type_Temperature::operator_lt(
                cold.as_pointer(),
                _other.as_pointer(),
            )
        })
    );
    assert!(
        !({
            let _other: Value<i32> = Rc::new(RefCell::new(-10_i32));
            p1_one_direction_with_other_type_Temperature::operator_lt(
                cold.as_pointer(),
                _other.as_pointer(),
            )
        })
    );
    assert!(
        ({
            let _other: Value<i32> = Rc::new(RefCell::new(-5_i32));
            p1_one_direction_with_other_type_Temperature::operator_ge(
                cold.as_pointer(),
                _other.as_pointer(),
            )
        })
    );
    assert!(
        !({
            let _other: Value<i32> = Rc::new(RefCell::new(0));
            p1_one_direction_with_other_type_Temperature::operator_ge(
                cold.as_pointer(),
                _other.as_pointer(),
            )
        })
    );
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
