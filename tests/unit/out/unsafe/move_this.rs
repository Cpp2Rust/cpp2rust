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
    FnPtrArg, ZeroInitializationUnsafe, ConstructibleFromUnsafe, DefaultInitializableUnsafe, Default,
)]
#[constructible_from(i32, construct, value)]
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
        <Chain as ConstructibleFromUnsafe<(RvalueRefUnsafe<Chain>,)>>::constructor(
            &mut *this,
            (RvalueRefUnsafe::bind(&mut (*(self as *mut Chain))),),
        );
        return;
    }
    pub unsafe fn copy(&self, this: *mut Chain) {
        <Chain as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Chain>>,)>>::constructor(
            &mut *this,
            (LvalueRefUnsafe::bind(&(*(self as *const Chain))),),
        );
        return;
    }
    pub unsafe fn self_(&mut self) -> *mut Chain {
        return &mut (*(self as *mut Chain));
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Chain {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<Chain>>,)) {
        let o = (o.as_ptr() as *const Chain);
        (&raw mut self.v).write((((*o).v) + (100)));
    }
}
impl CopyConstructibleUnsafe for Chain {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Chain {
    unsafe fn constructor(&mut self, (o,): (RvalueRefUnsafe<Chain>,)) {
        let o = (o.as_ptr() as *mut Chain);
        (&raw mut self.v).write((((*o).v) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for Chain {}
pub unsafe fn consume_0(c: *mut Chain) -> i32 {
    return (*c).v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, Chain(1));
    (unsafe { Chain::add_4(&mut (*(unsafe { Chain::add_4(&mut a, 1) })), 1) });
    assert!(((a.v) == (3)));
    object_unsafe!(b0, Chain(5));
    object_unsafe!(
        b,
        Chain,
        RvalueRefUnsafe::bind(
            (unsafe { Chain::add_5(&mut (*(unsafe { Chain::add_5(&mut b0, 1,) })), 1,) })
        )
    );
    assert!(((b.v) == (8)) && ((b0.v) == (0)));
    object_unsafe!(c, Chain, |c| {
        let mut __tmp_0: Chain = <Chain>::zero_init();
        (unsafe {
            Chain::take(
                &mut (*{
                    Chain::construct(&mut __tmp_0, 10);
                    &mut __tmp_0
                }),
                c,
            )
        })
    });
    assert!(((c.v) == (11)));
    object_unsafe!(d, Chain, |d| (unsafe { Chain::copy(&c, d,) }));
    assert!(((d.v) == (111)) && ((c.v) == (11)));
    object_unsafe!(g, Chain(20));
    assert!(
        ((unsafe {
            let mut _c: Chain = <Chain>::zero_init();
            <Chain as ConstructibleFromUnsafe<(RvalueRefUnsafe<Chain>,)>>::constructor(
                &mut _c,
                (RvalueRefUnsafe::bind((unsafe { Chain::self_(&mut g) })),),
            );
            consume_0(&mut _c)
        }) == (21))
    );
    object_unsafe!(e, Chain(30));
    object_unsafe!(f, Chain, |f| (unsafe { Chain::take(&mut e, f,) }));
    assert!(((f.v) == (31)) && ((e.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
