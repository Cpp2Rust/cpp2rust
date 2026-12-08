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
#[derive(CppRecord, DefaultInitializable, Swappable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<NoCopy >)]
pub struct NoCopy {
    pub v: i32,
}
impl NoCopy {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<NoCopy>) {
        let o = (o.as_ptr() as *mut NoCopy);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for NoCopy {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<NoCopy>) -> *mut NoCopy {
        let o = (o.as_ptr() as *mut NoCopy);
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
    }
}
impl IsNothrowMoveConstructible for NoCopy {
    type Type = FalseType;
}
impl IsCopyConstructible for NoCopy {
    type Type = FalseType;
}
#[repr(C)]
#[derive(CppRecord, Destructible, Swappable, Constructors)]
#[constructor(constructor_2)]
#[constructor(constructor_3, RvalueRef<PrivateCopy >)]
pub struct PrivateCopy {
    pub v: i32,
}
impl PrivateCopy {
    pub unsafe fn constructor_2(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<PrivateCopy>) {
        let o = (o.as_ptr() as *mut PrivateCopy);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for PrivateCopy {
    unsafe fn move_assign(this: *mut Self, o: RvalueRef<PrivateCopy>) -> *mut PrivateCopy {
        let o = (o.as_ptr() as *mut PrivateCopy);
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        unsafe { PrivateCopy { v: 0 } }
    }
}
impl IsNothrowMoveConstructible for PrivateCopy {
    type Type = FalseType;
}
impl IsCopyConstructible for PrivateCopy {
    type Type = FalseType;
}
#[repr(C)]
#[derive(CppRecord, Destructible, Constructors)]
#[constructor(constructor_1)]
pub struct Immovable {
    pub v: i32,
}
impl Immovable {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Immovable {
    fn default() -> Self {
        unsafe { Immovable { v: 0 } }
    }
}
impl IsNothrowMoveConstructible for Immovable {
    type Type = FalseType;
}
impl IsCopyConstructible for Immovable {
    type Type = FalseType;
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
pub struct Container {
    pub inner: NoCopy,
    pub tag: i32,
}
impl Container {}
impl IsNothrowMoveConstructible for Container {
    type Type = FalseType;
}
impl IsCopyConstructible for Container {
    type Type = FalseType;
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct VecHolder {
    pub items: CxxVector<NoCopy>,
}
impl VecHolder {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).items));
    }
}
impl IsNothrowMoveConstructible for VecHolder {
    type Type = TrueType;
}
impl IsCopyConstructible for VecHolder {
    type Type = FalseType;
}
pub unsafe fn bump_0(mut p: *mut NoCopy) {
    (*p).v.postfix_inc();
}
pub unsafe fn bump_ref_1(r: *mut Immovable) {
    (*r).v.postfix_inc();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, NoCopy::constructor_1(1));
    object!(b, NoCopy::constructor_3(RvalueRef::bind(&mut a)));
    assert!(((b.v) == (1)) && ((a.v) == (0)));
    assign!(a = RvalueRef(b));
    assert!(((a.v) == (1)) && ((b.v) == (0)));
    bump_0((&mut a as *mut NoCopy));
    assert!(((a.v) == (2)));
    let mut p: PrivateCopy = <PrivateCopy>::default();
    p.v = 3;
    object!(q, PrivateCopy::constructor_3(RvalueRef::bind(&mut p)));
    assert!(((q.v) == (3)) && ((p.v) == (0)));
    assign!(p = RvalueRef(q));
    assert!(((p.v) == (3)) && ((q.v) == (0)));
    let mut im: Immovable = <Immovable>::default();
    im.v = 4;
    bump_ref_1(&mut im);
    let mut pim: *mut Immovable = (&mut im as *mut Immovable);
    assert!((((*pim).v) == (5)));
    object!(c, Container, |c| {
        NoCopy::constructor_1(&raw mut (*c).inner, 6);
        (&raw mut (*c).tag).write(7);
    });
    object!(d, Container, |d| {
        <Container as MoveConstructible>::move_constructor(d, RvalueRef::bind(&mut c))
    });
    assert!((((d.inner.v) == (6)) && ((d.tag) == (7))) && ((c.inner.v) == (0)));
    object!(h, VecHolder::constructor_1());
    object!(h2, VecHolder, |h2| {
        <VecHolder as MoveConstructible>::move_constructor(h2, RvalueRef::bind(&mut h))
    });
    assert!(((CxxVector::size((&mut h2.items).bind_lvalue_const())) == (0_usize)));
    return 0;
}
impl CopyAssignable for PrivateCopy {
    unsafe fn copy_assign(this: *mut Self, _: LvalueRef<Const<Self>>) -> *mut Self {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for PrivateCopy {
    unsafe fn constructor(this: *mut Self, _: (LvalueRef<Const<Self>>,)) {
        unreachable!("PrivateCopy::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
