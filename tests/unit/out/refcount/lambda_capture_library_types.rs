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
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let v: Value<CxxVector<i32>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Constructor::construct((__v.as_pointer()), ((v.as_pointer()).bind_lvalue_const(),));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
        },
        || -> i32 {
            return ((CxxVector::size((v.as_pointer()).bind_lvalue_const())) as i32);
        }
    )));
    let _dtor_f = std::mem::DropGuard::new(f.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let g: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*f.borrow()).copy_from()));
    let _dtor_g = std::mem::DropGuard::new(g.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let h: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*f.borrow()).move_from()));
    let _dtor_h = std::mem::DropGuard::new(h.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    assert!(({ (({ (*g.borrow()).call() }) == 2) }));
    assert!(({ (({ (*h.borrow()).call() }) == 2) }));
    assert!(({ (({ (*f.borrow()).call() }) == 0) }));
    let p: Value<FnPtr<fn() -> i32>> = {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Rc::new(RefCell::new(lambda!(
            {
                let u: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
                    let __value: Value<i32> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                        __value.as_pointer(),
                        (<RvalueRef<i32>>::bind(temporary!(
                            __tmp_0 = Rc::new(RefCell::new(5))
                        )),),
                    );
                    Some(__value)
                }));
            },
            || -> i32 {
                return if !({ (*u.borrow()).as_pointer() }).is_null() {
                    (({ (*u.borrow()).as_pointer() }).read())
                } else {
                    0
                };
            }
        )))
    };
    let _dtor_p = std::mem::DropGuard::new(p.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let q: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*p.borrow()).move_from()));
    let _dtor_q = std::mem::DropGuard::new(q.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    assert!(({ (({ (*q.borrow()).call() }) == 5) }));
    assert!(({ (({ (*p.borrow()).call() }) == 0) }));
    let n: Value<i32> = Rc::new(RefCell::new(0));
    let inner: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let n: Value<i32> = Rc::new(RefCell::new((*n.borrow())));
        },
        || -> i32 {
            return (*(*n.borrow_mut()).prefix_inc());
        }
    )));
    let outer: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let inner: Value<FnPtr<fn() -> i32>> =
                Rc::new(RefCell::new((*inner.borrow()).copy_from()));
        },
        || -> i32 {
            return ({ (*inner.borrow()).call() }).clone();
        }
    )));
    assert!(({ (({ (*outer.borrow()).call() }) == 1) }));
    let outer2: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*outer.borrow()).copy_from()));
    assert!(({ (({ (*outer2.borrow()).call() }) == 2) }));
    assert!(({ (({ (*outer.borrow()).call() }) == 2) }));
    let outer3: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*outer.borrow()).move_from()));
    assert!(({ (({ (*outer3.borrow()).call() }) == 3) }));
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
