extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn unused_param_0(mut x: i32) {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct NonTrivial {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
}
impl NonTrivial {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<NonTrivial>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0, data)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, data)), ());
    }
}
pub fn unused_ref_param_1(x: LvalueRef<Const<NonTrivial>>) {
    let x = x.as_pointer();
}
pub fn unused_ptr_param_2(mut p: Ptr<NonTrivial>) {}
thread_local!(
    pub static side_effect_counter_3: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn bump_and_return_4() -> i32 {
    (*side_effect_counter_3.with(Value::clone).borrow_mut()).prefix_inc();
    return side_effect_counter_3.with(|rc| *rc.borrow());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Holder {
    #[offset(0)]
    pub field: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct NonCopyable {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Option<Value<i32>>,
}
impl NonCopyable {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<NonCopyable>) {
        let _a0 = _a0.as_pointer();
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(None);
    }
}
pub fn unused_noncopyable_param_5(x: LvalueRef<Const<NonCopyable>>) {
    let x = x.as_pointer();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ unused_param_0(42) });
    let mut y: i32 = 5;
    let mut z: i32 = {
        7
    };
    assert!((z == 7));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    let mut w: i32 = {
        {
            (*counter.borrow_mut()) = 3
        };
        (*counter.borrow())
    };
    assert!((w == 3));
    assert!(({ ((*counter.borrow()) == 3) }));
    &({ bump_and_return_4() });
    assert!((side_effect_counter_3.with(|rc| *rc.borrow()) == 1));
    let mut v: i32 = {
        &({ bump_and_return_4() });
        99
    };
    assert!((side_effect_counter_3.with(|rc| *rc.borrow()) == 2));
    assert!((v == 99));
    ();
    ();
    let mut err: i32 = 0;
    (&(err = 42));
    assert!((err == 42));
    let mut chosen: i32 = {
        &(err = 7);
        123
    };
    assert!((err == 7));
    assert!((chosen == 123));
    assert!((side_effect_counter_3.with(|rc| *rc.borrow()) == 2));
    assert!((side_effect_counter_3.with(|rc| *rc.borrow()) == 2));
    assert!((side_effect_counter_3.with(|rc| *rc.borrow()) == 2));
    let storage: Value<i32> = Rc::new(RefCell::new(11));
    let mut p: Ptr<i32> = (storage.as_pointer());
    let mut arr: [i32; 3] = [1, 2, 3];
    let h: Value<Holder> = Rc::new(RefCell::new(Holder { field: 17 }));
    let mut hp: Ptr<Holder> = (h.as_pointer());
    object!(nt, NonTrivial::constructor_1());
    ({ unused_ref_param_1(LvalueRef::bind(nt.as_pointer())) });
    ({ unused_ptr_param_2((nt.as_pointer())) });
    let g: Value<NonCopyable> = Rc::new(RefCell::new(NonCopyable {
        value: Some(Rc::new(RefCell::new(9))),
    }));
    let _dtor_g = std::mem::DropGuard::new(g.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ();
    ({ unused_noncopyable_param_5(LvalueRef::bind(g.as_pointer())) });
    assert!(
        ((({ (*g.borrow()).value.clone() })
            .as_pointer()
            .bind_lvalue()
            .read())
            == 9)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = side_effect_counter_3.with(|_| ());
}
