#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let fact: Value<FnPtr<Generic>> =
        Rc::new(RefCell::new(lambda!(Generic, {}, |self_: FnPtr<
            Generic,
        >,
                                                   mut n: i32|
         -> i32 {
            let self_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(self_));
            if (n <= 1) {
                return 1;
            }
            return (n
                * ({
                    (*self_.borrow())
                        .spec::<fn(FnPtr<Generic>, i32) -> i32>(0)
                        .call({ (*self_.borrow()).copy_from() }, (n - 1))
                }));
        })));
    assert!(
        ({
            (({
                (*fact.borrow())
                    .spec::<fn(FnPtr<Generic>, i32) -> i32>(0)
                    .call({ (*fact.borrow()).copy_from() }, 5)
            }) == 120)
        })
    );
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    let fib: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {
            let calls: Ptr<i32> = calls.as_pointer();
        },
        |self_: LvalueRef<FnPtr<Generic>>, mut n: i32| -> i32 {
            let self_ = self_.as_pointer();
            calls.with_mut(|__v| __v.postfix_inc());
            if (n <= 2) {
                return 1;
            }
            return (({
                (*self_.upgrade().deref())
                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                    .call(LvalueRef::bind((self_).clone()), (n - 1))
            }) + ({
                (*self_.upgrade().deref())
                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                    .call(LvalueRef::bind((self_).clone()), (n - 2))
            }));
        }
    )));
    assert!(
        ({
            (({
                (*fib.borrow())
                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                    .call(LvalueRef::bind(fib.as_pointer()), 6)
            }) == 8)
        })
    );
    assert!(({ ((*calls.borrow()) == 15) }));
    let depth: Value<i32> = Rc::new(RefCell::new(0));
    let count_down: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {
            let depth: Ptr<i32> = depth.as_pointer();
        },
        |self_: LvalueRef<Const<FnPtr<Generic>>>, mut n: i32| {
            let self_ = self_.as_pointer();
            if (n == 0) {
                return;
            }
            depth.with_mut(|__v| __v.postfix_inc());
            ({
                (*self_.upgrade().deref())
                    .spec::<fn(LvalueRef<Const<FnPtr<Generic>>>, i32)>(0)
                    .call(LvalueRef::bind((self_).clone()), (n - 1))
            });
        }
    )));
    ({
        (*count_down.borrow())
            .spec::<fn(LvalueRef<Const<FnPtr<Generic>>>, i32)>(0)
            .call(LvalueRef::bind(count_down.as_pointer()), 4)
    });
    assert!(({ ((*depth.borrow()) == 4) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
