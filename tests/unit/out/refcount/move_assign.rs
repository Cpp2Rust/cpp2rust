extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<MoveOnly>) -> LvalueRef<MoveOnly> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        if (this == (o)) {
            return LvalueRef::bind((this).clone());
        }
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return LvalueRef::bind((this).clone());
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct ConstMoveAssign {
    #[offset(0)]
    pub mark: i32,
}
impl ConstMoveAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        o: RvalueRef<ConstMoveAssign>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        o: RvalueRef<Const<ConstMoveAssign>>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
        return LvalueRef::bind((this).clone());
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        { ConstMoveAssign { mark: 0 } }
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
    {
        temporary!(__tmp_0: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0, MoveOnly::constructor_1(__tmp_0.as_pointer(), 3));
            assign!(b = RvalueRef(__tmp_0))
        })
    };
    assign!(c = RvalueRef(*(assign!(a = RvalueRef(b))).as_pointer()));
    assert!(
        ((({ (*b.borrow()).v } == 0) && ({ (*a.borrow()).v } == 0)) && ({ (*c.borrow()).v } == 3))
    );
    {
        temporary!(__tmp_1: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_1, MoveOnly::constructor_1(__tmp_1.as_pointer(), 5));
            assign!(a = RvalueRef(__tmp_1))
        })
    };
    assert!(({ (*a.borrow()).v } == 5));
    {
        temporary!(__tmp_2: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2, ({ make_0(__tmp_2.as_pointer(), 6,) }));
            assign!(a = RvalueRef(__tmp_2))
        })
    };
    assert!(({ (*a.borrow()).v } == 6));
    assign!(a = RvalueRef(a));
    assert!(({ (*a.borrow()).v } == 6));
    object!(vec_, (CxxVector<MoveOnly>), |vec_| Constructor::construct(
        (vec_.clone()),
        ()
    ));
    {
        temporary!(__tmp_3: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (vec_.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_3, MoveOnly::constructor_1(__tmp_3.as_pointer(), 7))).bind_rvalue(),
        )
    };
    object!(d, MoveOnly::constructor_1(8));
    assign!(*CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)) = RvalueRef(d));
    assert!(
        (CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.v) == 8)
    );
    assert!(({ (*d.borrow()).v } == 0));
    let m: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::default()));
    let m1: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::default()));
    let m2: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::default()));
    let cm: Value<ConstMoveAssign> = Rc::new(RefCell::new(<ConstMoveAssign>::default()));
    ConstMoveAssign::operator_assign_2(
        LvalueRef::bind(m1.as_pointer()),
        RvalueRef::bind(m.as_pointer()),
    );
    ConstMoveAssign::operator_assign_3(
        LvalueRef::bind(m2.as_pointer()),
        RvalueRef::bind(cm.as_pointer()),
    );
    assert!(({ (*m1.borrow()).mark } == 1));
    assert!(({ (*m2.borrow()).mark } == 10));
    return 0;
}
impl IsNothrowMoveConstructible for MoveOnly {
    type Type = FalseType;
}
impl IsCopyConstructible for MoveOnly {
    type Type = FalseType;
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        MoveOnly::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
