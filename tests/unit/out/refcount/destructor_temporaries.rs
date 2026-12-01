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
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Copyable, Default)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for S {
    fn destroy(this: &Ptr<Self>) {
        (*destroyed_0.with(Value::clone).borrow_mut()).postfix_inc();
        last_1.with(|rc| *rc.borrow_mut() = (*this).with(|__s| __s.v));
    }
}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Destructible, Copyable, Default,
)]
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(4)]
    #[destroy]
    pub inner: S,
    #[offset(4)]
    pub w: i32,
}
pub fn make_2(this: Ptr<S>, mut v: i32) {
    this.write(S { v: v });
    return;
}
pub fn make_outer_3(this: Ptr<Outer>) {
    this.write(Outer {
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
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        ({ make_2(Ptr::clone(&__v.as_pointer()), 1) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 1));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    &({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        ({ make_2(Ptr::clone(&__v.as_pointer()), 2) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 2));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    let mut x: i32 = {
        {
            let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
            ({ make_2(Ptr::clone(&__v.as_pointer()), 3) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
        .v
    };
    assert!(
        ((x == 3) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 3)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    x = ({
        SImpl::get(
            &Rc::new(RefCell::new({
                let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
                ({ make_2(Ptr::clone(&__v.as_pointer()), 4) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }))
            .as_pointer(),
        )
    });
    assert!(
        ((x == 4) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 4)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    x = {
        {
            let __v: Value<Outer> = Rc::new(RefCell::new(<Outer>::zero_init()));
            ({ make_outer_3(Ptr::clone(&__v.as_pointer())) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
        .inner
        .v
    };
    assert!(
        ((x == 7) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 7)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    x = { S { v: 5 }.v };
    assert!((x == 5) && (destroyed_0.with(|rc| *rc.borrow()) == 1));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    x = ({
        let _s: Value<S> = Rc::new(RefCell::new({
            let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
            ({ make_2(Ptr::clone(&__v.as_pointer()), 6) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        use_4(_s.as_pointer())
    });
    assert!(
        ((x == 6) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 6)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    x = (({
        let _s: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
        value_5(_s.as_pointer())
    }) + ({
        let _s: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
        value_5(_s.as_pointer())
    }));
    assert!((x == 3) && (destroyed_0.with(|rc| *rc.borrow()) == 2));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    x = {
        (if (x == 3) {
            {
                let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
                ({ make_2(Ptr::clone(&__v.as_pointer()), 9) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        } else {
            S { v: 10 }
        })
        .v
    };
    assert!(
        ((x == 9) && (destroyed_0.with(|rc| *rc.borrow()) == 1))
            && (last_1.with(|rc| *rc.borrow()) == 9)
    );
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let __tmp_0: Value<S> = Rc::new(RefCell::new({
            let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
            ({ make_2(Ptr::clone(&__v.as_pointer()), 11) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let r: Ptr<S> = __tmp_0.as_pointer();
        assert!((destroyed_0.with(|rc| *rc.borrow()) == 0) && (r.with(|__s| __s.v) == 11));
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 11));
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        let s: Value<S> = Rc::new(RefCell::new(S { v: 12 }));
        let _dtor_s =
            std::mem::DropGuard::new(s.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
        let __rhs = {
            let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
            ({ make_2(Ptr::clone(&__v.as_pointer()), 13) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        (*s.borrow_mut()) = __rhs;
        assert!(
            ((destroyed_0.with(|rc| *rc.borrow()) == 1) && (last_1.with(|rc| *rc.borrow()) == 13))
                && ({ (*s.borrow()).v } == 13)
        );
    }
    assert!((destroyed_0.with(|rc| *rc.borrow()) == 2) && (last_1.with(|rc| *rc.borrow()) == 13));
    return 0;
}
pub trait SImpl {
    fn get(&self) -> i32;
}
impl SImpl for Ptr<S> {
    fn get(&self) -> i32 {
        return (*self).with(|__s| __s.v);
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_0.with(|_| ());
    let _ = last_1.with(|_| ());
}
