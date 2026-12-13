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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 10) {
            'for_body: {
                CxxVector::push_back(
                    (v.as_pointer()).bind_lvalue(),
                    (i.as_pointer()).bind_lvalue_const(),
                );
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    let mut sum: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read());
            sum += x;
        }
    }
    assert!((sum == 45));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
