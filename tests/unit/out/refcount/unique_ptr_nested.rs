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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(8)]
    pub inner: Option<Value<Inner>>,
}
impl Outer {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        field!(this, inner)
            .write(field!(_a0, inner).with_mut(|__v: &mut Option<Value<Inner>>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, inner).write(None);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let o: Value<Option<Value<Outer>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(new_object::<Outer, _, _>((<RvalueRef<Outer>>::bind(
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(Outer {
                    inner: Some(new_object::<Inner, _, _>(Inner { x: 10, y: 20 })),
                }))
            ),
        ),)))
    }));
    let _dtor_o = std::mem::DropGuard::new(o.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        field!(
            (({ (*o.borrow()).as_pointer() }).with(|__s| __s.inner.clone())).as_pointer(),
            x
        )
        .with_mut(|__v| *__v = *__v + 5)
    };
    let mut sum: i32 = ((({ (*o.borrow()).as_pointer() }).with(|__s| __s.inner.clone()))
        .as_pointer()
        .with(|__s| __s.x)
        + (({ (*o.borrow()).as_pointer() }).with(|__s| __s.inner.clone()))
            .as_pointer()
            .with(|__s| __s.y));
    let a: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(new_object::<i32, _, _>(100))));
    let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let b: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(new_object::<i32, _, _>(0))));
    let _dtor_b = std::mem::DropGuard::new(b.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ (*b.borrow()).as_pointer() }).write((({ (*a.borrow()).as_pointer() }).read()));
    assert!(((sum + (({ (*b.borrow()).as_pointer() }).read())) == 135));
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for Outer {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Outer::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
