extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static constructions_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, LvalueRef<Const<Foo >>)]
#[constructor(constructor_4, RvalueRef<Foo >)]
#[byte_size(4)]
pub struct Foo {
    #[offset(0)]
    pub v: i32,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        (*constructions_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, kv: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let kv = kv.as_pointer();
        field!(this, v).write((*(*kv.upgrade().deref()).1.borrow()));
        (*constructions_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<Foo>>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        (*constructions_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<Foo>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_2() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3, 4, 5])));
    constructions_0.with(|rc| *rc.borrow_mut() = 0);
    moves_1.with(|rc| *rc.borrow_mut() = 0);
    object!(v, CxxVector<Foo>, |v| {
        DefaultConstructible::default_constructor((v.clone()));
        CxxVector::insert_iterators(
            (v.clone()).bind_lvalue(),
            CxxVector::end((v.clone()).bind_lvalue()),
            src.decay(),
            src.decay().offset((5) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                Foo::constructor_1(__return.clone(), (__arg0.read()));
            },
        );
    });
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v)
                == 1))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 4_usize).with(|__s| __s.v) == 5)
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
    assert!((moves_1.with(|rc| *rc.borrow()) == 0));
}
pub fn test_3() {
    let src: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    {
        let k: Value<i32> = Rc::new(RefCell::new(1));
        'loop_: while ((*k.borrow()) <= 5) {
            'for_body: {
                let __rhs = ((*k.borrow()) * 10);
                ({ (*src.borrow_mut()).subscript(k.as_pointer(), || 0_i32) }).write(__rhs);
            }
            (*k.borrow_mut()).prefix_inc();
        }
    }
    constructions_0.with(|rc| *rc.borrow_mut() = 0);
    moves_1.with(|rc| *rc.borrow_mut() = 0);
    object!(v, CxxVector<Foo>, |v| {
        DefaultConstructible::default_constructor((v.clone()));
        CxxVector::insert_iterators(
            (v.clone()).bind_lvalue(),
            CxxVector::end((v.clone()).bind_lvalue()),
            src.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
            src.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                Foo::constructor_2(__return.clone(), LvalueRef::bind((__arg0).clone()));
            },
        );
    });
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v)
                == 10))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 4_usize).with(|__s| __s.v)
                == 50)
    );
    assert!((constructions_0.with(|rc| *rc.borrow()) == 5));
    assert!((moves_1.with(|rc| *rc.borrow()) == 0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = constructions_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
