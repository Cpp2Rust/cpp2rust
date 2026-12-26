extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn All_0(arr: LvalueRef<Option<Value<Box<[i32]>>>>, mut N: i32, mut element: i32) {
    let arr = arr.as_pointer();
    let all: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )))));
    let _dtor_all = DestroyGuard::new(&all);
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                (all.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                    .offset((i as usize))
                    .write(element);
            }
            i.prefix_inc();
        }
    }
    arr.with_mut(|__b0| {
        (*__b0) = (*all.borrow_mut()).take();
    });
}
pub fn Consume_1(arr: ParameterObject<Option<Value<Box<[i32]>>>>, mut N: i32) -> i32 {
    let arr = arr.as_pointer();
    let mut sum: i32 = 0;
    let mut i: i32 = -1_i32;
    'loop_: while ((*i.prefix_inc()) < N) {
        sum += (((arr).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
            .offset((i as usize))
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
    let _dtor_arr = DestroyGuard::new(&arr);
    ({ All_0(LvalueRef::bind(arr.as_pointer()), N, 1) });
    {
        temporary!(__tmp_0: Value<Option<Value<Box<[i32]>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_0 = Rc::new(RefCell::new((*arr.borrow_mut()).take())));
                Consume_1(ParameterObject::bind(__tmp_0.as_pointer()), N)
            }) == 10)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
