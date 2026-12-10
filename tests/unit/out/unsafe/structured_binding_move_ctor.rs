#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut copies_0))
        });
        __static
    }
});
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut moves_1))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_1, i32, i32)]
#[constructor(constructor_2, LvalueRef<Const<Movable >>)]
#[constructor(constructor_3, RvalueRef<Movable >)]
pub struct Movable {
    pub x: i32,
    pub y: i32,
}
impl Movable {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Movable>>) {
        let other = (other.as_ptr() as *const Movable);
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<Movable>) {
        let other = (other.as_ptr() as *mut Movable);
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*other).x = 0;
        (*other).y = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Holder {
    pub xs: CxxVector<i32>,
    pub ys: CxxVector<i32>,
}
impl Holder {
    pub unsafe fn extract(this: *mut Self, __return: *mut Holder) {
        {
            MoveConstructible::move_constructor(
                (&raw mut (*__return).xs),
                (&mut (*this).xs).bind_rvalue(),
            );
            MoveConstructible::move_constructor(
                (&raw mut (*__return).ys),
                (&mut (*this).ys).bind_rvalue(),
            );
        };
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).xs));
        DefaultConstructible::default_constructor((&raw mut (*this).ys));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, Movable::constructor_1(3, 4));
    object!(__decomp_2, Movable::constructor_3(RvalueRef::bind(&mut m)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0)));
    assert!(((__decomp_2.x) == (3)));
    assert!(((__decomp_2.y) == (4)));
    assert!(((m.x) == (0)));
    assert!(((m.y) == (0)));
    object!(h, Holder, |h| {
        temporary!(__tmp_1: [ i32 ; 3] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        temporary!(__tmp_3: [ i32 ; 2] );
        temporary!(__tmp_2: CxxInitializerList<i32> );
        {
            Constructor::constructor(
                (&raw mut (*h).xs),
                (({
                    temporary!(
                        __tmp_0 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_1 = [1, 2, 3,]);
                                &mut __tmp_1
                            } as *const i32),
                            3
                        )
                    );
                    &mut __tmp_0
                })
                .bind_parameter_object(),),
            );
            Constructor::constructor(
                (&raw mut (*h).ys),
                (({
                    temporary!(
                        __tmp_2 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_3 = [4, 5,]);
                                &mut __tmp_3
                            } as *const i32),
                            2
                        )
                    );
                    &mut __tmp_2
                })
                .bind_parameter_object(),),
            );
        }
    });
    object!(__decomp_3, Holder, |__decomp_3| Holder::extract(
        &raw mut h, __decomp_3,
    ));
    assert!(((CxxVector::size((&mut (*&mut __decomp_3).xs).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxVector::size((&mut (*&mut __decomp_3).ys).bind_lvalue_const())) == (2_usize)));
    assert!(((*CxxVector::element((&mut (*&mut __decomp_3).xs).bind_lvalue(), 2_usize)) == (3)));
    assert!(((*CxxVector::element((&mut (*&mut __decomp_3).ys).bind_lvalue(), 0_usize)) == (4)));
    assert!(CxxVector::empty((&mut (*&mut h).xs).bind_lvalue_const()));
    assert!(CxxVector::empty((&mut (*&mut h).ys).bind_lvalue_const()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
