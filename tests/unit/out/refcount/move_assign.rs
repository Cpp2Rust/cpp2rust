extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveConstructible for MoveOnly {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<MoveOnly>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for MoveOnly {
    fn move_assign(this: &Ptr<Self>, o: Ptr<MoveOnly>) -> Ptr<MoveOnly> {
        if ((*this) == (o)) {
            return (*this).clone();
        }
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (*this).clone();
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible)]
#[byte_size(4)]
pub struct ConstMoveAssign {
    #[offset(0)]
    pub mark: i32,
}
impl DefaultConstructible for ConstMoveAssign {
    fn default_constructor(this: &Ptr<Self>) {
        field!((*this), mark).write(0);
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        {
            {
                let __v: Value<ConstMoveAssign> =
                    Rc::new(RefCell::new(<ConstMoveAssign>::zero_init()));
                DefaultConstructible::default_constructor(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn make_0(this: Ptr<MoveOnly>, mut v: i32) {
    let m: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&m.as_pointer(), { v });
    MoveConstructible::move_constructor(&this, { m.as_pointer() });
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&a.as_pointer(), { 1 });
    let b: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&b.as_pointer(), { 2 });
    let c: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&c.as_pointer(), { 3 });
    ({ MoveAssignable::move_assign(&a.as_pointer(), b.as_pointer()) });
    assert!(({ (*a.borrow()).v } == 2));
    assert!(({ (*b.borrow()).v } == 0));
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnlyImpl::construct(&_o.as_pointer(), { 3 });
        MoveAssignable::move_assign(&b.as_pointer(), _o.as_pointer())
    });
    ({
        MoveAssignable::move_assign(
            &c.as_pointer(),
            ({ MoveAssignable::move_assign(&a.as_pointer(), b.as_pointer()) }),
        )
    });
    assert!(
        (({ (*b.borrow()).v } == 0) && ({ (*a.borrow()).v } == 0)) && ({ (*c.borrow()).v } == 3)
    );
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnlyImpl::construct(&_o.as_pointer(), { 5 });
        MoveAssignable::move_assign(&a.as_pointer(), _o.as_pointer())
    });
    assert!(({ (*a.borrow()).v } == 5));
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        ({ make_0(Ptr::clone(&_o.as_pointer()), 6) });
        MoveAssignable::move_assign(&a.as_pointer(), _o.as_pointer())
    });
    assert!(({ (*a.borrow()).v } == 6));
    ({ MoveAssignable::move_assign(&a.as_pointer(), a.as_pointer()) });
    assert!(({ (*a.borrow()).v } == 6));
    let vec_: Value<Vec<MoveOnly>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __tmp_1: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        match ({
            MoveOnlyImpl::construct(&__tmp_1.as_pointer(), { 7 });
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => {
                let __a1 = {
                    let __v: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
                    MoveConstructible::move_constructor(&__v.as_pointer(), { (__tmp_0).clone() });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                (*vec_.borrow_mut()).push(__a1)
            }
        }
    };
    let d: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
    MoveOnlyImpl::construct(&d.as_pointer(), { 8 });
    ({ MoveAssignable::move_assign(&vec_.decay().offset(0_usize), d.as_pointer()) });
    assert!(({ (*vec_.borrow())[0_usize].v } == 8));
    assert!(({ (*d.borrow()).v } == 0));
    let m: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::zero_init()));
    DefaultConstructible::default_constructor(&m.as_pointer());
    let m1: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::zero_init()));
    DefaultConstructible::default_constructor(&m1.as_pointer());
    let m2: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::zero_init()));
    DefaultConstructible::default_constructor(&m2.as_pointer());
    let cm: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::zero_init()));
    DefaultConstructible::default_constructor(&cm.as_pointer());
    ({ ConstMoveAssignImpl::operator_assign_2(&m1.as_pointer(), m.as_pointer()) });
    ({ ConstMoveAssignImpl::operator_assign_3(&m2.as_pointer(), cm.as_pointer()) });
    assert!(({ (*m1.borrow()).mark } == 1));
    assert!(({ (*m2.borrow()).mark } == 10));
    return 0;
}
pub trait ConstMoveAssignImpl {
    fn operator_assign_2(&self, o: Ptr<ConstMoveAssign>) -> Ptr<ConstMoveAssign>;
    fn operator_assign_3(&self, o: Ptr<ConstMoveAssign>) -> Ptr<ConstMoveAssign>;
}
impl ConstMoveAssignImpl for Ptr<ConstMoveAssign> {
    fn operator_assign_2(&self, o: Ptr<ConstMoveAssign>) -> Ptr<ConstMoveAssign> {
        field!((*self), mark).write((o.with(|__s| __s.mark) + 1));
        return (*self).clone();
    }
    fn operator_assign_3(&self, o: Ptr<ConstMoveAssign>) -> Ptr<ConstMoveAssign> {
        field!((*self), mark).write((o.with(|__s| __s.mark) + 10));
        return (*self).clone();
    }
}
pub trait MoveOnlyImpl {
    fn construct(&self, v: i32);
}
impl MoveOnlyImpl for Ptr<MoveOnly> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub fn __cpp2rust_init_globals() {}
