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
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Inner>,
}
thread_local!(
    pub static alpha_0: Value<Inner> = {
        let __static: Value<Inner> = Rc::new(RefCell::new(Inner { value: 1 }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(alpha_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static beta_1: Value<Inner> = {
        let __static: Value<Inner> = Rc::new(RefCell::new(Inner { value: 2 }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(beta_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static shared_2: Value<Inner> = {
        let __static: Value<Inner> = Rc::new(RefCell::new(Inner { value: 42 }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(shared_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static items_3: Value<Box<[Ptr<Inner>]>> = {
        let __static: Value<Box<[Ptr<Inner>]>> = Rc::new(RefCell::new(Box::new([
            (alpha_0.with(|v| v.as_pointer())),
            (beta_1.with(|v| v.as_pointer())),
        ])));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(items_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static obj_4: Value<Outer> = {
        let __static: Value<Outer> = Rc::new(RefCell::new(Outer {
            p: (shared_2.with(|v| v.as_pointer())),
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(obj_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        (({
            let __idx0 = (0) as usize;
            items_3.with(|rc| rc.borrow()[__idx0].clone())
        })
        .with(|__s| __s.value)
            == 1)
    );
    assert!(
        (({
            let __idx0 = (1) as usize;
            items_3.with(|rc| rc.borrow()[__idx0].clone())
        })
        .with(|__s| __s.value)
            == 2)
    );
    assert!(({ (*obj_4.with(Value::clone).borrow()).p.clone() }.with(|__s| __s.value) == 42));
    assert!(
        (({
            let __idx0 = (0) as usize;
            cache_5.with(|rc| rc.borrow()[__idx0].clone())
        })
        .with(|__s| __s.value)
            == 1)
    );
    assert!(
        (({
            let __idx0 = (1) as usize;
            cache_5.with(|rc| rc.borrow()[__idx0].clone())
        })
        .with(|__s| __s.value)
            == 2)
    );
    return 0;
}
thread_local!(
    static cache_5: Value<Box<[Ptr<Inner>]>> = {
        let __static: Value<Box<[Ptr<Inner>]>> = Rc::new(RefCell::new(Box::new([
            (alpha_0.with(|v| v.as_pointer())),
            (beta_1.with(|v| v.as_pointer())),
        ])));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(cache_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn __cpp2rust_init_globals() {
    let _ = alpha_0.with(|_| ());
    let _ = beta_1.with(|_| ());
    let _ = shared_2.with(|_| ());
    let _ = items_3.with(|_| ());
    let _ = obj_4.with(|_| ());
}
