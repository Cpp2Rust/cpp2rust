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
    DefaultInitializable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(RvalueRef<Self>,)> for MoveOnly {
    fn constructor(this: &Ptr<Self>, (o,): (RvalueRef<MoveOnly>,)) {
        let o = o.as_pointer();
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for MoveOnly {}
impl MoveAssignable for MoveOnly {
    fn move_assign(this: &Ptr<Self>, o: RvalueRef<MoveOnly>) -> Ptr<MoveOnly> {
        let o = o.as_pointer();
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
impl ConstructibleFrom<()> for ConstMoveAssign {
    fn constructor(this: &Ptr<Self>, (): ()) {
        field!((*this), mark).write(0);
    }
}
impl DefaultConstructible for ConstMoveAssign {}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        {
            {
                let __v: Value<ConstMoveAssign> =
                    Rc::new(RefCell::new(<ConstMoveAssign>::zero_init()));
                <ConstMoveAssign as ConstructibleFrom<()>>::constructor(&__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn make_0(this: Ptr<MoveOnly>, mut v: i32) {
    object!(m, MoveOnly(v));
    <MoveOnly as ConstructibleFrom<(RvalueRef<MoveOnly>,)>>::constructor(
        &this,
        (RvalueRef::bind(m.as_pointer()),),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, MoveOnly(1));
    object!(b, MoveOnly(2));
    object!(c, MoveOnly(3));
    assign!(a = RvalueRef(b));
    assert!(({ (*a.borrow()).v } == 2));
    assert!(({ (*b.borrow()).v } == 0));
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnlyImpl::construct(&_o.as_pointer(), 3);
        assign!(b = RvalueRef(_o))
    });
    assign!(c = RvalueRef(*assign!(a = RvalueRef(b))));
    assert!(
        (({ (*b.borrow()).v } == 0) && ({ (*a.borrow()).v } == 0)) && ({ (*c.borrow()).v } == 3)
    );
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        MoveOnlyImpl::construct(&_o.as_pointer(), 5);
        assign!(a = RvalueRef(_o))
    });
    assert!(({ (*a.borrow()).v } == 5));
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        ({ make_0(Ptr::clone(&_o.as_pointer()), 6) });
        assign!(a = RvalueRef(_o))
    });
    assert!(({ (*a.borrow()).v } == 6));
    assign!(a = RvalueRef(a));
    assert!(({ (*a.borrow()).v } == 6));
    let vec_: Value<Vec<MoveOnly>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __tmp_1: Value<MoveOnly> = Rc::new(RefCell::new(<MoveOnly>::zero_init()));
        match ({
            MoveOnlyImpl::construct(&__tmp_1.as_pointer(), 7);
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => MoveConstructible::push_moved(&vec_.as_pointer(), (__tmp_0).clone()),
        }
    };
    object!(d, MoveOnly(8));
    assign!(*vec_.decay().offset(0_usize) = RvalueRef(d));
    assert!(({ (*vec_.borrow())[0_usize].v } == 8));
    assert!(({ (*d.borrow()).v } == 0));
    object!(m, ConstMoveAssign);
    object!(m1, ConstMoveAssign);
    object!(m2, ConstMoveAssign);
    object!(cm, ConstMoveAssign);
    ConstMoveAssignImpl::operator_assign_2(&m1.as_pointer(), m.as_pointer());
    ConstMoveAssignImpl::operator_assign_3(&m2.as_pointer(), cm.as_pointer());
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
