extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static destroyed_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static last_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn get(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.v);
    }
}
impl Destructible for S {
    fn destroy(this: Ptr<Self>) {
        (*destroyed_0.with(Value::clone).borrow_mut()).postfix_inc();
        last_1.with(|rc| *rc.borrow_mut() = this.with(|__s| __s.v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub inner: S,
    #[offset(4)]
    pub w: i32,
}
pub fn make_2(__return: Ptr<S>, mut v: i32) {
    __return.write(S { v: v });
    return;
}
pub fn make_outer_3(__return: Ptr<Outer>) {
    __return.write(Outer {
        inner: S { v: 7 },
        w: 8,
    });
    return;
}
pub fn use_4(s: Ptr<S>) -> i32 {
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 0));
    return s.with(|__s| __s.v);
}
pub fn value_5(s: Ptr<S>) -> i32 {
    return s.with(|__s| __s.v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({ make_2(__v.as_pointer(), 1) });
    };
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 1));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    &({
        let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({ make_2(__v.as_pointer(), 2) });
    });
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 2));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    let mut x: i32 = {
        let __tmp_0: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            ({ make_2(__tmp_0.as_pointer(), 3) });
            __tmp_0.as_pointer()
        }
        .with(|__s| __s.v)
    };
    assert!(
        ((x == 3) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 3)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let __tmp_1: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        x = ({
            S::get({
                ({ make_2(__tmp_1.as_pointer(), 4) });
                __tmp_1.as_pointer()
            })
        })
    };
    assert!(
        ((x == 4) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 4)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let __tmp_2: Value<Outer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        x = {
            ({ make_outer_3(__tmp_2.as_pointer()) });
            __tmp_2.as_pointer()
        }
        .with(|__s| __s.inner.v)
    };
    assert!(
        ((x == 7) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 7)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let mut __tmp_3: S;
        x = {
            (*{
                __tmp_3 = S { v: 5 };
                &mut __tmp_3
            })
            .v
        }
    };
    assert!((x == 5) && (destroyed_0.with(|rc| *rc.borrow()) == 1));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let __tmp_4: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        x = ({
            ({ make_2(__tmp_4.as_pointer(), 6) });
            use_4(__tmp_4.as_pointer())
        })
    };
    assert!(
        ((x == 6) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 6)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let mut __tmp_5: Value<S>;
        let mut __tmp_6: Value<S>;
        x = (({
            __tmp_5 = Rc::new(RefCell::new(S { v: 1 }));
            value_5(__tmp_5.as_pointer())
        }) + ({
            __tmp_6 = Rc::new(RefCell::new(S { v: 2 }));
            value_5(__tmp_6.as_pointer())
        }))
    };
    assert!((x == 3) && (destroyed_0.with(|rc| *rc.borrow()) == 2));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let __tmp_7: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        x = {
            if (x == 3) {
                ({ make_2(__tmp_7.as_pointer(), 9) });
            } else {
                (__tmp_7.as_pointer()).write(S { v: 10 });
            };
            __tmp_7.as_pointer()
        }
        .with(|__s| __s.v)
    };
    assert!(
        ((x == 9) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 9)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let __tmp_8: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let r: Ptr<S> = {
            ({ make_2(__tmp_8.as_pointer(), 11) });
            __tmp_8.as_pointer()
        };
        assert!((destroyed_0.with(|rc| *rc.borrow()) == 0) && (r.with(|__s| __s.v) == 11));
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 11));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let s: Value<S> = Rc::new(RefCell::new(S { v: 12 }));
        let _dtor_s =
            std::mem::DropGuard::new(s.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        {
            let __tmp_9: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                ({ make_2(__tmp_9.as_pointer(), 13) });
                assign!(s = __tmp_9)
            })
        };
        assert!(
            ((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 13))
                && ({ (*s.borrow()).v } == 13)
        );
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 2) && (last_1.with(|rc| *rc.borrow()) == 13));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_0.with(|_| ());
    let _ = last_1.with(|_| ());
}
