#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Elem {
    pub v: i32,
}
impl Elem {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Elem>>) {
        let other = (other.as_ptr() as *const Elem);
        (&raw mut (*this).v).write((((*other).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<Elem>) {
        let other = (other.as_ptr() as *mut Elem);
        (&raw mut (*this).v).write((((*other).v) + (1000)));
        (*other).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Two {
    pub a: Elem,
    pub b: Elem,
}
impl Two {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Two>>) {
        let _a0 = (_a0.as_ptr() as *const Two);
        Elem::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        Elem::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Two>) {
        let _a0 = (_a0.as_ptr() as *mut Two);
        Elem::constructor_3(&raw mut (*this).a, RvalueRef::bind(&mut (*_a0).a));
        Elem::constructor_3(&raw mut (*this).b, RvalueRef::bind(&mut (*_a0).b));
    }
}
pub unsafe fn make_two_2(__return: *mut Two) {
    {
        Elem::constructor_1(&raw mut (*__return).a, 1);
        Elem::constructor_1(&raw mut (*__return).b, 2);
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(t, (Two), |t| {
        Elem::constructor_1(&raw mut (*t).a, 1);
        Elem::constructor_1(&raw mut (*t).b, 2);
    });
    let mut base_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut base_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    object!(__decomp_3, Two::constructor_2(LvalueRef::bind(&t)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (base_moves)));
    assert!(((__decomp_3.a.v) == (101)));
    assert!(((__decomp_3.b.v) == (102)));
    let __decomp_4: *mut Two = &mut t;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((base_copies) + (2))));
    assert!((((*__decomp_4).a.v) == (1)));
    (*__decomp_4).a.v = 50;
    assert!(((t.a.v) == (50)));
    object!(__decomp_5, Two::constructor_3(RvalueRef::bind(&mut t)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == ((base_moves) + (2))));
    assert!(((__decomp_5.a.v) == (1050)));
    assert!(((__decomp_5.b.v) == (1002)));
    assert!(((t.a.v) == (-1_i32)));
    let mut before_copies: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    let mut before_moves: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1));
    object!(__decomp_6, (Two), |__decomp_6| make_two_2(__decomp_6,));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (before_copies)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (before_moves)));
    assert!(((__decomp_6.a.v) == (1)));
    let mut p: (Elem, Elem) = {
        temporary!(__tmp_0: Elem = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Elem = ZeroInitialization::zero_init());
        (
            ({
                let mut __v: Elem = ZeroInitialization::zero_init();
                Elem::constructor_3(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(
                        __tmp_0,
                        Elem::constructor_1(&raw mut __tmp_0, 7)
                    )),
                );
                __v
            }),
            ({
                let mut __v: Elem = ZeroInitialization::zero_init();
                Elem::constructor_3(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(
                        __tmp_1,
                        Elem::constructor_1(&raw mut __tmp_1, 8)
                    )),
                );
                __v
            }),
        )
    };
    before_copies = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    object!(__decomp_7, ((Elem, Elem)), |__decomp_7| {
        Constructor::construct(
            &raw mut (*(__decomp_7)).0,
            ((&raw const (*(&mut p).bind_lvalue_const().as_const_ptr()).0).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*(__decomp_7)).1,
            ((&raw const (*(&mut p).bind_lvalue_const().as_const_ptr()).1).bind_lvalue_const(),),
        );
    });
    let x: *mut Elem = (((__decomp_7).get_mut::<0>().bind_rvalue()).as_ptr() as *mut Elem);
    let y: *mut Elem = (((__decomp_7).get_mut::<1>().bind_rvalue()).as_ptr() as *mut Elem);
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before_copies) + (2)))
    );
    assert!((( ( ( * x ) . v ) == ( ( ( ( * (((&raw const (*((& mut p  as *const (Elem, Elem)))).0).bind_lvalue_const()).as_ptr() as *mut Elem ) ) . v ) + ( 100 ) ) ) ) ));
    assert!((( ( ( * y ) . v ) == ( ( ( ( * (((&raw const (*((& mut p  as *const (Elem, Elem)))).1).bind_lvalue_const()).as_ptr() as *mut Elem ) ) . v ) + ( 100 ) ) ) ) ));
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Elem {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Elem::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Elem::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
