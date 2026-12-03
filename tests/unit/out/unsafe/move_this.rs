extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct Chain {
    pub v: i32,
}
impl Chain {
    pub unsafe fn add_4(this: *mut Self, mut n: i32) -> *mut Chain {
        (*this).v += n;
        return &mut (*this);
    }
    pub unsafe fn add_5(this: *mut Self, mut n: i32) -> *mut Chain {
        (*this).v += n;
        return &mut (*this);
    }
    pub unsafe fn take(this: *mut Self, __return: *mut Chain) {
        ConvertibleToUnsafe::convert(<RvalueRefUnsafe<Chain>>::bind(&mut (*this)), __return);
        return;
    }
    pub unsafe fn copy(this: *const Self, __return: *mut Chain) {
        ConvertibleToUnsafe::convert(<LvalueRefUnsafe<Const<Chain>>>::bind(&(*this)), __return);
        return;
    }
    pub unsafe fn self_(this: *mut Self) -> *mut Chain {
        return &mut (*this);
    }
}
impl ConstructibleFromUnsafe<(i32,)> for Chain {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Chain> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Chain {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Chain as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Chain> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Chain {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Chain as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Chain> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Chain {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Chain>>,)) {
        let o = (o.as_ptr() as *const Chain);
        (&raw mut (*this).v).write((((*o).v) + (100)));
    }
}
impl CopyConstructibleUnsafe for Chain {}
impl ConvertibleToUnsafe<Chain> for LvalueRefUnsafe<Const<Chain>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Chain {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Chain>,)) {
        let o = (o.as_ptr() as *mut Chain);
        (&raw mut (*this).v).write((((*o).v) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for Chain {}
impl ConvertibleToUnsafe<Chain> for RvalueRefUnsafe<Chain> {}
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
    object_unsafe!(a, Chain, (i32,), (1,));
    (unsafe { Chain::add_4(&raw mut (*(unsafe { Chain::add_4(&raw mut a, 1) })), 1) });
    assert!(((a.v) == (3)));
    object_unsafe!(b0, Chain, (i32,), (5,));
    object_unsafe!(
        b,
        Chain = <RvalueRefUnsafe<Chain>>::bind(
            (unsafe { Chain::add_5(&mut (*(unsafe { Chain::add_5(&raw mut b0, 1,) })), 1,) })
        )
    );
    assert!(((b.v) == (8)) && ((b0.v) == (0)));
    object_unsafe!(c, Chain, |c| {
        let mut __tmp_0: Chain = <Chain>::zero_init();
        (unsafe {
            Chain::take(
                &mut (*{
                    <Chain as ConstructibleFromUnsafe<(i32,)>>::constructor(
                        &raw mut __tmp_0,
                        (10,),
                    );
                    &mut __tmp_0
                }),
                c,
            )
        })
    });
    assert!(((c.v) == (11)));
    object_unsafe!(d, Chain, |d| (unsafe { Chain::copy(&raw const c, d,) }));
    assert!(((d.v) == (111)) && ((c.v) == (11)));
    object_unsafe!(g, Chain, (i32,), (20,));
    assert!(
        ((unsafe {
            let mut _c: Chain = <Chain>::zero_init();
            <Chain as ConstructibleFromUnsafe<(RvalueRefUnsafe<Chain>,)>>::constructor(
                &raw mut _c,
                (RvalueRefUnsafe::bind((unsafe { Chain::self_(&raw mut g) })),),
            );
            consume_0(&mut _c)
        }) == (21))
    );
    object_unsafe!(e, Chain, (i32,), (30,));
    object_unsafe!(f, Chain, |f| (unsafe { Chain::take(&raw mut e, f,) }));
    assert!(((f.v) == (31)) && ((e.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
