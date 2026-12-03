extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Tracker {
    #[offset(0)]
    pub tag: i32,
}
impl Tracker {
    pub fn touch(this: Ptr<Self>) {
        printf!(b"touch %d\n", this.with(|__s| __s.tag));
    }
}
impl ConstructibleFrom<(i32,)> for Tracker {
    fn constructor(this: Ptr<Self>, (mut tag,): (i32,)) {
        field!(this, tag).write(tag);
        printf!(b"construct %d\n", tag);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Tracker {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Tracker {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl Destructible for Tracker {
    fn destroy(this: Ptr<Self>) {
        printf!(b"destroy %d\n", this.with(|__s| __s.tag));
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct HoldsTracker {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub member: Tracker,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(4)]
pub struct TriviallyDestructible {
    #[offset(0)]
    pub value: i32,
}
thread_local!(
    pub static global_0: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(global_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn never_called_1() {
    ({ Tracker::touch(never_constructed_2.with(|v| v.as_pointer())) });
}
pub fn test_3() {
    ({ Tracker::touch(global_0.with(|v| v.as_pointer())) });
}
thread_local!(
    static never_constructed_2: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (100,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(never_constructed_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn local_static_during_global_init_4() -> Ptr<Tracker> {
    return during_init_5.with(|v| v.as_pointer());
}
thread_local!(
    pub static before_6: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (2,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(before_6.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static after_7: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(
                __v.as_pointer(),
                ((({ local_static_during_global_init_4() }).with(|__s| __s.tag) + 1),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(after_7.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static holder_8: Value<HoldsTracker> = {
        let __static = Rc::new(RefCell::new(HoldsTracker {
            member: {
                let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
                <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (5,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(holder_8.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static trivial_9: Value<TriviallyDestructible> =
        Rc::new(RefCell::new(TriviallyDestructible { value: 6 }));
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(1)]
pub struct p3_reverse_completion_order_WithStaticMember {}
thread_local!(
    pub static member_10: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (7,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(member_10.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static capturing_11: Value<FnPtr<fn() -> i32>> = {
        let __static = Rc::new(RefCell::new(lambda!(
            {
                let captured: Value<Tracker> = Rc::new(RefCell::new({
                    let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
                    <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (8,));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || -> i32 {
                return { (*captured.borrow()).tag };
            }
        )));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(capturing_11.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn run_local_static_12() {
    ({ Tracker::touch(during_main_13.with(|v| v.as_pointer())) });
}
pub fn test_14() {
    ({ run_local_static_12() });
    ({ run_local_static_12() });
    ({ Tracker::touch(({ local_static_during_global_init_4() })) });
    printf!(b"trivial %d\n", { trivial_9.with(|rc| *rc.borrow()).value });
    ({ Tracker::touch(member_10.with(|v| v.as_pointer())) });
    printf!(
        b"captured %d\n",
        ({ (*capturing_11.with(Value::clone).borrow()).call() })
    );
}
thread_local!(
    static during_init_5: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (3,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(during_init_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    static during_main_13: Value<Tracker> = {
        let __static = Rc::new(RefCell::new({
            let __v: Value<Tracker> = Rc::new(RefCell::new(<Tracker>::zero_init()));
            <Tracker as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (9,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(during_main_13.with(Value::clone).as_pointer())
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
