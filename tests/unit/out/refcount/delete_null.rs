extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static dtors_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static sum_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub x: i32,
}
impl Destructible for Counter {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        dtors_0.with(|rc| *rc.borrow_mut() += 1);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Reader {
    #[offset(0)]
    pub x: i32,
}
impl Destructible for Reader {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        sum_1.with(|rc| *rc.borrow_mut() += this.with(|__s| __s.x));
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
#[byte_size(4)]
pub struct Wrapper {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: Reader,
}
pub fn get_null_3() -> Ptr<Reader> {
    calls_2.with(|rc| *rc.borrow_mut() += 1);
    return Ptr::<Reader>::null();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut c1: Ptr<Counter> = Ptr::<Counter>::null();
    {
        let __p = c1;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    let mut c2: Ptr<Counter> = Ptr::<Counter>::null();
    {
        let __p = c2;
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    let mut r1: Ptr<Reader> = Ptr::<Reader>::null();
    {
        let __p = r1;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    let mut r2: Ptr<Reader> = Ptr::<Reader>::null();
    {
        let __p = r2;
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    let mut w1: Ptr<Wrapper> = Ptr::<Wrapper>::null();
    {
        let __p = w1;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    let mut w2: Ptr<Wrapper> = Ptr::<Wrapper>::null();
    {
        let __p = w2;
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    {
        let __p = ({ get_null_3() });
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    {
        let __p = ({ get_null_3() });
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    assert!((dtors_0.with(|rc| *rc.borrow()) == 0));
    assert!((sum_1.with(|rc| *rc.borrow()) == 0));
    assert!((calls_2.with(|rc| *rc.borrow()) == 2));
    let mut live_c: Ptr<Counter> = Ptr::alloc(Counter { x: 1 });
    {
        let __p = live_c;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    let mut live_r: Ptr<Reader> = Ptr::alloc(Reader { x: 10 });
    {
        let __p = live_r;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    let mut live_w: Ptr<Wrapper> = Ptr::alloc(Wrapper {
        inner: Reader { x: 7 },
    });
    {
        let __p = live_w;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    assert!((dtors_0.with(|rc| *rc.borrow()) == 1));
    assert!((sum_1.with(|rc| *rc.borrow()) == 17));
    printf!(
        b"dtors=%d sum=%d calls=%d\n",
        dtors_0.with(|rc| *rc.borrow()),
        sum_1.with(|rc| *rc.borrow()),
        calls_2.with(|rc| *rc.borrow())
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = dtors_0.with(|_| ());
    let _ = sum_1.with(|_| ());
    let _ = calls_2.with(|_| ());
}
