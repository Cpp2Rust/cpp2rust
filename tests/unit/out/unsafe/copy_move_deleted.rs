#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct NoCopy {
    pub v: i32,
}
impl NoCopy {
    pub unsafe fn constructor_1(self: *mut Self, mut v: i32) {
        (&raw mut (*self).v).write(v);
    }
    pub unsafe fn constructor_3(self: *mut Self, o: RvalueRef<NoCopy>) {
        let o = (o.as_ptr() as *mut NoCopy);
        (&raw mut (*self).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for NoCopy {
    unsafe fn move_assign(self: LvalueRef<Self>, o: RvalueRef<NoCopy>) -> LvalueRef<NoCopy> {
        let this = (self.as_ptr() as *mut NoCopy);
        let o = (o.as_ptr() as *mut NoCopy);
        (*this).v = (*o).v;
        (*o).v = 0;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct PrivateCopy {
    pub v: i32,
}
impl PrivateCopy {
    pub unsafe fn constructor_2(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(self: *mut Self, o: RvalueRef<PrivateCopy>) {
        let o = (o.as_ptr() as *mut PrivateCopy);
        (&raw mut (*self).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for PrivateCopy {
    unsafe fn move_assign(
        self: LvalueRef<Self>,
        o: RvalueRef<PrivateCopy>,
    ) -> LvalueRef<PrivateCopy> {
        let this = (self.as_ptr() as *mut PrivateCopy);
        let o = (o.as_ptr() as *mut PrivateCopy);
        (*this).v = (*o).v;
        (*o).v = 0;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        unsafe { PrivateCopy { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Immovable {
    pub v: i32,
}
impl Immovable {
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
}
impl Default for Immovable {
    fn default() -> Self {
        unsafe { Immovable { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Container {
    pub inner: NoCopy,
    pub tag: i32,
}
impl Container {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Container>) {
        let _a0 = (_a0.as_ptr() as *mut Container);
        NoCopy::constructor_3(&raw mut (*self).inner, RvalueRef::bind(&mut (*_a0).inner));
        (&raw mut (*self).tag).write((*_a0).tag);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct VecHolder {
    pub items: CxxVector<NoCopy>,
}
impl VecHolder {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<VecHolder>) {
        let _a0 = (_a0.as_ptr() as *mut VecHolder);
        Constructor::construct(
            (&raw mut (*self).items),
            ((&mut (*_a0).items).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).items), ());
    }
}
pub unsafe fn bump_0(mut p: *mut NoCopy) {
    (*p).v.postfix_inc();
}
pub unsafe fn bump_ref_1(r: LvalueRef<Immovable>) {
    let r = (r.as_ptr() as *mut Immovable);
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
    assert!((((b.v) == (1)) && ((a.v) == (0))));
    assign!(a = RvalueRef(b));
    assert!((((a.v) == (1)) && ((b.v) == (0))));
    bump_0((&mut a as *mut NoCopy));
    assert!(((a.v) == (2)));
    let mut p: PrivateCopy = <PrivateCopy>::default();
    p.v = 3;
    object!(q, PrivateCopy::constructor_3(RvalueRef::bind(&mut p)));
    assert!((((q.v) == (3)) && ((p.v) == (0))));
    assign!(p = RvalueRef(q));
    assert!((((p.v) == (3)) && ((q.v) == (0))));
    let mut im: Immovable = <Immovable>::default();
    im.v = 4;
    bump_ref_1(LvalueRef::bind(&mut im));
    let mut pim: *mut Immovable = (&mut im as *mut Immovable);
    assert!((((*pim).v) == (5)));
    object!(c, (Container), |c| {
        NoCopy::constructor_1(&raw mut (*c).inner, 6);
        (&raw mut (*c).tag).write(7);
    });
    object!(d, Container::constructor_3(RvalueRef::bind(&mut c)));
    assert!(((((d.inner.v) == (6)) && ((d.tag) == (7))) && ((c.inner.v) == (0))));
    object!(h, VecHolder::constructor_1());
    object!(h2, VecHolder::constructor_3(RvalueRef::bind(&mut h)));
    assert!(((CxxVector::size((&mut h2.items).bind_lvalue_const())) == (0_usize)));
    return 0;
}
impl CopyAssignable for PrivateCopy {
    unsafe fn copy_assign(self: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
