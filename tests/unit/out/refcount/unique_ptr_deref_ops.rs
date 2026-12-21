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
    let p: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(10))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_p = std::mem::DropGuard::new(p.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v + 5)
    };
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v - 3)
    };
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v * 2)
    };
    let q: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new(1))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_q = std::mem::DropGuard::new(q.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let mut sum: i32 =
        ((({ (*p.borrow()).as_pointer() }).read()) + (({ (*q.borrow()).as_pointer() }).read()));
    assert!((sum == 25));
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    fn construct_from(p: Ptr<i32>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write((args.read()));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
