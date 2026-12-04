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
    DefaultInitializable,
    Swappable,
    Default,
    Conversions,
)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<MoveOnly >)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<MoveOnly>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for MoveOnly {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<MoveOnly>) -> Ptr<MoveOnly> {
        let o = o.as_pointer();
        if (this == (o)) {
            return (this).clone();
        }
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (this).clone();
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Conversions)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct ConstMoveAssign {
    #[offset(0)]
    pub mark: i32,
}
impl ConstMoveAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mark).write(0);
    }
    pub fn operator_assign_2(this: Ptr<Self>, o: Ptr<ConstMoveAssign>) -> Ptr<ConstMoveAssign> {
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
        return (this).clone();
    }
    pub fn operator_assign_3(this: Ptr<Self>, o: Ptr<ConstMoveAssign>) -> Ptr<ConstMoveAssign> {
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
        return (this).clone();
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        {
            {
                let __v: Value<ConstMoveAssign> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ConstMoveAssign::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn make_0(__return: Ptr<MoveOnly>, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return.clone(), RvalueRef::bind(m.as_pointer()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_1(2));
    object!(c, MoveOnly::constructor_1(3));
    assign!(a = RvalueRef(b));
    assert!(({ (*a.borrow()).v } == 2));
    assert!(({ (*b.borrow()).v } == 0));
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MoveOnly::constructor_1(_o.as_pointer(), 3);
        assign!(b = RvalueRef(_o))
    });
    assign!(c = RvalueRef(*assign!(a = RvalueRef(b))));
    assert!(
        (({ (*b.borrow()).v } == 0) && ({ (*a.borrow()).v } == 0)) && ({ (*c.borrow()).v } == 3)
    );
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MoveOnly::constructor_1(_o.as_pointer(), 5);
        assign!(a = RvalueRef(_o))
    });
    assert!(({ (*a.borrow()).v } == 5));
    ({
        let _o: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({ make_0(Ptr::clone(&_o.as_pointer()), 6) });
        assign!(a = RvalueRef(_o))
    });
    assert!(({ (*a.borrow()).v } == 6));
    assign!(a = RvalueRef(a));
    assert!(({ (*a.borrow()).v } == 6));
    let vec_: Value<Vec<MoveOnly>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __tmp_1: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            MoveOnly::constructor_1(__tmp_1.as_pointer(), 7);
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => MoveConstructible::push_moved(&vec_.as_pointer(), (__tmp_0).clone()),
        }
    };
    object!(d, MoveOnly::constructor_1(8));
    assign!(*vec_.decay().offset(0_usize) = RvalueRef(d));
    assert!(({ (*vec_.borrow())[0_usize].v } == 8));
    assert!(({ (*d.borrow()).v } == 0));
    object!(m, ConstMoveAssign::constructor_1());
    object!(m1, ConstMoveAssign::constructor_1());
    object!(m2, ConstMoveAssign::constructor_1());
    object!(cm, ConstMoveAssign::constructor_1());
    ConstMoveAssign::operator_assign_2(m1.as_pointer(), m.as_pointer());
    ConstMoveAssign::operator_assign_3(m2.as_pointer(), cm.as_pointer());
    assert!(({ (*m1.borrow()).mark } == 1));
    assert!(({ (*m2.borrow()).mark } == 10));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
