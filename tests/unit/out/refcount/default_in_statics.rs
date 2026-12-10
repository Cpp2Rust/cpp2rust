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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Inner {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(88)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(8)]
    pub p1: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub p2: Ptr<i32>,
    #[offset(16)]
    #[byte_size(24)]
    #[array_len(3)]
    pub arr: Box<[Ptr<i32>]>,
    #[offset(40)]
    #[byte_size(8)]
    pub cp: Ptr<i8>,
    #[offset(48)]
    #[byte_size(8)]
    pub pp: Ptr<Ptr<i32>>,
    #[offset(56)]
    #[byte_size(16)]
    pub inner: Inner,
    #[offset(72)]
    pub x: i32,
    #[offset(80)]
    #[byte_size(8)]
    pub fn_: FnPtr<fn(i32) -> i32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct Foo {
    #[offset(0)]
    #[byte_size(8)]
    pub s1: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub s2: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    pub fn1: FnPtr<fn(i32) -> i32>,
    #[offset(24)]
    #[byte_size(8)]
    pub fn2: FnPtr<fn(i32) -> i32>,
    #[offset(32)]
    pub n: i32,
}
thread_local!(
    pub static static_fn_0: Value<FnPtr<fn(i32) -> i32>> = {
        let __static: Value<FnPtr<fn(i32) -> i32>> =
            Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::null()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_fn_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static static_outer_1: Value<Outer> = {
        let __static: Value<Outer> = Rc::new(RefCell::new(<Outer>::default()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_outer_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static static_inner_array_2: Value<Box<[Inner]>> = {
        let __static: Value<Box<[Inner]>> = Rc::new(RefCell::new(
            (0..2).map(|_| <Inner>::default()).collect::<Box<[Inner]>>(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_inner_array_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static static_foo_3: Value<Foo> = {
        let __static: Value<Foo> = Rc::new(RefCell::new(Foo {
            s1: Ptr::<i8>::from_string_literal(b"hello"),
            s2: Ptr::<i8>::null(),
            fn1: FnPtr::<fn(i32) -> i32>::null(),
            fn2: FnPtr::<fn(i32) -> i32>::null(),
            n: 42,
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_foo_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static static_foo_array_4: Value<Box<[Foo]>> = {
        let __static: Value<Box<[Foo]>> = Rc::new(RefCell::new(Box::new([
            Foo {
                s1: Ptr::<i8>::from_string_literal(b"first"),
                s2: Ptr::<i8>::null(),
                fn1: FnPtr::<fn(i32) -> i32>::null(),
                fn2: FnPtr::<fn(i32) -> i32>::null(),
                n: 1,
            },
            Foo {
                s1: Ptr::<i8>::from_string_literal(b"second"),
                s2: Ptr::<i8>::null(),
                fn1: FnPtr::<fn(i32) -> i32>::null(),
                fn2: FnPtr::<fn(i32) -> i32>::null(),
                n: 2,
            },
        ])));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(static_foo_array_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn check_local_static_5() {
    assert!(({ (*local_outer_6.with(Value::clone).borrow()).p1.clone() }).is_null());
    assert!(({ (*local_outer_6.with(Value::clone).borrow()).fn_.clone() }).is_null());
    assert!(({ (*local_fn_7.with(Value::clone).borrow()).is_null() }));
    assert!(({ (*local_p_8.with(Value::clone).borrow()).is_null() }));
}
thread_local!(
    static local_outer_6: Value<Outer> = {
        let __static: Value<Outer> = Rc::new(RefCell::new(<Outer>::default()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(local_outer_6.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    static local_fn_7: Value<FnPtr<fn(i32) -> i32>> = {
        let __static: Value<FnPtr<fn(i32) -> i32>> =
            Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::null()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(local_fn_7.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    static local_p_8: Value<Ptr<i32>> = {
        let __static: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(local_p_8.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(({ (*static_fn_0.with(Value::clone).borrow()).is_null() }));
    assert!(({ (*static_outer_1.with(Value::clone).borrow()).p1.clone() }).is_null());
    assert!(({ (*static_outer_1.with(Value::clone).borrow()).p2.clone() }).is_null());
    assert!(({ (*static_outer_1.with(Value::clone).borrow()).cp.clone() }).is_null());
    assert!(({ (*static_outer_1.with(Value::clone).borrow()).pp.clone() }).is_null());
    assert!(({ (*static_outer_1.with(Value::clone).borrow()).fn_.clone() }).is_null());
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                assert!(
                    (array_elem!(static_outer_1.with(|v| v.as_pointer()), arr, i).read()).is_null()
                );
            }
            i.prefix_inc();
        }
    }
    assert!(
        ({
            (*static_outer_1.with(Value::clone).borrow())
                .inner
                .name
                .clone()
        })
        .is_null()
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                assert!(
                    ({
                        (*static_inner_array_2.with(Value::clone).borrow())[(i) as usize]
                            .name
                            .clone()
                    })
                    .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    assert!(({ (*static_foo_3.with(Value::clone).borrow()).s2.clone() }).is_null());
    assert!(({ (*static_foo_3.with(Value::clone).borrow()).fn1.clone() }).is_null());
    assert!(({ (*static_foo_3.with(Value::clone).borrow()).fn2.clone() }).is_null());
    assert!(({ (*static_foo_3.with(Value::clone).borrow()).n } == 42));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                assert!(
                    ({
                        (*static_foo_array_4.with(Value::clone).borrow())[(i) as usize]
                            .s2
                            .clone()
                    })
                    .is_null()
                );
                assert!(
                    ({
                        (*static_foo_array_4.with(Value::clone).borrow())[(i) as usize]
                            .fn1
                            .clone()
                    })
                    .is_null()
                );
                assert!(
                    ({
                        (*static_foo_array_4.with(Value::clone).borrow())[(i) as usize]
                            .fn2
                            .clone()
                    })
                    .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    ({ check_local_static_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = static_fn_0.with(|_| ());
    let _ = static_outer_1.with(|_| ());
    let _ = static_inner_array_2.with(|_| ());
    let _ = static_foo_3.with(|_| ());
    let _ = static_foo_array_4.with(|_| ());
}
