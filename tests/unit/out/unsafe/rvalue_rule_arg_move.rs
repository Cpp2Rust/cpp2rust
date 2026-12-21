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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Elem {
    pub v: i32,
}
impl Elem {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Elem>>) {
        let o = (o.as_ptr() as *const Elem);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Elem>) {
        let o = (o.as_ptr() as *mut Elem);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Elem>), |v| Constructor::construct((v), ()));
    CxxVector::reserve((&mut v).bind_lvalue(), (4_usize));
    object!(a, Elem::constructor_1(1));
    object!(b, Elem::constructor_1(2));
    {
        temporary!(__tmp_1: RandomAccessIterator<Elem> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<Elem> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Elem> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_rvalue(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    Constructor::construct(
                        (&raw mut __tmp_0),
                        ((temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(CxxVector::end((&mut v).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut a).bind_rvalue(),
            ));
        }
    };
    {
        temporary!(__tmp_3: RandomAccessIterator<Elem> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<Elem> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Elem> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (&raw mut __tmp_2),
                        ((temporary!(
                            __tmp_3,
                            (&raw mut __tmp_3).write(CxxVector::end((&mut v).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut b).bind_lvalue_const(),
            ));
        }
    };
    let mut ok: bool = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)))
        && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut Elem))
            .v)
            == (1)))
        && (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr() as *mut Elem)).v)
            == (2));
    let mut pa: *mut Elem = (&mut a as *mut Elem);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)),
        ((*pa).v),
    );
    return if ok { 0 } else { 1 };
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Elem::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Elem {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Elem::constructor_2(__return, LvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
