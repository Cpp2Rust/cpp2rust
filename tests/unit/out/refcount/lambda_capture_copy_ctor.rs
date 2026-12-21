#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub copies: i32,
    #[offset(4)]
    pub moves: i32,
}
impl Counted {
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
    pub fn constructor_2(self: Ptr<Self>, o: LvalueRef<Const<Counted>>) {
        let o = o.as_pointer();
        field!(self, copies).write((o.with(|__s| __s.copies) + 1));
        field!(self, moves).write(o.with(|__s| __s.moves));
    }
    pub fn constructor_3(self: Ptr<Self>, o: RvalueRef<Counted>) {
        let o = o.as_pointer();
        field!(self, copies).write(o.with(|__s| __s.copies));
        field!(self, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
impl Default for Counted {
    fn default() -> Self {
        {
            Counted {
                copies: 0,
                moves: 0,
            }
        }
    }
}
thread_local!(
    pub static drops_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(1)]
pub struct Dropped {}
impl Dropped {
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
    pub fn constructor_2(self: Ptr<Self>, _a0: LvalueRef<Const<Dropped>>) {
        let _a0 = _a0.as_pointer();
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Dropped>) {
        let _a0 = _a0.as_pointer();
    }
}
impl Destructible for Dropped {
    fn destroy(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        (*drops_0.with(Value::clone).borrow_mut()).postfix_inc();
    }
}
impl Default for Dropped {
    fn default() -> Self {
        { Dropped {} }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<Counted> = Rc::new(RefCell::new(<Counted>::default()));
    let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            #[copy_constructor(Counted::constructor_2)]
            #[move_constructor(Counted::constructor_3)]
            let c: Value<Counted> = Rc::new(RefCell::new({
                let __v: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Counted::constructor_2(__v.as_pointer(), LvalueRef::bind(c.as_pointer()));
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
        temporary!(__tmp_0: Value<Counted > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(
            __tmp_0,
            ({
                lambda!(
                    {
                        #[copy_constructor(Counted::constructor_2)]
                        #[move_constructor(Counted::constructor_3)]
                        let c: Value<Counted> = Rc::new(RefCell::new({
                            let __v: Value<Counted> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Counted::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind(c.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                    },
                    |__return: Ptr<Counted>| {
                        Counted::constructor_2(__return.clone(), LvalueRef::bind(c.as_pointer()));
                        return;
                    }
                )
                .call(__tmp_0.as_pointer())
            })
        )
        .with(|__s| __s.copies)
    };
    assert!((returned == 2));
    let arr: Value<Box<[Counted]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Counted>::default())
            .collect::<Box<[Counted]>>(),
    ));
    let a: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            #[copy_constructor(Counted::constructor_2, 2)]
            #[move_constructor(Counted::constructor_3, 2)]
            let arr: Value<Box<[Counted]>> = Rc::new(RefCell::new({
                let __v: Value<Box<[Counted]>> = Rc::new(RefCell::new(
                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                ));
                for __tmp_1 in 0..2 {
                    Counted::constructor_2(
                        __v.as_pointer().decay().offset(__tmp_1),
                        LvalueRef::bind(arr.decay().offset(__tmp_1)),
                    );
                }
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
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
                #[copy_constructor(Dropped::constructor_2)]
                #[move_constructor(Dropped::constructor_3)]
                let d: Value<Dropped> = Rc::new(RefCell::new(<Dropped>::default()));
            },
            || {}
        )));
        let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        let m2: Value<FnPtr<fn()>> = Rc::new(RefCell::new((*m.borrow()).move_from()));
        let _dtor_m2 = std::mem::DropGuard::new(m2.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
    }
    assert!((drops_0.with(|rc| *rc.borrow()) == 2));
    {
        let k: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
            {
                #[copy_constructor(Dropped::constructor_2)]
                #[move_constructor(Dropped::constructor_3)]
                let d: Value<Dropped> = Rc::new(RefCell::new(<Dropped>::default()));
            },
            || {}
        )));
        let _dtor_k = std::mem::DropGuard::new(k.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        let k2: Value<FnPtr<fn()>> = Rc::new(RefCell::new((*k.borrow()).copy_from()));
        let _dtor_k2 = std::mem::DropGuard::new(k2.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
    }
    assert!((drops_0.with(|rc| *rc.borrow()) == 4));
    {
        let inner: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
            {
                #[copy_constructor(Dropped::constructor_2)]
                #[move_constructor(Dropped::constructor_3)]
                let d: Value<Dropped> = Rc::new(RefCell::new(<Dropped>::default()));
            },
            || {}
        )));
        let _dtor_inner = std::mem::DropGuard::new(inner.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        let outer: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
            {
                let inner: Value<FnPtr<fn()>> =
                    Rc::new(RefCell::new((*inner.borrow()).copy_from()));
            },
            || {}
        )));
        let _dtor_outer = std::mem::DropGuard::new(outer.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
    }
    assert!((drops_0.with(|rc| *rc.borrow()) == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = drops_0.with(|_| ());
}
