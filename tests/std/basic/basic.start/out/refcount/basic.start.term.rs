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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Tracker {
    #[offset(0)]
    pub tag: i32,
}
impl Tracker {
    pub fn constructor_1(self: Ptr<Self>, mut tag: i32) {
        field!(self, tag).write(tag);
        printf!(b"construct %d\n", tag);
    }
    pub fn touch(self: LvalueRef<Const<Self>>) {
        let this = self.as_pointer();
        printf!(b"touch %d\n", this.with(|__s| __s.tag));
    }
}
impl Destructible for Tracker {
    fn destroy(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        printf!(b"destroy %d\n", this.with(|__s| __s.tag));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct HoldsTracker {
    #[offset(0)]
    #[byte_size(4)]
    pub member: Tracker,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct TriviallyDestructible {
    #[offset(0)]
    pub value: i32,
}
thread_local!(
    pub static global_0: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn never_called_1() {
    ({
        never_constructed_2
            .with(|v| v.as_pointer())
            .bind_lvalue_const()
            .touch()
    });
}
pub fn test_3() {
    ({
        global_0
            .with(|v| v.as_pointer())
            .bind_lvalue_const()
            .touch()
    });
}
thread_local!(
    static never_constructed_2: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 100);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                never_constructed_2.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn local_static_during_global_init_4() -> LvalueRef<Const<Tracker>> {
    return LvalueRef::bind(during_init_5.with(|v| v.as_pointer()));
}
thread_local!(
    pub static before_6: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                before_6.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static after_7: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(
                __v.as_pointer(),
                (({ local_static_during_global_init_4() })
                    .as_pointer()
                    .with(|__s| __s.tag)
                    + 1),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                after_7.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static holder_8: Value<HoldsTracker> = {
        let __static: Value<HoldsTracker> = Rc::new(RefCell::new({
            let __v: Value<HoldsTracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                Tracker::constructor_1(field_ptr!(__v.as_pointer(), member), 5);
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                holder_8.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static trivial_9: Value<TriviallyDestructible> =
        Rc::new(RefCell::new(TriviallyDestructible { value: 6 }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p3_reverse_completion_order_WithStaticMember {}
thread_local!(
    pub static member_10: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                member_10.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static capturing_11: Value<FnPtr<fn() -> i32>> = {
        let __static: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                let captured: Value<Tracker> = Rc::new(RefCell::new({
                    let __v: Value<Tracker> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Tracker::constructor_1(__v.as_pointer(), 8);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || -> i32 {
                return { (*captured.borrow()).tag };
            }
        )));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                capturing_11.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn run_local_static_12() {
    ({
        during_main_13
            .with(|v| v.as_pointer())
            .bind_lvalue_const()
            .touch()
    });
}
pub fn test_14() {
    ({ run_local_static_12() });
    ({ run_local_static_12() });
    ({
        ({ local_static_during_global_init_4() })
            .as_pointer()
            .bind_lvalue_const()
            .touch()
    });
    printf!(b"trivial %d\n", { trivial_9.with(|rc| *rc.borrow()).value });
    ({
        member_10
            .with(|v| v.as_pointer())
            .bind_lvalue_const()
            .touch()
    });
    printf!(
        b"captured %d\n",
        ({ (*capturing_11.with(Value::clone).borrow()).call() })
    );
}
thread_local!(
    static during_init_5: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                during_init_5.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static during_main_13: Value<Tracker> = {
        let __static: Value<Tracker> = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Tracker::constructor_1(__v.as_pointer(), 9);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                during_main_13.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_3() });
    ({ test_14() });
    printf!(b"return from main\n");
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = global_0.with(|_| ());
    let _ = before_6.with(|_| ());
    let _ = after_7.with(|_| ());
    let _ = holder_8.with(|_| ());
    let _ = trivial_9.with(|_| ());
    let _ = member_10.with(|_| ());
    let _ = capturing_11.with(|_| ());
}
