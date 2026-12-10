extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = {
        let __static = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(copies_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static moves_1: Value<i32> = {
        let __static = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(moves_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits, CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32, i32)]
#[constructor(constructor_2, LvalueRef<Const<Movable >>)]
#[constructor(constructor_3, RvalueRef<Movable >)]
#[byte_size(8)]
pub struct Movable {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Movable {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Movable>>) {
        let other = other.as_pointer();
        field!(this, x).write(other.with(|__s| __s.x));
        field!(this, y).write(other.with(|__s| __s.y));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<Movable>) {
        let other = other.as_pointer();
        field!(this, x).write(other.with(|__s| __s.x));
        field!(this, y).write(other.with(|__s| __s.y));
        field!(other, x).write(0);
        field!(other, y).write(0);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub xs: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub ys: CxxVector<i32>,
}
impl Holder {
    pub fn extract(this: Ptr<Self>, __return: Ptr<Holder>) {
        {
            MoveConstructible::move_constructor(
                (field_ptr!(__return.clone(), xs)),
                (field_ptr!(this, xs)).bind_rvalue(),
            );
            MoveConstructible::move_constructor(
                (field_ptr!(__return.clone(), ys)),
                (field_ptr!(this, ys)).bind_rvalue(),
            );
        };
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, xs)));
        DefaultConstructible::default_constructor((field_ptr!(this, ys)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, Movable::constructor_1(3, 4));
    object!(
        __decomp_2,
        Movable::constructor_3(RvalueRef::bind(m.as_pointer()))
    );
    assert!((moves_1.with(|rc| *rc.borrow()) == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    assert!(({ (*__decomp_2.borrow()).x } == 3));
    assert!(({ (*__decomp_2.borrow()).y } == 4));
    assert!(({ (*m.borrow()).x } == 0));
    assert!(({ (*m.borrow()).y } == 0));
    object!(h, Holder, |h| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_3: Value<Box<[ i32 ]> > );
        temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
        {
            Constructor::constructor(
                (field_ptr!(h.clone(), xs)),
                (({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                                __tmp_1.decay()
                            },
                            3
                        )))
                    );
                    __tmp_0.as_pointer()
                })
                .bind_parameter_object(),),
            );
            Constructor::constructor(
                (field_ptr!(h.clone(), ys)),
                (({
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(__tmp_3 = Rc::new(RefCell::new(Box::new([4, 5,]))));
                                __tmp_3.decay()
                            },
                            2
                        )))
                    );
                    __tmp_2.as_pointer()
                })
                .bind_parameter_object(),),
            );
        }
    });
    object!(__decomp_3, Holder, |__decomp_3| ({
        Holder::extract(h.as_pointer(), __decomp_3.clone())
    }));
    assert!(
        (CxxVector::size((field_ptr!(__decomp_3.as_pointer(), xs)).bind_lvalue_const()) == 3_usize)
    );
    assert!(
        (CxxVector::size((field_ptr!(__decomp_3.as_pointer(), ys)).bind_lvalue_const()) == 2_usize)
    );
    assert!(
        ((CxxVector::element(
            (field_ptr!(__decomp_3.as_pointer(), xs)).bind_lvalue(),
            2_usize
        )
        .read())
            == 3)
    );
    assert!(
        ((CxxVector::element(
            (field_ptr!(__decomp_3.as_pointer(), ys)).bind_lvalue(),
            0_usize
        )
        .read())
            == 4)
    );
    assert!(CxxVector::empty(
        (field_ptr!(h.as_pointer(), xs)).bind_lvalue_const()
    ));
    assert!(CxxVector::empty(
        (field_ptr!(h.as_pointer(), ys)).bind_lvalue_const()
    ));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
