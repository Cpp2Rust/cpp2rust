extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub copies: i32,
    #[offset(4)]
    pub moves: i32,
}
impl ConstructibleFrom<()> for Counted {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Counted {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<Counted>>,)) {
        let o = o.as_pointer();
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
}
impl CopyConstructible for Counted {}
impl ConvertibleTo<Counted> for LvalueRef<Const<Counted>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Counted {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Counted>,)) {
        let o = o.as_pointer();
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
impl MoveConstructible for Counted {}
impl ConvertibleTo<Counted> for RvalueRef<Counted> {}
impl Default for Counted {
    fn default() -> Self {
        {
            {
                let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
                <Counted as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
thread_local!(
    pub static drops_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Conversions)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct Dropped {}
impl ConstructibleFrom<()> for Dropped {
    fn constructor(this: Ptr<Self>, _: ()) {}
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Dropped {
    fn constructor(this: Ptr<Self>, (_a0,): (LvalueRef<Const<Dropped>>,)) {
        let _a0 = _a0.as_pointer();
    }
}
impl CopyConstructible for Dropped {}
impl ConvertibleTo<Dropped> for LvalueRef<Const<Dropped>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Dropped {
    fn constructor(this: Ptr<Self>, (_a0,): (RvalueRef<Dropped>,)) {
        let _a0 = _a0.as_pointer();
    }
}
impl MoveConstructible for Dropped {}
impl ConvertibleTo<Dropped> for RvalueRef<Dropped> {}
impl Destructible for Dropped {
    fn destroy(this: Ptr<Self>) {
        (*drops_0.with(Value::clone).borrow_mut()).postfix_inc();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(c, Counted);
    let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let c: Value<Counted> = Rc::new(RefCell::new({
                let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
                <Counted as ConstructibleFrom<(LvalueRef<Const<Counted>>,)>>::constructor(
                    __v.as_pointer(),
                    (LvalueRef::bind(c.as_pointer()),),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
        },
        || -> i32 {
            return (({ (*c.borrow()).copies } * 10) + { (*c.borrow()).moves });
        }
    )));
    assert!(({ (({ (*f.borrow()).call() }) == 10) }));
    let g: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*f.borrow()).copy_from()));
    assert!(({ (({ (*g.borrow()).call() }) == 20) }));
    assert!(({ (({ (*f.borrow()).call() }) == 10) }));
    let h: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*f.borrow()).move_from()));
    assert!(({ (({ (*h.borrow()).call() }) == 11) }));
    let mut returned: i32 = {
        let __tmp_0: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        { ( { lambda! ( { let c : Value<Counted > = Rc::new(RefCell::new({ let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init())); <Counted as ConstructibleFrom<(LvalueRef<Const<Counted>>,)>>::constructor(__v.as_pointer(), (LvalueRef::bind(c .as_pointer() ),)) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )) ;
} , | __return: Ptr< Counted > , | { ConvertibleTo::convert(<LvalueRef<Const<Counted >>>::bind(c .as_pointer() ), __return.clone()) ;
return ;
;
} ) .call ( Ptr::clone(&__tmp_0.as_pointer()) , ) } ) ; __tmp_0.as_pointer() } .with(|__s| __s . copies )
    };
    assert!((returned == 2));
    let arr: Value<Box<[Counted]>> = Rc::new(RefCell::new(Box::new(
        std::array::from_fn::<_, 2, _>(|_| {
            let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
            <Counted as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }),
    )));
    let a: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let arr: Value<Box<[Counted]>> = Rc::new(RefCell::new(Box::new(
                std::array::from_fn::<_, 2, _>(|__i: usize| {
                    let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
                    <Counted as ConstructibleFrom<(LvalueRef<Const<Counted>>,)>>::constructor(
                        __v.as_pointer(),
                        (LvalueRef::bind(arr.decay().offset(__i)),),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )));
        },
        || -> i32 {
            return ({ (*arr.borrow())[(0) as usize].copies } + {
                (*arr.borrow())[(1) as usize].copies
            });
        }
    )));
    assert!(({ (({ (*a.borrow()).call() }) == 2) }));
    let a2: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*a.borrow()).copy_from()));
    assert!(({ (({ (*a2.borrow()).call() }) == 4) }));
    let a3: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new((*a.borrow()).move_from()));
    assert!(({ (({ (*a3.borrow()).call() }) == 2) }));
    {
        let m: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
            {
                let d: Value<Dropped> = Rc::new(RefCell::new({
                    let __v: Value<Dropped> = Rc::new(RefCell::new(<Dropped>::zero_init()));
                    <Dropped as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || {}
        )));
        let _dtor_m =
            std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        let m2: Value<FnPtr<fn()>> = Rc::new(RefCell::new((*m.borrow()).move_from()));
        let _dtor_m2 =
            std::mem::DropGuard::new(m2.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((drops_0.with(|rc| *rc.borrow()) == 2));
    {
        let k: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
            {
                let d: Value<Dropped> = Rc::new(RefCell::new({
                    let __v: Value<Dropped> = Rc::new(RefCell::new(<Dropped>::zero_init()));
                    <Dropped as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || {}
        )));
        let _dtor_k =
            std::mem::DropGuard::new(k.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        let k2: Value<FnPtr<fn()>> = Rc::new(RefCell::new((*k.borrow()).copy_from()));
        let _dtor_k2 =
            std::mem::DropGuard::new(k2.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((drops_0.with(|rc| *rc.borrow()) == 4));
    {
        let inner: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
            {
                let d: Value<Dropped> = Rc::new(RefCell::new({
                    let __v: Value<Dropped> = Rc::new(RefCell::new(<Dropped>::zero_init()));
                    <Dropped as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
            },
            || {}
        )));
        let _dtor_inner =
            std::mem::DropGuard::new(inner.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        let outer: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
            {
                let inner: Value<FnPtr<fn()>> =
                    Rc::new(RefCell::new((*inner.borrow()).copy_from()));
            },
            || {}
        )));
        let _dtor_outer =
            std::mem::DropGuard::new(outer.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    }
    assert!((drops_0.with(|rc| *rc.borrow()) == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = drops_0.with(|_| ());
}
