extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static ctorCount_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copyCount_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static useCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<LifetimeTracked >>)]
#[byte_size(4)]
pub struct LifetimeTracked {
    #[offset(0)]
    pub uses: i32,
}
impl LifetimeTracked {
    pub fn reset() {
        ctorCount_0.with(|rc| {
            *rc.borrow_mut() = {
                copyCount_1.with(|rc| {
                    *rc.borrow_mut() = {
                        dtorCount_2.with(|rc| {
                            *rc.borrow_mut() = {
                                useCount_3.with(|rc| *rc.borrow_mut() = 0);
                                useCount_3.with(|rc| *rc.borrow())
                            }
                        });
                        dtorCount_2.with(|rc| *rc.borrow())
                    }
                });
                copyCount_1.with(|rc| *rc.borrow())
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, uses).write(0);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = _a0.as_pointer();
        field!(this, uses).write(0);
        (*copyCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn use_(this: Ptr<Self>) {
        field!(this, uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for LifetimeTracked {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
thread_local!(
    pub static matching_case_runs_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static other_case_runs_5: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static dtorCount_6: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[conversion_function(to_i32, LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt >>, i32 )]
#[byte_size(4)]
pub struct p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    #[offset(0)]
    pub value: i32,
}
impl p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    pub fn to_i32(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.value);
    }
}
impl Destructible for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_6.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Cpp17EqualityComparable for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__lhs).clone(),
                    )
                })
            } == {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__rhs).clone(),
                    )
                })
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__lhs).clone(),
                )
            })
        } == {
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__rhs).clone(),
                )
            })
        });
    }
}
impl WeaklyEqualityComparableWith
    for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__lhs).clone(),
                    )
                })
            } != {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__rhs).clone(),
                    )
                })
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__lhs).clone(),
                )
            })
        } != {
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__rhs).clone(),
                )
            })
        });
    }
}
impl LessThanComparable for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__lhs).clone(),
                    )
                })
            } < {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__rhs).clone(),
                    )
                })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__lhs).clone(),
                )
            })
        } < {
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__rhs).clone(),
                )
            })
        });
    }
}
impl PartiallyOrderedWith for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__lhs).clone(),
                    )
                })
            } < {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__rhs).clone(),
                    )
                })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__lhs).clone(),
                )
            })
        } < {
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__rhs).clone(),
                )
            })
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__lhs).clone(),
                    )
                })
            } > {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__rhs).clone(),
                    )
                })
            }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__lhs).clone(),
                )
            })
        } > {
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__rhs).clone(),
                )
            })
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__lhs).clone(),
                    )
                })
            } <= {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__rhs).clone(),
                    )
                })
            }),
        );
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__lhs).clone(),
                )
            })
        } <= {
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__rhs).clone(),
                )
            })
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__lhs).clone(),
                    )
                })
            } >= {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        (__rhs).clone(),
                    )
                })
            }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        __rhs: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__lhs).clone(),
                )
            })
        } >= {
            ({
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    (__rhs).clone(),
                )
            })
        });
    }
}
pub fn test_7() {
    {
        let selector: Value<p2_condition_variable_lives_for_whole_statement_ConvertsToInt> =
            Rc::new(RefCell::new(
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt { value: 2 },
            ));
        let _dtor_selector = std::mem::DropGuard::new(selector.clone(), |__p| {
            Destructible::destroy(__p.as_pointer())
        });
        'switch: {
            match {
                ({
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        selector.as_pointer(),
                    )
                })
            } {
                __v if __v == 2 => {
                    (*matching_case_runs_4.with(Value::clone).borrow_mut()).prefix_inc();
                    assert!(({ (*selector.borrow()).value } == 2));
                    assert!((dtorCount_6.with(|rc| *rc.borrow()) == 0));
                    break 'switch;
                }
                _ => {
                    (*other_case_runs_5.with(Value::clone).borrow_mut()).prefix_inc();
                    break 'switch;
                }
            }
        }
    };
    assert!((matching_case_runs_4.with(|rc| *rc.borrow()) == 1));
    assert!((other_case_runs_5.with(|rc| *rc.borrow()) == 0));
    assert!((dtorCount_6.with(|rc| *rc.borrow()) == 1));
}
thread_local!(
    pub static matching_case_runs_8: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static other_case_runs_9: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn test_10() {
    ({ LifetimeTracked::reset() });
    let mut selector: i32 = 9;
    {
        object!(guard, LifetimeTracked::constructor_1());
        let mut selector: i32 = 2;
        'switch: {
            match { selector } {
                __v if __v == 2 => {
                    (*matching_case_runs_8.with(Value::clone).borrow_mut()).prefix_inc();
                    ({ LifetimeTracked::use_(guard.as_pointer()) });
                    assert!(({ (*guard.borrow()).uses } == 1));
                    assert!((selector == 2));
                    assert!((dtorCount_2.with(|rc| *rc.borrow()) == 0));
                    break 'switch;
                }
                _ => {
                    (*other_case_runs_9.with(Value::clone).borrow_mut()).prefix_inc();
                    break 'switch;
                }
            }
        }
    };
    assert!((matching_case_runs_8.with(|rc| *rc.borrow()) == 1));
    assert!((other_case_runs_9.with(|rc| *rc.borrow()) == 0));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 1));
    assert!((dtorCount_2.with(|rc| *rc.borrow()) == 1));
    assert!((selector == 9));
}
pub fn classify_11(mut x: i32) -> i32 {
    let mut r: i32 = 0;
    'switch: {
        match { x } {
            __v if __v == 1 => {
                std::hint::cold_path();
                return -1_i32;
            }
            __v if __v == 2 => {
                r = 2;
                break 'switch;
            }
            __v if __v == 3 => {
                std::hint::cold_path();
                r = 3;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'loop_: while (x.postfix_dec() > 0) {
        std::hint::cold_path();
        {
            r += 10;
        };
    }
    return r;
}
pub fn test_12() {
    assert!((({ classify_11(1,) }) == -1_i32));
    assert!((({ classify_11(2,) }) == 22));
    assert!((({ classify_11(3,) }) == 33));
    assert!((({ classify_11(0,) }) == 0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_12() });
    ({ test_7() });
    ({ test_10() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = matching_case_runs_4.with(|_| ());
    let _ = other_case_runs_5.with(|_| ());
    let _ = dtorCount_6.with(|_| ());
    let _ = matching_case_runs_8.with(|_| ());
    let _ = other_case_runs_9.with(|_| ());
}
