extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static log_0: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static next_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p5_cv_semantics_not_applied_under_destruction_Recorder {
    #[offset(0)]
    pub value: i32,
}
impl p5_cv_semantics_not_applied_under_destruction_Recorder {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn record(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            field!(this, value).with_mut(|__v| *__v = *__v + 10)
        };
        (*log_0.with(Value::clone).borrow_mut())
            [((*next_1.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.value);
    }
}
impl Destructible for p5_cv_semantics_not_applied_under_destruction_Recorder {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            p5_cv_semantics_not_applied_under_destruction_Recorder::record(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
}
pub fn test_2() {
    {
        object!(
            c,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(1)
        );
        object!(
            v,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(2)
        );
        object!(
            cv,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(3)
        );
        object!(
            plain,
            p5_cv_semantics_not_applied_under_destruction_Recorder::constructor_1(4)
        );
        assert!((next_1.with(|rc| *rc.borrow()) == 0));
    }
    assert!((next_1.with(|rc| *rc.borrow()) == 4));
    assert!(
        ((((({
            let __idx0 = (0) as usize;
            log_0.with(|rc| rc.borrow()[__idx0])
        }) == 14)
            && (({
                let __idx0 = (1) as usize;
                log_0.with(|rc| rc.borrow()[__idx0])
            }) == 13))
            && (({
                let __idx0 = (2) as usize;
                log_0.with(|rc| rc.borrow()[__idx0])
            }) == 12))
            && (({
                let __idx0 = (3) as usize;
                log_0.with(|rc| rc.borrow()[__idx0])
            }) == 11))
    );
}
thread_local!(
    pub static order_3: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static next_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p13_array_elements_in_reverse_order_Tracked {
    #[offset(0)]
    pub id: i32,
}
impl p13_array_elements_in_reverse_order_Tracked {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
}
impl Destructible for p13_array_elements_in_reverse_order_Tracked {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*order_3.with(Value::clone).borrow_mut())
            [((*next_4.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
    }
}
pub fn id_of_5(elems: Ptr<p13_array_elements_in_reverse_order_Tracked>, mut i: i32) -> i32 {
    return elem!(elems, i).with(|__s| __s.id);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct p13_array_elements_in_reverse_order_Holder {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub elems: Box<[p13_array_elements_in_reverse_order_Tracked]>,
}
impl p13_array_elements_in_reverse_order_Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                field_ptr!(this, elems).decay().offset(0),
                1,
            );
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                field_ptr!(this, elems).decay().offset(1),
                2,
            );
        };
    }
}
pub fn reset_6() {
    next_4.with(|rc| *rc.borrow_mut() = 0);
}
pub fn local_array_7() {
    ({ reset_6() });
    {
        let elems: Value<Box<[p13_array_elements_in_reverse_order_Tracked]>> = Rc::new(
            RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect()),
        );
        {
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                elems.as_pointer().decay().offset(0),
                1,
            );
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                elems.as_pointer().decay().offset(1),
                2,
            );
            p13_array_elements_in_reverse_order_Tracked::constructor_1(
                elems.as_pointer().decay().offset(2),
                3,
            );
        };
        let _dtor_elems = std::mem::DropGuard::new(elems.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        assert!((next_4.with(|rc| *rc.borrow()) == 0));
    }
    assert!((next_4.with(|rc| *rc.borrow()) == 3));
    assert!(
        (((({
            let __idx0 = (0) as usize;
            order_3.with(|rc| rc.borrow()[__idx0])
        }) == 3)
            && (({
                let __idx0 = (1) as usize;
                order_3.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (2) as usize;
                order_3.with(|rc| rc.borrow()[__idx0])
            }) == 1))
    );
}
pub fn nested_local_array_8() {
    ({ reset_6() });
    {
        let elems: Value<Box<[Box<[p13_array_elements_in_reverse_order_Tracked]>]>> =
            Rc::new(RefCell::new(
                (0..2)
                    .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
                    .collect(),
            ));
        {
            {
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    elems.as_pointer().decay().offset(0).decay().offset(0),
                    1,
                );
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    elems.as_pointer().decay().offset(0).decay().offset(1),
                    2,
                );
            };
            {
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    elems.as_pointer().decay().offset(1).decay().offset(0),
                    3,
                );
                p13_array_elements_in_reverse_order_Tracked::constructor_1(
                    elems.as_pointer().decay().offset(1).decay().offset(1),
                    4,
                );
            };
        };
        let _dtor_elems = std::mem::DropGuard::new(elems.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        assert!((next_4.with(|rc| *rc.borrow()) == 0));
    }
    assert!((next_4.with(|rc| *rc.borrow()) == 4));
    assert!(
        ((((({
            let __idx0 = (0) as usize;
            order_3.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (1) as usize;
                order_3.with(|rc| rc.borrow()[__idx0])
            }) == 3))
            && (({
                let __idx0 = (2) as usize;
                order_3.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (3) as usize;
                order_3.with(|rc| rc.borrow()[__idx0])
            }) == 1))
    );
}
pub fn member_array_9() {
    ({ reset_6() });
    {
        object!(
            holder,
            p13_array_elements_in_reverse_order_Holder::constructor_1()
        );
        assert!((next_4.with(|rc| *rc.borrow()) == 0));
    }
    assert!((next_4.with(|rc| *rc.borrow()) == 2));
    assert!(
        ((({
            let __idx0 = (0) as usize;
            order_3.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                order_3.with(|rc| rc.borrow()[__idx0])
            }) == 1))
    );
}
pub fn array_temporary_10() {
    ({ reset_6() });
    {
        temporary!(__tmp_0: Value<Box<[ p13_array_elements_in_reverse_order_Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        assert!(
            ((({
                temporary!(__tmp_0, {
                    p13_array_elements_in_reverse_order_Tracked::constructor_1(
                        __tmp_0.as_pointer().decay().offset(0),
                        1,
                    );
                    p13_array_elements_in_reverse_order_Tracked::constructor_1(
                        __tmp_0.as_pointer().decay().offset(1),
                        2,
                    );
                });
                id_of_5(__tmp_0.decay(), 1)
            }) == 2)
                && (next_4.with(|rc| *rc.borrow()) == 0))
        )
    };
    assert!((next_4.with(|rc| *rc.borrow()) == 2));
    assert!(
        ((({
            let __idx0 = (0) as usize;
            order_3.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                order_3.with(|rc| rc.borrow()[__idx0])
            }) == 1))
    );
}
pub fn test_11() {
    ({ local_array_7() });
    ({ nested_local_array_8() });
    ({ member_array_9() });
    ({ array_temporary_10() });
}
thread_local!(
    pub static order_12: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static next_13: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct p14_1_static_array_Checker {}
impl Destructible for p14_1_static_array_Checker {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        assert!((next_13.with(|rc| *rc.borrow()) == 3));
        assert!(
            (((({
                let __idx0 = (0) as usize;
                order_12.with(|rc| rc.borrow()[__idx0])
            }) == 3)
                && (({
                    let __idx0 = (1) as usize;
                    order_12.with(|rc| rc.borrow()[__idx0])
                }) == 2))
                && (({
                    let __idx0 = (2) as usize;
                    order_12.with(|rc| rc.borrow()[__idx0])
                }) == 1))
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct p14_1_static_array_Tracked {
    #[offset(0)]
    pub id: i32,
}
impl p14_1_static_array_Tracked {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
}
impl Destructible for p14_1_static_array_Tracked {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*order_12.with(Value::clone).borrow_mut())
            [((*next_13.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
    }
}
thread_local!(
    pub static checker_14: Value<p14_1_static_array_Checker> = {
        let __static: Value<p14_1_static_array_Checker> =
            Rc::new(RefCell::new(<p14_1_static_array_Checker>::default()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                checker_14.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static elems_15: Value<Box<[p14_1_static_array_Tracked]>> = {
        let __static: Value<Box<[p14_1_static_array_Tracked]>> = Rc::new(RefCell::new({
            let __v: Value<Box<[p14_1_static_array_Tracked]>> = Rc::new(RefCell::new(
                (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
            ));
            {
                p14_1_static_array_Tracked::constructor_1(__v.as_pointer().decay().offset(0), 1);
                p14_1_static_array_Tracked::constructor_1(__v.as_pointer().decay().offset(1), 2);
                p14_1_static_array_Tracked::constructor_1(__v.as_pointer().decay().offset(2), 3);
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                elems_15.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn test_16() {
    assert!(
        (({ (*elems_15.with(Value::clone).borrow())[(2) as usize].id } == 3)
            && (next_13.with(|rc| *rc.borrow()) == 0))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_11() });
    ({ test_16() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = log_0.with(|_| ());
    let _ = next_1.with(|_| ());
    let _ = order_3.with(|_| ());
    let _ = next_4.with(|_| ());
    let _ = order_12.with(|_| ());
    let _ = next_13.with(|_| ());
    let _ = checker_14.with(|_| ());
    let _ = elems_15.with(|_| ());
}
