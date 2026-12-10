extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn bump_0(mut calls: Ptr<i32>, mut delta: i32) -> i32 {
    {
        calls.with_mut(|__v| *__v = *__v + delta)
    };
    return (calls.read());
}
pub fn pick_1(a: Ptr<Box<[i32]>>, mut calls: Ptr<i32>) -> Ptr<Box<[i32]>> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    return (a).clone();
}
thread_local!(
    pub static global_calls_2: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(global_calls_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static global_array_3: Value<Box<[i32]>> = {
        let __static: Value<Box<[i32]>> =
            Rc::new(RefCell::new(Box::<[i32]>::from(std::array::from_fn::<
                _,
                1,
                _,
            >(|_| 0_i32))));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(global_array_3.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn global_pick_4() -> Ptr<Box<[i32]>> {
    (*global_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
    return global_array_3.with(|v| v.as_pointer());
}
thread_local!(
    pub static global_size_5: Value<usize> = {
        let __static: Value<usize> = Rc::new(RefCell::new(match (({ global_pick_4() }),) {
            (__tmp_0,) => 1,
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(global_size_5.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn make_array_6(__return: Ptr<Box<[i32]>>, mut calls: Ptr<i32>) {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    __return.write(Box::<[i32]>::from([1, 2, 3]));
    return;
}
pub fn tag_7(mut calls: Ptr<i32>) -> Ptr<i8> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    return Ptr::<i8>::from_string_literal(b"");
}
pub fn read_calls_8(mut calls: Ptr<i32>) -> i32 {
    return if false { 1 } else { (calls.read()) };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut size: usize = global_size_5.with(|rc| *rc.borrow());
    printf!(
        b"global n=%zu calls=%d\n",
        size,
        global_calls_2.with(|rc| *rc.borrow())
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(std::array::from_fn::<
        _,
        1,
        _,
    >(|_| 0_i32))));
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    let mut n: usize = match (({ pick_1(a.as_pointer(), (calls.as_pointer())) }),) {
        (__tmp_1,) => 1,
    };
    printf!(b"array n=%zu calls=%d\n", n, (*calls.borrow()));
    (*calls.borrow_mut()) = 0;
    let mut result: i64 = {
        let mut __tmp_2 = { (({ bump_0((calls.as_pointer()), 1) }) as i64) };
        let mut __tmp_3 = { (({ bump_0((calls.as_pointer()), 2) }) as i64) };
        __tmp_2
    };
    printf!(b"order value=%ld calls=%d\n", result, (*calls.borrow()));
    (*calls.borrow_mut()) = 0;
    {
        temporary!(__tmp_5: Value<Box<[i32]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        n = match (temporary!(
            __tmp_5,
            ({ make_array_6(__tmp_5.as_pointer(), (calls.as_pointer()),) })
        )
        .as_pointer(),)
        {
            (__tmp_4,) => 3,
        }
    };
    printf!(b"temporary n=%zu calls=%d\n", n, (*calls.borrow()));
    (*calls.borrow_mut()) = 0;
    let mut nan: f32 = {
        let mut __tmp_6 = { ({ tag_7((calls.as_pointer())) }) };
        f32::NAN
    };
    printf!(
        b"pointer nan=%d calls=%d\n",
        ((nan != nan) as i32),
        (*calls.borrow())
    );
    (*calls.borrow_mut()) = 2;
    result = {
        let mut __tmp_7 = { (({ read_calls_8((calls.as_pointer())) }) as i64) };
        let mut __tmp_8 = { (({ bump_0((calls.as_pointer()), 2) }) as i64) };
        __tmp_7
    };
    printf!(b"snapshot value=%ld state=%d\n", result, (*calls.borrow()));
    (*calls.borrow_mut()) = 0;
    result = 1_i64;
    printf!(
        b"pure n=%zu value=%ld folded=%ld calls=%d\n",
        1,
        10_i64,
        result,
        (*calls.borrow())
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = global_calls_2.with(|_| ());
    let _ = global_array_3.with(|_| ());
    let _ = global_size_5.with(|_| ());
}
