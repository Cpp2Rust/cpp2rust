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
    pub unsafe fn take(&mut self) -> Chain {
        return {
            let mut __v: Chain = <Chain>::zero_init();
            MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut (*(self as *mut Chain)) });
            __v
        };
    }
    pub unsafe fn copy(&self) -> Chain {
        return {
            let mut __v: Chain = <Chain>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, { &(*(self as *const Chain)) });
            __v
        };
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
    let mut a: Chain = {
        let mut __v: Chain = <Chain>::zero_init();
        Chain::construct(&mut __v, { 1 });
        __v
    };
    (unsafe { Chain::add_4(&mut (*(unsafe { Chain::add_4(&mut a, 1) })), 1) });
    assert!(((a.v) == (3)));
    let mut b0: Chain = {
        let mut __v: Chain = <Chain>::zero_init();
        Chain::construct(&mut __v, { 5 });
        __v
    };
    let mut b: Chain = {
        let mut __v: Chain = <Chain>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, {
            (unsafe { Chain::add_5(&mut (*(unsafe { Chain::add_5(&mut b0, 1) })), 1) })
        });
        __v
    };
    assert!(((b.v) == (8)) && ((b0.v) == (0)));
    let mut c: Chain = (unsafe {
        Chain::take(&mut {
            let mut __v: Chain = <Chain>::zero_init();
            Chain::construct(&mut __v, { 10 });
            __v
        })
    });
    assert!(((c.v) == (11)));
    let mut d: Chain = (unsafe { Chain::copy(&c) });
    assert!(((d.v) == (111)) && ((c.v) == (11)));
    let mut g: Chain = {
        let mut __v: Chain = <Chain>::zero_init();
        Chain::construct(&mut __v, { 20 });
        __v
    };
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
    let mut e: Chain = {
        let mut __v: Chain = <Chain>::zero_init();
        Chain::construct(&mut __v, { 30 });
        __v
    };
    let mut f: Chain = (unsafe { Chain::take(&mut e) });
    assert!(((f.v) == (31)) && ((e.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
