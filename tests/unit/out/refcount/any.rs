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
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32, i32)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Option<Rc<dyn std::any::Any>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new({
            let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Point::constructor_1(
                __v.as_pointer(),
                (temporary!(__tmp_0 = Rc::new(RefCell::new(3))).read()),
                (temporary!(__tmp_1 = Rc::new(RefCell::new(4))).read()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })))
    }));
    let _dtor_a =
        std::mem::DropGuard::new(a.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (*a.borrow()).is_some() }));
    let mut p: Ptr<Point> = {
        let mut __tmp_2 = { (a.as_pointer()) };
        if __tmp_2.is_null() {
            Ptr::null()
        } else {
            __tmp_2.with(|__a: &Option<Rc<dyn std::any::Any>>| {
                match __a.clone().map(|__r| __r.downcast::<RefCell<Point>>()) {
                    Some(Ok(__v)) => __v.as_pointer(),
                    _ => Ptr::null(),
                }
            })
        }
    };
    assert!(!((p).is_null()));
    assert!((p.with(|__s| __s.x) == 3));
    assert!((p.with(|__s| __s.y) == 4));
    assert!(
        ({
            let mut __tmp_3 = { (a.as_pointer()) };
            if __tmp_3.is_null() {
                Ptr::null()
            } else {
                __tmp_3.with(|__a: &Option<Rc<dyn std::any::Any>>| {
                    match __a.clone().map(|__r| __r.downcast::<RefCell<i32>>()) {
                        Some(Ok(__v)) => __v.as_pointer(),
                        _ => Ptr::null(),
                    }
                })
            }
        })
        .is_null()
    );
    let q: Ptr<Point> = {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_6 = {
                {
                    let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Point::constructor_1(
                        __v.as_pointer(),
                        (temporary!(__tmp_4 = Rc::new(RefCell::new(5))).read()),
                        (temporary!(__tmp_5 = Rc::new(RefCell::new(6))).read()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            let __value: Value<Point> = Rc::new(RefCell::new(__tmp_6));
            let __ptr = __value.as_pointer();
            (*a.borrow_mut()) = Some(__value);
            __ptr
        }
    };
    assert!((q.with(|__s| __s.x) == 5));
    assert!(
        ({
            let mut __tmp_7 = { (a.as_pointer()) };
            if __tmp_7.is_null() {
                Ptr::null()
            } else {
                __tmp_7.with(|__a: &Option<Rc<dyn std::any::Any>>| {
                    match __a.clone().map(|__r| __r.downcast::<RefCell<Point>>()) {
                        Some(Ok(__v)) => __v.as_pointer(),
                        _ => Ptr::null(),
                    }
                })
            }
        }
        .with(|__s| __s.y)
            == 6)
    );
    let b: Value<Option<Rc<dyn std::any::Any>>> = Rc::new(RefCell::new({
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_8 = Rc::new(RefCell::new(7))).read()),
        )))
    }));
    let _dtor_b =
        std::mem::DropGuard::new(b.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(
        (({
            let mut __tmp_9 = { (b.as_pointer()) };
            if __tmp_9.is_null() {
                Ptr::null()
            } else {
                __tmp_9.with(|__a: &Option<Rc<dyn std::any::Any>>| {
                    match __a.clone().map(|__r| __r.downcast::<RefCell<i32>>()) {
                        Some(Ok(__v)) => __v.as_pointer(),
                        _ => Ptr::null(),
                    }
                })
            }
        }
        .read())
            == 7)
    );
    (*b.borrow_mut()) = None;
    assert!(({ !((*b.borrow()).is_some()) }));
    assert!(
        ({
            let mut __tmp_10 = { (b.as_pointer()) };
            if __tmp_10.is_null() {
                Ptr::null()
            } else {
                __tmp_10.with(|__a: &Option<Rc<dyn std::any::Any>>| {
                    match __a.clone().map(|__r| __r.downcast::<RefCell<i32>>()) {
                        Some(Ok(__v)) => __v.as_pointer(),
                        _ => Ptr::null(),
                    }
                })
            }
        })
        .is_null()
    );
    let mut n: Ptr<Option<Rc<dyn std::any::Any>>> = Ptr::<Option<Rc<dyn std::any::Any>>>::null();
    assert!(
        (if n.is_null() {
            Ptr::null()
        } else {
            n.with(|__a: &Option<Rc<dyn std::any::Any>>| {
                match __a.clone().map(|__r| __r.downcast::<RefCell<i32>>()) {
                    Some(Ok(__v)) => __v.as_pointer(),
                    _ => Ptr::null(),
                }
            })
        })
        .is_null()
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
