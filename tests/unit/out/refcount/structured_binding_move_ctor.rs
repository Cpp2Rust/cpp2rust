extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, DefaultInitializable, Conversions)]
#[conversions(copy, move)]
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub xs: CxxVector<i32, CxxStdAllocator<i32>>,
    #[offset(24)]
    #[byte_size(24)]
    pub ys: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl Holder {
    pub fn extract(this: Ptr<Self>, __return: Ptr<Holder>) {
        __return .write ( Holder { xs : {object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| MoveConstructible::move_constructor( __this, (field_ptr!(this , xs) ).bind::<RvalueRef<CxxVector<i32 , CxxStdAllocator<i32 > >>>() )); move_constructed(&__v.as_pointer())} , ys : {object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| MoveConstructible::move_constructor( __this, (field_ptr!(this , ys) ).bind::<RvalueRef<CxxVector<i32 , CxxStdAllocator<i32 > >>>() )); move_constructed(&__v.as_pointer())} , } ) ;
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        {
            Holder {
                xs: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
                ys: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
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
    let h: Value<Holder> = Rc::new(RefCell::new(Holder {
        xs: {
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        },
        ys: {
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 4 , 5 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        },
    }));
    object!(__decomp_3, Holder, |__decomp_3| ({
        Holder::extract(h.as_pointer(), Ptr::clone(&__decomp_3.clone()))
    }));
    assert!(
        (CxxVector::size(
            (field_ptr!(__decomp_3.as_pointer(), xs))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    assert!(
        (CxxVector::size(
            (field_ptr!(__decomp_3.as_pointer(), ys))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 2_usize)
    );
    assert!(
        ((CxxVector::element(
            (field_ptr!(__decomp_3.as_pointer(), xs))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize
        )
        .read())
            == 3)
    );
    assert!(
        ((CxxVector::element(
            (field_ptr!(__decomp_3.as_pointer(), ys))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 4)
    );
    assert!(CxxVector::empty(
        (field_ptr!(h.as_pointer(), xs))
            .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
    ));
    assert!(CxxVector::empty(
        (field_ptr!(h.as_pointer(), ys))
            .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
    ));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
