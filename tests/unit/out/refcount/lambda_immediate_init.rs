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
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub j: i32,
    #[offset(4)]
    pub k: i32,
}
impl DefaultConstructible for S {
    fn default_constructor(this: &Ptr<Self>) {
        {
            SImpl::construct_1(this);
        }
    }
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                j: 10,
                k: (({
                    FnPtr::<fn() -> i32>::new(|| -> i32 {
                        {
                            return 3;
                        }
                    })
                    .call()
                }) + 1),
            }
        }
    }
}
thread_local!(
    pub static g_1: Value<i32> = Rc::new(RefCell::new(
        ({
            FnPtr::<fn() -> i32>::new(|| -> i32 {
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
            })
            .call()
        }),
    ));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        (({
            pick_0(
                ({
                    FnPtr::<fn() -> i32>::new(|| -> i32 {
                        {
                            return 237;
                        }
                    })
                    .call()
                }),
            )
        }) == 237)
    );
    assert!((({ pick_0(1,) }) == 1));
    let s: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    SImpl::construct_1(&s.as_pointer());
    assert!(({ (*s.borrow()).k } == 4));
    assert!((g_1.with(|rc| *rc.borrow()) == 10));
    let a: Value<i32> = Rc::new(RefCell::new(2));
    let mut c: i32 = ({
        lambda!(
            {
                let a: Ptr<i32> = a.as_pointer();
            },
            || -> i32 {
                a.with_mut(|__v| __v.postfix_inc());
                return ((a.read()) * 10);
            }
        )
        .call()
    });
    assert!((c == 30));
    assert!(({ ((*a.borrow()) == 3) }));
    return 0;
}
pub trait SImpl {
    fn construct_1(&self);
}
impl SImpl for Ptr<S> {
    fn construct_1(&self) {
        field!((*self), j).write(10);
        field!((*self), k).write(
            (({
                FnPtr::<fn() -> i32>::new(|| -> i32 {
                    {
                        return 3;
                    }
                })
                .call()
            }) + 1),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = g_1.with(|_| ());
}
