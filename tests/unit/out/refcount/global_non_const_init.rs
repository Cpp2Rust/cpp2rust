extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn next_0() -> i32 {
    return (*(*counter_1.with(Value::clone).borrow_mut()).prefix_inc());
}
thread_local!(
    static counter_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(counter_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn marker_2(mut tag: u8) -> u8 {
    return ((((tag as i32) << 3) | 2) as u8);
}
thread_local!(
    pub static signature_3: Value<Box<[u8]>> = {
        let __static: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([
            ({ marker_2(1_u8) }),
            4_u8,
            (('B' as i8) as u8),
        ])));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(signature_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static single_4: Value<u8> = {
        let __static: Value<u8> = Rc::new(RefCell::new(({ marker_2(2_u8) })));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(single_4.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static from_call_5: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(({ next_0() })));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(from_call_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static depends_on_call_6: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new((from_call_5.with(|rc| *rc.borrow()) + 1)));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(depends_on_call_6.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[byte_size(4)]
pub struct Ctor {
    #[offset(0)]
    pub v: i32,
}
impl Ctor {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
    }
}
impl Default for Ctor {
    fn default() -> Self {
        { Ctor { v: ({ next_0() }) } }
    }
}
thread_local!(
    pub static default_ctor_7: Value<Ctor> = {
        let __static: Value<Ctor> = Rc::new(RefCell::new(<Ctor>::default()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(default_ctor_7.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static arg_ctor_8: Value<Ctor> = {
        let __static: Value<Ctor> = Rc::new(RefCell::new({
            let __v: Value<Ctor> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Ctor::constructor_2(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(arg_ctor_8.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static str_9: Value<Vec<i8>> = {
        let __static: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = Ptr::<i8>::from_string_literal(b"abc").to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(str_9.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static inline_member_11: Value<Ctor> = {
        let __static: Value<Ctor> = Rc::new(RefCell::new({
            let __v: Value<Ctor> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Ctor::constructor_2(__v.as_pointer(), 5);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(inline_member_11.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Holder {}
thread_local!(
    pub static member_10: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(({ next_0() })));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(member_10.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn local_static_12() -> i32 {
    return (once_13.with(|rc| *rc.borrow()) + { local_ctor_14.with(|rc| *rc.borrow()).v });
}
thread_local!(
    static once_13: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(({ next_0() })));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(once_13.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    static local_ctor_14: Value<Ctor> = {
        let __static: Value<Ctor> = Rc::new(RefCell::new({
            let __v: Value<Ctor> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Ctor::constructor_2(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(local_ctor_14.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Singleton {
    #[offset(0)]
    pub hits: i32,
}
impl Singleton {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn instance() -> Ptr<Singleton> {
        return s_15.with(|v| v.as_pointer());
    }
}
impl Default for Singleton {
    fn default() -> Self {
        { Singleton { hits: 0 } }
    }
}
thread_local!(
    static s_15: Value<Singleton> = {
        let __static: Value<Singleton> = Rc::new(RefCell::new(<Singleton>::default()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(s_15.with(Value::clone).as_pointer())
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
        ((({
            let __idx0 = (0) as usize;
            signature_3.with(|rc| rc.borrow()[__idx0])
        }) as i32)
            == 10)
    );
    assert!(
        ((({
            let __idx0 = (1) as usize;
            signature_3.with(|rc| rc.borrow()[__idx0])
        }) as i32)
            == 4)
    );
    assert!(((single_4.with(|rc| *rc.borrow()) as i32) == 18));
    assert!((from_call_5.with(|rc| *rc.borrow()) == 1));
    assert!((depends_on_call_6.with(|rc| *rc.borrow()) == 2));
    assert!(({ default_ctor_7.with(|rc| *rc.borrow()).v } == 2));
    assert!(({ arg_ctor_8.with(|rc| *rc.borrow()).v } == 7));
    assert!(
        ({
            Ptr::<i8>::from_string_literal(b"abc").with_c_str(|__s| {
                (*str_9.with(Value::clone).borrow())
                    [..(*str_9.with(Value::clone).borrow()).len().saturating_sub(1)]
                    == *__s
            })
        })
    );
    assert!((member_10.with(|rc| *rc.borrow()) == 3));
    assert!(({ inline_member_11.with(|rc| *rc.borrow()).v } == 5));
    assert!((({ local_static_12() }) == 7));
    assert!((({ local_static_12() }) == 7));
    field!(({ Singleton::instance() }), hits).with_mut(|__v| __v.postfix_inc());
    field!(({ Singleton::instance() }), hits).with_mut(|__v| __v.postfix_inc());
    assert!((({ Singleton::instance() }).with(|__s| __s.hits) == 2));
    assert!((({ Singleton::instance() }) == ({ Singleton::instance() })));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = signature_3.with(|_| ());
    let _ = single_4.with(|_| ());
    let _ = from_call_5.with(|_| ());
    let _ = depends_on_call_6.with(|_| ());
    let _ = default_ctor_7.with(|_| ());
    let _ = arg_ctor_8.with(|_| ());
    let _ = str_9.with(|_| ());
    let _ = inline_member_11.with(|_| ());
    let _ = member_10.with(|_| ());
}
