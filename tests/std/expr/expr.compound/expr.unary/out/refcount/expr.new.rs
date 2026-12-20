extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static constructed_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static destroyed_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub w: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(1);
        field!(this, w).write(7);
        (*constructed_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, w).write(7);
        (*constructed_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for Counted {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destroyed_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pod {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn test_2() {
    constructed_0.with(|rc| {
        *rc.borrow_mut() = {
            destroyed_1.with(|rc| *rc.borrow_mut() = 0);
            destroyed_1.with(|rc| *rc.borrow())
        }
    });
    let mut storage: AnyPtr = libcc2rs::c_malloc((8usize));
    let mut p: Ptr<Counted> = {
        let __p = (storage).reinterpret_cast::<Counted>();
        Counted::constructor_2(__p.clone(), 5);
        __p
    };
    assert!(({ (p).to_any() } == { (storage).clone() }));
    assert!(
        ((constructed_0.with(|rc| *rc.borrow()) == 1)
            && (destroyed_1.with(|rc| *rc.borrow()) == 0))
    );
    assert!(((p.with(|__s| __s.v) == 5) && (p.with(|__s| __s.w) == 7)));
    field!(p, v).write(6);
    assert!((storage.reinterpret_cast::<Counted>().with(|__s| __s.v) == 6));
    ({ <Counted as Destructible>::destroy(LvalueRef::bind((p).clone())) });
    assert!((destroyed_1.with(|rc| *rc.borrow()) == 1));
    let mut q: Ptr<Counted> = {
        let __p = (storage).reinterpret_cast::<Counted>();
        Counted::constructor_1(__p.clone());
        __p
    };
    assert!(({ (q).to_any() } == { (storage).clone() }));
    assert!(((q.with(|__s| __s.v) == 1) && (constructed_0.with(|rc| *rc.borrow()) == 2)));
    ({ <Counted as Destructible>::destroy(LvalueRef::bind((q).clone())) });
    assert!((destroyed_1.with(|rc| *rc.borrow()) == 2));
    libcc2rs::c_free(((storage).clone()));
}
pub fn test_3() {
    constructed_0.with(|rc| {
        *rc.borrow_mut() = {
            destroyed_1.with(|rc| *rc.borrow_mut() = 0);
            destroyed_1.with(|rc| *rc.borrow())
        }
    });
    {
        object!(object, Counted::constructor_2(3));
        ({ <Counted as Destructible>::destroy(LvalueRef::bind(object.as_pointer())) });
        {
            let __p = ((object.as_pointer()).to_any()).reinterpret_cast::<Counted>();
            Counted::constructor_2(__p.clone(), 4);
            __p
        };
        assert!(({ (*object.borrow()).v } == 4));
        assert!(
            ((constructed_0.with(|rc| *rc.borrow()) == 2)
                && (destroyed_1.with(|rc| *rc.borrow()) == 1))
        );
    }
    assert!((destroyed_1.with(|rc| *rc.borrow()) == 2));
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let mut y: i32 = (*x.borrow());
    {
        let __p = ((x.as_pointer()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(2);
        __p
    };
    assert!(({ (y == 1) && ((*x.borrow()) == 2) }));
}
pub fn test_4() {
    object!(object, Counted::constructor_2(3));
    let mut p: Ptr<Counted> = {
        let __p = ((object.as_pointer()).to_any()).reinterpret_cast::<Counted>();
        Counted::constructor_2(
            __p.clone(),
            ({ (*object.borrow()).v } + { (*object.borrow()).w }),
        );
        __p
    };
    assert!(((p.with(|__s| __s.v) == 10) && (p.with(|__s| __s.w) == 7)));
}
pub fn test_5() {
    let mut storage: AnyPtr = libcc2rs::c_malloc((8usize));
    let mut i: Ptr<i32> = {
        let __p = (storage).reinterpret_cast::<i32>();
        __p
    };
    i.write(8);
    assert!(((i.read()) == 8));
    i = {
        let __p = (storage).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
    assert!(((i.read()) == 0));
    let mut pod: Ptr<Pod> = {
        let __p = (storage).reinterpret_cast::<Pod>();
        (__p.clone()).write(Pod { a: 1, b: 2 });
        __p
    };
    assert!(((pod.with(|__s| __s.a) == 1) && (pod.with(|__s| __s.b) == 2)));
    pod = {
        let __p = (storage).reinterpret_cast::<Pod>();
        (__p.clone()).write(<Pod>::default());
        __p
    };
    assert!(((pod.with(|__s| __s.a) == 0) && (pod.with(|__s| __s.b) == 0)));
    libcc2rs::c_free(((storage).clone()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = constructed_0.with(|_| ());
    let _ = destroyed_1.with(|_| ());
}
