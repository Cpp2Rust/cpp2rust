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
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn sum_0(mut p: Point) -> i32 {
    return (p.x + p.y);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<Option<Value<Point>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Point as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<Point>>::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(Point { x: 3, y: 4 }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_p = std::mem::DropGuard::new(p.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        field!(({ (*p.borrow()).as_pointer() }), x).with_mut(|__v| *__v = *__v + 10)
    };
    field!(({ (*p.borrow()).as_pointer() }), y).write(
        (({ (*p.borrow()).as_pointer() }).with(|__s| __s.x)
            + ({ (*p.borrow()).as_pointer() }).with(|__s| __s.y)),
    );
    let mut s: i32 = ({ sum_0({ (*({ (*p.borrow()).as_pointer() }).upgrade().deref()) }) });
    assert!((s == 30));
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for Point {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(args.read());
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
