extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultConstructible)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Owner {
    pub fn take(this: Ptr<Self>) -> FnPtr<fn() -> i32> {
        return lambda!(
            {
                let self_: Value<Owner> = Rc::new(RefCell::new({
                    let __v: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
                    ConvertibleTo::convert(
                        <RvalueRef<Owner>>::bind((this).clone()),
                        __v.as_pointer(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || -> i32 {
                return ({ (*self_.borrow()).p.clone() }.read());
            }
        );
    }
}
impl ConstructibleFrom<(i32,)> for Owner {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, p).write(Ptr::alloc(v));
    }
}
impl ConvertibleTo<Owner> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Owner {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Owner as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Owner> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Owner {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Owner as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Owner> for RvalueRef<i32> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Owner {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Owner>,)) {
        let o = o.as_pointer();
        field!(this, p).write(o.with(|__s| __s.p.clone()));
        field!(o, p).write(Ptr::<i32>::null());
    }
}
impl MoveConstructible for Owner {}
impl ConvertibleTo<Owner> for RvalueRef<Owner> {}
impl Destructible for Owner {
    fn destroy(this: Ptr<Self>) {
        this.with(|__s| __s.p.clone()).delete();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(o, Owner, (i32,), (5,));
    let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let h: Value<Owner> = Rc::new(RefCell::new({
                let __v: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
                ConvertibleTo::convert(<RvalueRef<Owner>>::bind(o.as_pointer()), __v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
        },
        || -> i32 {
            return ({ (*h.borrow()).p.clone() }.read());
        }
    )));
    let _dtor_f =
        std::mem::DropGuard::new(f.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (*o.borrow()).p.clone() }).is_null());
    assert!(({ (({ (*f.borrow()).call() }) == 5) }));
    let g: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*f.borrow()).move_from()));
    let _dtor_g =
        std::mem::DropGuard::new(g.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (({ (*g.borrow()).call() }) == 5) }));
    let total: Value<i32> = Rc::new(RefCell::new(0));
    let consume: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
        {
            let h: Value<Owner> = Rc::new(RefCell::new({
                let __v: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
                <Owner as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (7,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            let total: Ptr<i32> = total.as_pointer();
        },
        || {
            {
                let __rhs = ({ (*h.borrow()).p.clone() }.read());
                total.with_mut(|__v| *__v = *__v + __rhs)
            };
            { (*h.borrow()).p.clone() }.write(0);
        }
    )));
    let _dtor_consume = std::mem::DropGuard::new(consume.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    ({ (*consume.borrow()).call() });
    ({ (*consume.borrow()).call() });
    assert!(({ ((*total.borrow()) == 7) }));
    object!(o2, Owner, (i32,), (9,));
    let t: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(({ Owner::take(o2.as_pointer()) })));
    let _dtor_t =
        std::mem::DropGuard::new(t.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(({ (*o2.borrow()).p.clone() }).is_null());
    assert!(({ (({ (*t.borrow()).call() }) == 9) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
