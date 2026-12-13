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
    let arr1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([5, 2, 8, 1, 3])));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(arr1.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(arr1.decay().offset((5) as isize)));
        let __distance: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __distance.as_pointer(),
            __last.as_pointer().bind_lvalue_const(),
            __first.as_pointer().bind_lvalue_const(),
        );
        let __n: isize = __distance.as_pointer().read();
        let __at = |__i: isize| -> Ptr<i32> {
            let __index: Value<isize> = Rc::new(RefCell::new(__i));
            ({
                let __r: Value<<Ptr<i32> as Subscripting<isize>>::SubscriptingResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Subscripting::subscripting(
                    __r.as_pointer(),
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                );
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            })
            .as_pointer()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x);
            let __b = __at(__y);
            if FnPtr::<fn(i32, i32) -> bool>::new(|mut x: i32, mut y: i32| -> bool {
                {
                    return (x < y);
                }
            })
            .call(__a.read(), __b.read())
            {
                std::cmp::Ordering::Less
            } else if FnPtr::<fn(i32, i32) -> bool>::new(|mut x: i32, mut y: i32| -> bool {
                {
                    return (x < y);
                }
            })
            .call(__b.read(), __a.read())
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, __at);
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
