extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static order_0: Value<Box<[i32]>> = {
        let __static: Value<Box<[i32]>> =
            Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(order_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static next_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(next_1.with(Value::clone).as_pointer())
        });
        __static
    };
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
    fn destroy(this: Ptr<Self>) {
        (*order_0.with(Value::clone).borrow_mut())
            [((*next_1.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
    }
}
pub fn id_of_2(elems: Ptr<p13_array_elements_in_reverse_order_Tracked>, mut i: i32) -> i32 {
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
pub fn reset_3() {
    next_1.with(|rc| *rc.borrow_mut() = 0);
}
pub fn local_array_4() {
    ({ reset_3() });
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
        let _dtor_elems =
            std::mem::DropGuard::new(elems.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!((next_1.with(|rc| *rc.borrow()) == 0));
    }
    assert!((next_1.with(|rc| *rc.borrow()) == 3));
    assert!(
        ((({
            let __idx0 = (0) as usize;
            order_0.with(|rc| rc.borrow()[__idx0])
        }) == 3)
            && (({
                let __idx0 = (1) as usize;
                order_0.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (2) as usize;
                order_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn nested_local_array_5() {
    ({ reset_3() });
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
        let _dtor_elems =
            std::mem::DropGuard::new(elems.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!((next_1.with(|rc| *rc.borrow()) == 0));
    }
    assert!((next_1.with(|rc| *rc.borrow()) == 4));
    assert!(
        (((({
            let __idx0 = (0) as usize;
            order_0.with(|rc| rc.borrow()[__idx0])
        }) == 4)
            && (({
                let __idx0 = (1) as usize;
                order_0.with(|rc| rc.borrow()[__idx0])
            }) == 3))
            && (({
                let __idx0 = (2) as usize;
                order_0.with(|rc| rc.borrow()[__idx0])
            }) == 2))
            && (({
                let __idx0 = (3) as usize;
                order_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn member_array_6() {
    ({ reset_3() });
    {
        object!(
            holder,
            p13_array_elements_in_reverse_order_Holder::constructor_1()
        );
        assert!((next_1.with(|rc| *rc.borrow()) == 0));
    }
    assert!((next_1.with(|rc| *rc.borrow()) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            order_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                order_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn array_temporary_7() {
    ({ reset_3() });
    {
        temporary!(__tmp_0: Value<Box<[ p13_array_elements_in_reverse_order_Tracked ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        assert!(
            (({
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
                id_of_2(__tmp_0.decay(), 1)
            }) == 2)
                && (next_1.with(|rc| *rc.borrow()) == 0)
        )
    };
    assert!((next_1.with(|rc| *rc.borrow()) == 2));
    assert!(
        (({
            let __idx0 = (0) as usize;
            order_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
            && (({
                let __idx0 = (1) as usize;
                order_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
    );
}
pub fn test_8() {
    ({ local_array_4() });
    ({ nested_local_array_5() });
    ({ member_array_6() });
    ({ array_temporary_7() });
}
thread_local!(
    pub static order_9: Value<Box<[i32]>> = {
        let __static: Value<Box<[i32]>> =
            Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(order_9.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static next_10: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(next_10.with(Value::clone).as_pointer())
        });
        __static
    };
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
    fn destroy(this: Ptr<Self>) {
        assert!((next_10.with(|rc| *rc.borrow()) == 3));
        assert!(
            ((({
                let __idx0 = (0) as usize;
                order_9.with(|rc| rc.borrow()[__idx0])
            }) == 3)
                && (({
                    let __idx0 = (1) as usize;
                    order_9.with(|rc| rc.borrow()[__idx0])
                }) == 2))
                && (({
                    let __idx0 = (2) as usize;
                    order_9.with(|rc| rc.borrow()[__idx0])
                }) == 1)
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
    fn destroy(this: Ptr<Self>) {
        (*order_9.with(Value::clone).borrow_mut())
            [((*next_10.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
            this.with(|__s| __s.id);
    }
}
thread_local!(
    pub static checker_11: Value<p14_1_static_array_Checker> = {
        let __static: Value<p14_1_static_array_Checker> =
            Rc::new(RefCell::new(<p14_1_static_array_Checker>::default()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(checker_11.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static elems_12: Value<Box<[p14_1_static_array_Tracked]>> = {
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
            Destructible::destroy(elems_12.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn test_13() {
    assert!(
        ({ (*elems_12.with(Value::clone).borrow())[(2) as usize].id } == 3)
            && (next_10.with(|rc| *rc.borrow()) == 0)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_8() });
    ({ test_13() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = order_0.with(|_| ());
    let _ = next_1.with(|_| ());
    let _ = order_9.with(|_| ());
    let _ = next_10.with(|_| ());
    let _ = checker_11.with(|_| ());
    let _ = elems_12.with(|_| ());
}
