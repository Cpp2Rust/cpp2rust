extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn pick_0(mut x: i32) -> i32 {
    return x;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub j: i32,
    #[offset(4)]
    pub k: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                j: 10,
                k: {
                    temporary!(__tmp_0: Value<FnPtr<fn() -> i32 > >);
                    (({
                        (*temporary!(
                            __tmp_0 =
                                Rc::new(RefCell::new(FnPtr::<fn() -> i32>::new(|| -> i32 {
                                    {
                                        return 3;
                                    }
                                })))
                        )
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .call()
                    }) + 1)
                },
            }
        }
    }
}
thread_local!(
    pub static g_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(
            ({
                temporary!(__tmp_1: Value<FnPtr<fn() -> i32 > >);
                ({
                    (*temporary!(
                        __tmp_1 = Rc::new(RefCell::new(FnPtr::<fn() -> i32>::new(|| -> i32 {
                            {
                                let mut s: i32 = 0;
                                {
                                    let mut i: i32 = 1;
                                    'loop_: while (i <= 4) {
                                        'for_body: {
                                            s += i;
                                        }
                                        i.postfix_inc();
                                    }
                                }
                                return s;
                            }
                        })))
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .call()
                })
            })
            .clone(),
        ));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(g_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_2: Value<FnPtr<fn() -> i32 > >);
        assert!(
            (({
                pick_0({
                    ({
                        (*temporary!(
                            __tmp_2 =
                                Rc::new(RefCell::new(FnPtr::<fn() -> i32>::new(|| -> i32 {
                                    {
                                        return 237;
                                    }
                                })))
                        )
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .call()
                    })
                    .clone()
                })
            }) == 237)
        )
    };
    assert!((({ pick_0(1,) }) == 1));
    let mut s: S = <S>::default();
    assert!((s.k == 4));
    assert!((g_1.with(|rc| *rc.borrow()) == 10));
    let a: Value<i32> = Rc::new(RefCell::new(2));
    let mut c: i32 = ({
        temporary!(__tmp_3: Value<FnPtr<fn() -> i32 > >);
        ({
            (*temporary!(
                __tmp_3 = Rc::new(RefCell::new(lambda!(
                    {
                        let a: Ptr<i32> = a.as_pointer();
                    },
                    || -> i32 {
                        a.with_mut(|__v| __v.postfix_inc());
                        return ((a.read()) * 10);
                    }
                )))
            )
            .as_pointer()
            .upgrade()
            .deref())
            .call()
        })
    })
    .clone();
    assert!((c == 30));
    assert!(({ ((*a.borrow()) == 3) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = g_1.with(|_| ());
}
