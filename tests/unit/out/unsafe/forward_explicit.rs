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
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct Tracked {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
}
impl ConvertibleToUnsafe<Tracked> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Tracked> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Tracked> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Tracked>>,)) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
}
impl CopyConstructibleUnsafe for Tracked {}
impl ConvertibleToUnsafe<Tracked> for LvalueRefUnsafe<Const<Tracked>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Tracked>,)) {
        let o = (o.as_ptr() as *mut Tracked);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for Tracked {}
impl ConvertibleToUnsafe<Tracked> for RvalueRefUnsafe<Tracked> {}
pub unsafe fn chosen_overload_0(_a0: *const Tracked) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(_a0: *mut Tracked) -> Overload {
    return Overload_kRvalueOverload;
}
pub unsafe fn chosen_overload_2(_a0: *const i32) -> Overload {
    return Overload_kIntLvalueOverload;
}
pub unsafe fn chosen_overload_3(_a0: *mut i32) -> Overload {
    return Overload_kIntRvalueOverload;
}
pub unsafe fn copy_or_move_into_param_4(__return: *mut Tracked, t: *mut Tracked) {
    ConvertibleToUnsafe::convert(<RvalueRefUnsafe<Tracked>>::bind(t), __return);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, Tracked, (i32,), (5,));
    assert!((((unsafe { chosen_overload_0(&a,) }) as i32) == (Overload_kLvalueOverload as i32)));
    assert!(((a.v) == (5)));
    assert!(
        (((unsafe { chosen_overload_1(&mut a,) }) as i32) == (Overload_kRvalueOverload as i32))
    );
    assert!(((a.v) == (5)));
    object_unsafe!(b, Tracked, (i32,), (6,));
    object_unsafe!(moved, Tracked, |moved| (unsafe {
        let mut _t: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(RvalueRefUnsafe<Tracked>,)>>::constructor(
            &raw mut _t,
            (RvalueRefUnsafe::bind(&mut b),),
        );
        copy_or_move_into_param_4(moved, &mut _t)
    }));
    assert!(((moved.v) == (6)));
    assert!(((moved.copies) == (0)));
    assert!(((moved.moves) == (2)));
    assert!(((b.v) == (0)));
    object_unsafe!(c, Tracked, (i32,), (7,));
    object_unsafe!(copied, Tracked, |copied| (unsafe {
        let mut _t: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Tracked>>,)>>::constructor(
            &raw mut _t,
            (LvalueRefUnsafe::bind(&c),),
        );
        copy_or_move_into_param_4(copied, &mut _t)
    }));
    assert!(((copied.v) == (7)));
    assert!(((copied.copies) == (1)));
    assert!(((copied.moves) == (1)));
    assert!(((c.v) == (7)));
    let mut i: i32 = 8;
    assert!((((unsafe { chosen_overload_2(&i,) }) as i32) == (Overload_kIntLvalueOverload as i32)));
    assert!(
        (((unsafe { chosen_overload_3(&mut i,) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(
        (((unsafe { chosen_overload_3(&mut i,) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(((i) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
