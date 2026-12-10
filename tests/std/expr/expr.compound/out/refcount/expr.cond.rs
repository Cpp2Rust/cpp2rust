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
pub struct p7_4_pointer_to_member_and_null_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn second_or_null_0(mut choose_second: bool) -> DataMemberPointer {
    return if choose_second {
        DataMemberPointer::from_offset(offset_of_field!(
            p7_4_pointer_to_member_and_null_HasTwoInts,
            second
        ) as isize)
    } else {
        DataMemberPointer::null()
    };
}
pub fn test_1() {
    let obj: Value<p7_4_pointer_to_member_and_null_HasTwoInts> =
        Rc::new(RefCell::new(p7_4_pointer_to_member_and_null_HasTwoInts {
            first: 3,
            second: 4,
        }));
    assert!(({ second_or_null_0(false,) }).is_null());
    assert!(
        (({ second_or_null_0(true,) })
            == DataMemberPointer::from_offset(offset_of_field!(
                p7_4_pointer_to_member_and_null_HasTwoInts,
                second
            ) as isize))
    );
    assert!(
        (((obj.as_pointer())
            .member::<i32>(({ second_or_null_0(true,) }))
            .read())
            == 4)
    );
}
thread_local!(
    pub static constructed_2: Value<i32> = {
        let __static = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(constructed_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p7_1_class_prvalue_operands_S >>)]
#[byte_size(4)]
pub struct p7_1_class_prvalue_operands_S {
    #[offset(0)]
    pub value: i32,
}
impl p7_1_class_prvalue_operands_S {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
        (*constructed_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p7_1_class_prvalue_operands_S>>) {
        let other = other.as_pointer();
        field!(this, value).write((other.with(|__s| __s.value) + 100));
        (*constructed_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn make_3(__return: Ptr<p7_1_class_prvalue_operands_S>, mut v: i32) {
    p7_1_class_prvalue_operands_S::constructor_1(__return.clone(), v);
    return;
}
pub fn pick_4(__return: Ptr<p7_1_class_prvalue_operands_S>, mut first: bool) {
    if first {
        p7_1_class_prvalue_operands_S::constructor_1(__return.clone(), 1);
    } else {
        ({ make_3(__return.clone(), 2) });
    };
    return;
}
pub fn read_5(s: Ptr<p7_1_class_prvalue_operands_S>) -> i32 {
    return s.with(|__s| __s.value);
}
#[derive(TypeTraits, CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, bool)]
#[byte_size(4)]
pub struct p7_1_class_prvalue_operands_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub held: p7_1_class_prvalue_operands_S,
}
impl p7_1_class_prvalue_operands_Holder {
    pub fn constructor_1(this: Ptr<Self>, mut first: bool) {
        if first {
            ({ make_3(field_ptr!(this, held), 3) });
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(field_ptr!(this, held), 4);
        };
    }
}
pub fn test_6() {
    let mut yes: bool = true;
    let mut no: bool = false;
    object!(
        from_constructors,
        p7_1_class_prvalue_operands_S,
        |from_constructors| if yes {
            p7_1_class_prvalue_operands_S::constructor_1(from_constructors.clone(), 5);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(from_constructors.clone(), 6);
        }
    );
    assert!(({ (*from_constructors.borrow()).value } == 5));
    object!(
        from_call,
        p7_1_class_prvalue_operands_S,
        |from_call| if no {
            p7_1_class_prvalue_operands_S::constructor_1(from_call.clone(), 7);
        } else {
            ({ make_3(from_call.clone(), 8) });
        }
    );
    assert!(({ (*from_call.borrow()).value } == 8));
    object!(nested, p7_1_class_prvalue_operands_S, |nested| if no {
        p7_1_class_prvalue_operands_S::constructor_1(nested.clone(), 9);
    } else {
        if yes {
            ({ make_3(nested.clone(), 10) });
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(nested.clone(), 11);
        };
    });
    assert!(({ (*nested.borrow()).value } == 10));
    object!(
        parenthesized,
        p7_1_class_prvalue_operands_S,
        |parenthesized| if yes {
            p7_1_class_prvalue_operands_S::constructor_1(parenthesized.clone(), 12);
        } else {
            ({ make_3(parenthesized.clone(), 13) });
        }
    );
    assert!(({ (*parenthesized.borrow()).value } == 12));
    object!(
        converted,
        p7_1_class_prvalue_operands_S,
        |converted| if no {
            p7_1_class_prvalue_operands_S::constructor_1(converted.clone(), 14);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(converted.clone(), 15);
        }
    );
    assert!(({ (*converted.borrow()).value } == 15));
    {
        temporary!(__tmp_0: Value<p7_1_class_prvalue_operands_S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_0, ({ pick_4(__tmp_0.as_pointer(), true,) }));
                __tmp_0.as_pointer()
            }
            .with(|__s| __s.value)
                == 1)
        )
    };
    {
        temporary!(__tmp_1: Value<p7_1_class_prvalue_operands_S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_1, ({ pick_4(__tmp_1.as_pointer(), false,) }));
                __tmp_1.as_pointer()
            }
            .with(|__s| __s.value)
                == 2)
        )
    };
    {
        temporary!(__tmp_2: Value<p7_1_class_prvalue_operands_Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_2,
                    p7_1_class_prvalue_operands_Holder::constructor_1(__tmp_2.as_pointer(), true)
                );
                __tmp_2.as_pointer()
            }
            .with(|__s| __s.held.value)
                == 3)
        )
    };
    {
        temporary!(__tmp_3: Value<p7_1_class_prvalue_operands_Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_3,
                    p7_1_class_prvalue_operands_Holder::constructor_1(__tmp_3.as_pointer(), false)
                );
                __tmp_3.as_pointer()
            }
            .with(|__s| __s.held.value)
                == 4)
        )
    };
    {
        temporary!(__tmp_4: Value<p7_1_class_prvalue_operands_S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_4,
                    if no {
                        p7_1_class_prvalue_operands_S::constructor_1(__tmp_4.as_pointer(), 16);
                    } else {
                        ({ make_3(__tmp_4.as_pointer(), 17) });
                    }
                );
                read_5(__tmp_4.as_pointer())
            }) == 17)
        )
    };
    {
        temporary!(__tmp_5: Value<p7_1_class_prvalue_operands_S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_5,
                    if yes {
                        ({ make_3(__tmp_5.as_pointer(), 18) });
                    } else {
                        p7_1_class_prvalue_operands_S::constructor_1(__tmp_5.as_pointer(), 19);
                    }
                );
                __tmp_5.as_pointer()
            }
            .with(|__s| __s.value)
                == 18)
        )
    };
    let mut allocated: Ptr<p7_1_class_prvalue_operands_S> = {
        let __p = Ptr::alloc(<p7_1_class_prvalue_operands_S>::zero_init());
        if no {
            p7_1_class_prvalue_operands_S::constructor_1(__p.clone(), 20);
        } else {
            p7_1_class_prvalue_operands_S::constructor_1(__p.clone(), 21);
        };
        __p
    };
    assert!((allocated.with(|__s| __s.value) == 21));
    allocated.delete();
    assert!((constructed_2.with(|rc| *rc.borrow()) == 12));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_6() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = constructed_2.with(|_| ());
}
