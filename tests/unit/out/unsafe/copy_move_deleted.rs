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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    SwappableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRefUnsafe<NoCopy >)]
pub struct NoCopy {
    pub v: i32,
}
impl NoCopy {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<NoCopy>) {
        let o = (o.as_ptr() as *mut NoCopy);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignableUnsafe for NoCopy {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<NoCopy>) -> *mut NoCopy {
        let o = (o.as_ptr() as *mut NoCopy);
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe, ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_2)]
#[constructor(constructor_3, RvalueRefUnsafe<PrivateCopy >)]
pub struct PrivateCopy {
    pub v: i32,
}
impl PrivateCopy {
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).v).write(0);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRefUnsafe<PrivateCopy>) {
        let o = (o.as_ptr() as *mut PrivateCopy);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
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
                let mut __v: PrivateCopy = ZeroInitializationUnsafe::zero_init();
                PrivateCopy::constructor_2(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, ConversionsUnsafe)]
#[constructor(constructor_1)]
pub struct Immovable {
    pub v: i32,
}
impl Immovable {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(0);
    }
}
impl Default for Immovable {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Immovable = ZeroInitializationUnsafe::zero_init();
                Immovable::constructor_1(&raw mut __v);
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
#[derive(ConversionsUnsafe)]
#[conversions(move)]
pub struct Container {
    pub inner: NoCopy,
    pub tag: i32,
}
impl Container {}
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
#[derive(ConversionsUnsafe)]
#[conversions(move)]
#[constructor(constructor_1)]
pub struct VecHolder {
    pub items: Vec<NoCopy>,
}
impl VecHolder {
    pub unsafe fn constructor_1(this: *mut Self) {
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
    object_unsafe!(a, NoCopy::constructor_1(1));
    object_unsafe!(b, NoCopy::constructor_3(RvalueRefUnsafe::bind(&mut a)));
    assert!(((b.v) == (1)) && ((a.v) == (0)));
    assign_unsafe!(a = RvalueRefUnsafe(b));
    assert!(((a.v) == (1)) && ((b.v) == (0)));
    (unsafe { bump_0((&mut a as *mut NoCopy)) });
    assert!(((a.v) == (2)));
    object_unsafe!(p, PrivateCopy::constructor_2());
    p.v = 3;
    object_unsafe!(q, PrivateCopy::constructor_3(RvalueRefUnsafe::bind(&mut p)));
    assert!(((q.v) == (3)) && ((p.v) == (0)));
    assign_unsafe!(p = RvalueRefUnsafe(q));
    assert!(((p.v) == (3)) && ((q.v) == (0)));
    object_unsafe!(im, Immovable::constructor_1());
    im.v = 4;
    (unsafe { bump_ref_1(&mut im) });
    let mut pim: *mut Immovable = (&mut im as *mut Immovable);
    assert!((((*pim).v) == (5)));
    let mut c: Container = Container {
        inner: {
            let mut __v: NoCopy = ZeroInitializationUnsafe::zero_init();
            NoCopy::constructor_1(&raw mut __v, 6);
            __v
        },
        tag: 7,
    };
    object_unsafe!(d, Container, |d| {
        <Container as MoveConstructibleUnsafe>::move_constructor(d, RvalueRefUnsafe::bind(&mut c))
    });
    assert!((((d.inner.v) == (6)) && ((d.tag) == (7))) && ((c.inner.v) == (0)));
    object_unsafe!(h, VecHolder::constructor_1());
    object_unsafe!(h2, VecHolder, |h2| {
        <VecHolder as MoveConstructibleUnsafe>::move_constructor(h2, RvalueRefUnsafe::bind(&mut h))
    });
    assert!(((h2.items.len()) == (0_usize)));
    return 0;
}
impl CopyAssignableUnsafe for PrivateCopy {
    unsafe fn copy_assign(this: *mut Self, _: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
impl ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for PrivateCopy {
    unsafe fn constructor(this: *mut Self, _: (LvalueRefUnsafe<Const<Self>>,)) {
        unreachable!("PrivateCopy::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
