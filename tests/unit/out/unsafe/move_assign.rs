#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Swappable, Constructors,
)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<MoveOnly >)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<MoveOnly>) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for MoveOnly {
    unsafe fn move_assign(
        this: LvalueRef<MoveOnly>,
        o: RvalueRef<MoveOnly>,
    ) -> LvalueRef<MoveOnly> {
        let this = (this.as_ptr() as *mut MoveOnly);
        let o = (o.as_ptr() as *mut MoveOnly);
        if ((this) == (o)) {
            return LvalueRef::bind(&mut (*this));
        }
        (*this).v = (*o).v;
        (*o).v = 0;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Constructors)]
#[constructor(constructor_1)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<ConstMoveAssign>,
        o: RvalueRef<ConstMoveAssign>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = (this.as_ptr() as *mut ConstMoveAssign);
        let o = (o.as_ptr() as *mut ConstMoveAssign);
        (*this).mark = (((*o).mark) + (1));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<ConstMoveAssign>,
        o: RvalueRef<Const<ConstMoveAssign>>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = (this.as_ptr() as *mut ConstMoveAssign);
        let o = (o.as_ptr() as *const ConstMoveAssign);
        (*this).mark = (((*o).mark) + (10));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe { ConstMoveAssign { mark: 0 } }
    }
}
pub unsafe fn make_0(__return: *mut MoveOnly, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return, RvalueRef::bind(&mut m));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_1(2));
    object!(c, MoveOnly::constructor_1(3));
    ((assign!(a = RvalueRef(b))).as_ptr() as *mut MoveOnly);
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    {
        temporary!(__tmp_0: MoveOnly = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_0, MoveOnly::constructor_1(&raw mut __tmp_0, 3));
            assign!(b = RvalueRef(__tmp_0))
        })
        .as_ptr() as *mut MoveOnly)
    };
    ((assign!(c = RvalueRef((*((assign!(a = RvalueRef(b))).as_ptr() as *mut MoveOnly))))).as_ptr()
        as *mut MoveOnly);
    assert!((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3)));
    {
        temporary!(__tmp_1: MoveOnly = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_1, MoveOnly::constructor_1(&raw mut __tmp_1, 5));
            assign!(a = RvalueRef(__tmp_1))
        })
        .as_ptr() as *mut MoveOnly)
    };
    assert!(((a.v) == (5)));
    {
        temporary!(__tmp_2: MoveOnly = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_2, make_0(&raw mut __tmp_2, 6,));
            assign!(a = RvalueRef(__tmp_2))
        })
        .as_ptr() as *mut MoveOnly)
    };
    assert!(((a.v) == (6)));
    (({
        let _o: *mut MoveOnly = &mut a;
        assign!(a = RvalueRef(*_o))
    })
    .as_ptr() as *mut MoveOnly);
    assert!(((a.v) == (6)));
    object!(vec_, (CxxVector<MoveOnly>), |vec_| {
        DefaultConstructible::default_constructor((vec_))
    });
    {
        temporary!(__tmp_3: MoveOnly = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut vec_).bind_lvalue(),
            (temporary!(__tmp_3, MoveOnly::constructor_1(&raw mut __tmp_3, 7))).bind_rvalue(),
        )
    };
    object!(d, MoveOnly::constructor_1(8));
    ((assign!((*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)) = RvalueRef(d))).as_ptr()
        as *mut MoveOnly);
    assert!((((*CxxVector::element((&mut vec_).bind_lvalue(), 0_usize)).v) == (8)));
    assert!(((d.v) == (0)));
    let mut m: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m1: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m2: ConstMoveAssign = <ConstMoveAssign>::default();
    let cm: ConstMoveAssign = <ConstMoveAssign>::default();
    ((ConstMoveAssign::operator_assign_2(LvalueRef::bind(&raw mut m1), RvalueRef::bind(&mut m)))
        .as_ptr() as *mut ConstMoveAssign);
    ((ConstMoveAssign::operator_assign_3(LvalueRef::bind(&raw mut m2), RvalueRef::bind(&cm)))
        .as_ptr() as *mut ConstMoveAssign);
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
