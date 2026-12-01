extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(12)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl CopyConstructible for Tracked {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Tracked>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write((o.with(|__s| __s.copies) + 1));
        field!((*this), moves).write(o.with(|__s| __s.moves));
    }
}
impl MoveConstructible for Tracked {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<Tracked>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), copies).write(o.with(|__s| __s.copies));
        field!((*this), moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        let __src: Value<Tracked> = Rc::new(RefCell::new(Tracked {
            v: self.v.clone(),
            copies: self.copies.clone(),
            moves: self.moves.clone(),
        }));
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn chosen_overload_0(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kLvalueOverload;
}
pub fn chosen_overload_1(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kRvalueOverload;
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    CopyConstructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(Tracked, construct_1, mut_ptr)]
#[cpp_from_move(Tracked, construct_2, ptr)]
#[byte_size(12)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(12)]
    pub t: Tracked,
}
impl MoveConstructible for Holder {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Holder>) {
        field!((*this), t).write({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            MoveConstructible::move_constructor(&__v.as_pointer(), { field_ptr!(_a0, t) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    }
}
pub fn forward_once_2(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_0((x).clone()) });
}
pub fn forward_once_3(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_1((x).clone()) });
}
pub fn forward_twice_4(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_2((x).clone()) });
}
pub fn forward_twice_5(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_3((x).clone()) });
}
pub fn forward_into_ctor_6(x: Ptr<Tracked>) -> Holder {
    return {
        let __v: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
        HolderImpl::construct_1(&__v.as_pointer(), { (x).clone() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_into_ctor_7(x: Ptr<Tracked>) -> Holder {
    return {
        let __v: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
        HolderImpl::construct_2(&__v.as_pointer(), { (x).clone() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let lvalue: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct(&__v.as_pointer(), { 7 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ((({ forward_once_2(lvalue.as_pointer(),) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*lvalue.borrow()).v } == 7));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct(&__v.as_pointer(), { 8 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            forward_once_3(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let relayed: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct(&__v.as_pointer(), { 9 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ((({ forward_twice_4(relayed.as_pointer(),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ (*relayed.borrow()).v } == 9));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::construct(&__v.as_pointer(), { 10 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            forward_twice_5(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let kept: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::construct(&__v.as_pointer(), { 11 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut from_lvalue: Holder = ({ forward_into_ctor_6(kept.as_pointer()) });
    assert!((from_lvalue.t.v == 11));
    assert!((from_lvalue.t.copies == 1));
    assert!((from_lvalue.t.moves == 0));
    assert!(({ (*kept.borrow()).v } == 11));
    let mut from_rvalue: Holder = ({
        let _x: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::construct(&__v.as_pointer(), { 12 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        forward_into_ctor_7(_x.as_pointer())
    });
    assert!((from_rvalue.t.v == 12));
    assert!((from_rvalue.t.copies == 0));
    assert!((from_rvalue.t.moves == 1));
    return 0;
}
pub trait HolderImpl {
    fn construct_1(&self, x: Ptr<Tracked>);
    fn construct_2(&self, x: Ptr<Tracked>);
}
impl HolderImpl for Ptr<Holder> {
    fn construct_1(&self, x: Ptr<Tracked>) {
        field!((*self), t).write({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            CopyConstructible::copy_constructor(&__v.as_pointer(), { (x).clone() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    }
    fn construct_2(&self, x: Ptr<Tracked>) {
        field!((*self), t).write({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            MoveConstructible::move_constructor(&__v.as_pointer(), { (x).clone() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    }
}
pub trait TrackedImpl {
    fn construct(&self, v: i32);
}
impl TrackedImpl for Ptr<Tracked> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
        field!((*self), copies).write(0);
        field!((*self), moves).write(0);
    }
}
pub fn __cpp2rust_init_globals() {}
