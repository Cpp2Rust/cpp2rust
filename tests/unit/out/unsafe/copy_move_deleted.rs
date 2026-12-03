extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, SwappableUnsafe, Default,
)]
pub struct NoCopy {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for NoCopy {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<NoCopy> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for NoCopy {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <NoCopy as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<NoCopy> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for NoCopy {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <NoCopy as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<NoCopy> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for NoCopy {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<NoCopy>,)) {
        let o = (o.as_ptr() as *mut NoCopy);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for NoCopy {}
impl ConvertibleToUnsafe<NoCopy> for RvalueRefUnsafe<NoCopy> {}
impl MoveAssignableUnsafe for NoCopy {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<NoCopy>) -> *mut NoCopy {
        let o = (o.as_ptr() as *mut NoCopy);
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct PrivateCopy {
    pub v: i32,
}
impl ConstructibleFromUnsafe<()> for PrivateCopy {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).v).write(0);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for PrivateCopy {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<PrivateCopy>,)) {
        let o = (o.as_ptr() as *mut PrivateCopy);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for PrivateCopy {}
impl ConvertibleToUnsafe<PrivateCopy> for RvalueRefUnsafe<PrivateCopy> {}
impl MoveAssignableUnsafe for PrivateCopy {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<PrivateCopy>) -> *mut PrivateCopy {
        let o = (o.as_ptr() as *mut PrivateCopy);
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PrivateCopy = <PrivateCopy>::zero_init();
                <PrivateCopy as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct Immovable {
    pub v: i32,
}
impl ConstructibleFromUnsafe<()> for Immovable {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).v).write(0);
    }
}
impl Default for Immovable {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Immovable = <Immovable>::zero_init();
                <Immovable as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct Container {
    pub inner: NoCopy,
    pub tag: i32,
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct VecHolder {
    pub items: Vec<NoCopy>,
}
impl ConstructibleFromUnsafe<()> for VecHolder {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).items).write(Vec::new());
    }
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
    object_unsafe!(a, NoCopy, (i32,), (1,));
    object_unsafe!(b, NoCopy, RvalueRefUnsafe::bind(&mut a));
    assert!(((b.v) == (1)) && ((a.v) == (0)));
    assign_unsafe!(a = RvalueRefUnsafe(b));
    assert!(((a.v) == (1)) && ((b.v) == (0)));
    (unsafe { bump_0((&mut a as *mut NoCopy)) });
    assert!(((a.v) == (2)));
    object_unsafe!(p, PrivateCopy);
    p.v = 3;
    object_unsafe!(q, PrivateCopy, RvalueRefUnsafe::bind(&mut p));
    assert!(((q.v) == (3)) && ((p.v) == (0)));
    assign_unsafe!(p = RvalueRefUnsafe(q));
    assert!(((p.v) == (3)) && ((q.v) == (0)));
    object_unsafe!(im, Immovable);
    im.v = 4;
    (unsafe { bump_ref_1(&mut im) });
    let mut pim: *mut Immovable = (&mut im as *mut Immovable);
    assert!((((*pim).v) == (5)));
    let mut c: Container = Container {
        inner: {
            let mut __v: NoCopy = <NoCopy>::zero_init();
            <NoCopy as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (6,));
            __v
        },
        tag: 7,
    };
    object_unsafe!(d, Container, RvalueRefUnsafe::bind(&mut c));
    assert!((((d.inner.v) == (6)) && ((d.tag) == (7))) && ((c.inner.v) == (0)));
    object_unsafe!(h, VecHolder);
    object_unsafe!(h2, VecHolder, RvalueRefUnsafe::bind(&mut h));
    assert!(((h2.items.len()) == (0_usize)));
    return 0;
}
impl CopyAssignableUnsafe for PrivateCopy {
    unsafe fn copy_assign(this: *mut Self, _: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for PrivateCopy {
    unsafe fn constructor(this: *mut Self, _: (LvalueRefUnsafe<Const<Self>>,)) {
        unreachable!("PrivateCopy::copy_constructor is never defined")
    }
}
impl CopyConstructibleUnsafe for PrivateCopy {}
pub unsafe fn __cpp2rust_init_globals() {}
