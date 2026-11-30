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
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, SwappableUnsafe, Default,
)]
#[cpp_from(i32, construct, value)]
pub struct NoCopy {
    pub v: i32,
}
impl NoCopy {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl MoveConstructibleUnsafe for NoCopy {
    unsafe fn move_constructor(&mut self, o: *mut NoCopy) {
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignableUnsafe for NoCopy {
    unsafe fn move_assign(&mut self, o: *mut NoCopy) -> *mut NoCopy {
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut NoCopy));
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct PrivateCopy {
    pub v: i32,
}
impl PrivateCopy {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.v).write(0);
    }
}
impl MoveConstructibleUnsafe for PrivateCopy {
    unsafe fn move_constructor(&mut self, o: *mut PrivateCopy) {
        (&raw mut self.v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignableUnsafe for PrivateCopy {
    unsafe fn move_assign(&mut self, o: *mut PrivateCopy) -> *mut PrivateCopy {
        self.v = (*o).v;
        (*o).v = 0;
        return &mut (*(self as *mut PrivateCopy));
    }
}
impl Default for PrivateCopy {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PrivateCopy = <PrivateCopy>::zero_init();
                PrivateCopy::construct(&mut __v);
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
impl Immovable {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.v).write(0);
    }
}
impl Default for Immovable {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Immovable = <Immovable>::zero_init();
                Immovable::construct(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe, Default)]
pub struct Container {
    pub inner: NoCopy,
    pub tag: i32,
}
impl MoveConstructibleUnsafe for Container {
    unsafe fn move_constructor(&mut self, _a0: *mut Container) {
        (&raw mut self.inner).write({
            let mut __v: NoCopy = <NoCopy>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*_a0).inner });
            __v
        });
        (&raw mut self.tag).write((*_a0).tag);
    }
}
impl MoveAssignableUnsafe for Container {
    unsafe fn move_assign(&mut self, _a0: *mut Container) -> *mut Container {
        (unsafe {
            let _o: *mut NoCopy = &mut (*_a0).inner;
            MoveAssignableUnsafe::move_assign(&mut self.inner, _o)
        });
        self.tag = (*_a0).tag;
        return &mut (*(self as *mut Container));
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe, Default)]
pub struct VecHolder {
    pub items: Vec<NoCopy>,
}
impl MoveConstructibleUnsafe for VecHolder {
    unsafe fn move_constructor(&mut self, _a0: *mut VecHolder) {
        (&raw mut self.items).write(std::mem::take(&mut (*_a0).items));
    }
}
impl MoveAssignableUnsafe for VecHolder {
    unsafe fn move_assign(&mut self, _a0: *mut VecHolder) -> *mut VecHolder {
        {
            self.items = std::mem::take(&mut (*_a0).items);
        };
        return &mut (*(self as *mut VecHolder));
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
    let mut a: NoCopy = {
        let mut __v: NoCopy = <NoCopy>::zero_init();
        NoCopy::construct(&mut __v, { 1 });
        __v
    };
    let mut b: NoCopy = {
        let mut __v: NoCopy = <NoCopy>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut a });
        __v
    };
    assert!(((b.v) == (1)) && ((a.v) == (0)));
    (unsafe { MoveAssignableUnsafe::move_assign(&mut a, &mut b) });
    assert!(((a.v) == (1)) && ((b.v) == (0)));
    (unsafe { bump_0((&mut a as *mut NoCopy)) });
    assert!(((a.v) == (2)));
    let mut p: PrivateCopy = {
        let mut __v: PrivateCopy = <PrivateCopy>::zero_init();
        PrivateCopy::construct(&mut __v);
        __v
    };
    p.v = 3;
    let mut q: PrivateCopy = {
        let mut __v: PrivateCopy = <PrivateCopy>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut p });
        __v
    };
    assert!(((q.v) == (3)) && ((p.v) == (0)));
    (unsafe { MoveAssignableUnsafe::move_assign(&mut p, &mut q) });
    assert!(((p.v) == (3)) && ((q.v) == (0)));
    let mut im: Immovable = {
        let mut __v: Immovable = <Immovable>::zero_init();
        Immovable::construct(&mut __v);
        __v
    };
    im.v = 4;
    (unsafe { bump_ref_1(&mut im) });
    let mut pim: *mut Immovable = (&mut im as *mut Immovable);
    assert!((((*pim).v) == (5)));
    let mut c: Container = Container {
        inner: {
            let mut __v: NoCopy = <NoCopy>::zero_init();
            NoCopy::construct(&mut __v, { 6 });
            __v
        },
        tag: 7,
    };
    let mut d: Container = {
        let mut __v: Container = <Container>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut c });
        __v
    };
    assert!((((d.inner.v) == (6)) && ((d.tag) == (7))) && ((c.inner.v) == (0)));
    let mut h: VecHolder = <VecHolder>::default();
    let mut h2: VecHolder = {
        let mut __v: VecHolder = <VecHolder>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut h });
        __v
    };
    assert!(((h2.items.len()) == (0_usize)));
    return 0;
}
impl CopyAssignableUnsafe for PrivateCopy {
    unsafe fn copy_assign(&mut self, _: *const Self) -> *mut Self {
        unreachable!("PrivateCopy::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for PrivateCopy {
    unsafe fn copy_constructor(&mut self, _: *const Self) {
        unreachable!("PrivateCopy::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
