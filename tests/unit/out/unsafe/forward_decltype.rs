extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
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
pub struct Tracked {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl Tracked {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
        (&raw mut self.copies).write(0);
        (&raw mut self.moves).write(0);
    }
}
impl CopyConstructibleUnsafe for Tracked {
    unsafe fn copy_constructor(&mut self, o: *const Tracked) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((((*o).copies) + (1)));
        (&raw mut self.moves).write((*o).moves);
    }
}
impl MoveConstructibleUnsafe for Tracked {
    unsafe fn move_constructor(&mut self, o: *mut Tracked) {
        (&raw mut self.v).write((*o).v);
        (&raw mut self.copies).write((*o).copies);
        (&raw mut self.moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: Tracked = <Tracked>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const Tracked);
            __v
        }
    }
}
pub unsafe fn chosen_overload_0(_a0: *const Tracked) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: *mut Tracked) -> Overload {
    return Overload_kRvalueOverload;
}
pub unsafe fn forward_by_decltype_2(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_0(x) });
}
pub unsafe fn forward_by_decltype_3(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_1(x) });
}
pub unsafe fn forward_abbreviated_4(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_0(x) });
}
pub unsafe fn forward_abbreviated_5(x: *mut Tracked) -> Overload {
    return (unsafe { chosen_overload_1(x) });
}
pub unsafe fn forward_abbreviated_pack_6(args_0: *mut Tracked, args_1: *mut Tracked) -> i32 {
    return (((unsafe { chosen_overload_0(args_0) }) as i32)
        + ((unsafe { chosen_overload_1(args_1) }) as i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct(&mut __v, { 3 });
        __v
    };
    assert!(
        (((unsafe { forward_by_decltype_2(&mut a,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((a.v) == (3)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct(&mut __v, { 4 });
                __v
            };
            forward_by_decltype_3(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut b: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct(&mut __v, { 5 });
        __v
    };
    assert!(
        (((unsafe { forward_abbreviated_4(&mut b,) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(((b.v) == (5)));
    assert!(
        (((unsafe {
            let mut _x: Tracked = {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct(&mut __v, { 6 });
                __v
            };
            forward_abbreviated_5(&mut _x)
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let mut c: Tracked = {
        let mut __v: Tracked = <Tracked>::zero_init();
        Tracked::construct(&mut __v, { 7 });
        __v
    };
    assert!(
        ((unsafe {
            let mut _args_1: Tracked = {
                let mut __v: Tracked = <Tracked>::zero_init();
                Tracked::construct(&mut __v, { 8 });
                __v
            };
            forward_abbreviated_pack_6(&mut c, &mut _args_1)
        }) == ((Overload_kLvalueOverload as i32) + (Overload_kRvalueOverload as i32)))
    );
    assert!(((c.v) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
