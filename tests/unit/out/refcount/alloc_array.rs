extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn All_0(arr: Ptr<Option<Value<Box<[i32]>>>>, mut N: i32, mut element: i32) {
    let mut all: Option<Value<Box<[i32]>>> = Some(Rc::new(RefCell::new(
        (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                all.decay()
                    .offset(({ ((*i.borrow()) as usize) }))
                    .write(element);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    arr.with_mut(|__b0| {
        (*__b0) = all.take();
    });
}
pub fn Consume_1(arr: ParameterObject<Option<Value<Box<[i32]>>>>, mut N: i32) -> i32 {
    let arr = arr.as_pointer();
    let mut sum: i32 = 0;
    let i: Value<i32> = Rc::new(RefCell::new(-1_i32));
    'loop_: while ((PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue())
        .as_pointer()
        .read())
        < N)
    {
        sum += (({
            (*arr.upgrade().deref())
                .decay()
                .offset(({ ((*i.borrow()) as usize) }))
        })
        .read());
    }
    return sum;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 10;
    let arr: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )))));
    ({ All_0(arr.as_pointer(), N, 1) });
    assert!(
        ({
            (({
                let _arr: Value<Option<Value<Box<[i32]>>>> =
                    Rc::new(RefCell::new((*arr.borrow_mut()).take()));
                Consume_1(ParameterObject::bind(_arr.as_pointer()), N)
            }) == 10)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
