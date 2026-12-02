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
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    DefaultConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Chain {
    pub v: i32,
}
impl Chain {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
    pub unsafe fn add_4(&mut self, mut n: i32) -> *mut Chain {
        self.v += n;
        return &mut (*(self as *mut Chain));
    }
    pub unsafe fn add_5(&mut self, mut n: i32) -> *mut Chain {
        self.v += n;
        return &mut (*(self as *mut Chain));
    }
    pub unsafe fn take(&mut self, this: *mut Chain) {
        MoveConstructibleUnsafe::move_constructor(&mut *this, { &mut (*(self as *mut Chain)) });
        return;
    }
    pub unsafe fn copy(&self, this: *mut Chain) {
        CopyConstructibleUnsafe::copy_constructor(&mut *this, { &(*(self as *const Chain)) });
        return;
    }
    pub unsafe fn self_(&mut self) -> *mut Chain {
        return &mut (*(self as *mut Chain));
    }
}
impl CopyConstructibleUnsafe for Chain {
    unsafe fn copy_constructor(&mut self, o: *const Chain) {
        (&raw mut self.v).write((((*o).v) + (100)));
    }
}
impl MoveConstructibleUnsafe for Chain {
    unsafe fn move_constructor(&mut self, o: *mut Chain) {
        (&raw mut self.v).write((((*o).v) + (1)));
        (*o).v = 0;
    }
}
impl Clone for Chain {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Chain = <Chain>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Chain);
            __v
        }
    }
}
pub unsafe fn consume_0(mut c: Chain) -> i32 {
    return c.v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Chain = <Chain>::zero_init();
    Chain::construct(&mut a, { 1 });
    (unsafe { Chain::add_4(&mut (*(unsafe { Chain::add_4(&mut a, 1) })), 1) });
    assert!(((a.v) == (3)));
    let mut b0: Chain = <Chain>::zero_init();
    Chain::construct(&mut b0, { 5 });
    let mut b: Chain = <Chain>::zero_init();
    MoveConstructibleUnsafe::move_constructor(&mut b, {
        (unsafe { Chain::add_5(&mut (*(unsafe { Chain::add_5(&mut b0, 1) })), 1) })
    });
    assert!(((b.v) == (8)) && ((b0.v) == (0)));
    let mut c: Chain = <Chain>::zero_init();
    {
        let mut __tmp_0: Chain = <Chain>::zero_init();
        (unsafe {
            Chain::take(
                &mut (*{
                    Chain::construct(&mut __tmp_0, { 10 });
                    &mut __tmp_0
                }),
                &mut c,
            )
        })
    };
    assert!(((c.v) == (11)));
    let mut d: Chain = <Chain>::zero_init();
    (unsafe { Chain::copy(&c, &mut d) });
    assert!(((d.v) == (111)) && ((c.v) == (11)));
    let mut g: Chain = <Chain>::zero_init();
    Chain::construct(&mut g, { 20 });
    assert!(
        ((unsafe {
            consume_0({
                let mut __v: Chain = <Chain>::zero_init();
                MoveConstructibleUnsafe::move_constructor(&mut __v, {
                    (unsafe { Chain::self_(&mut g) })
                });
                __v
            })
        }) == (21))
    );
    let mut e: Chain = <Chain>::zero_init();
    Chain::construct(&mut e, { 30 });
    let mut f: Chain = <Chain>::zero_init();
    (unsafe { Chain::take(&mut e, &mut f) });
    assert!(((f.v) == (31)) && ((e.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
