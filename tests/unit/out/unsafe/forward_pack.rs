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
pub unsafe fn forward_pack_4() -> i32 {
    let mut digits: i32 = 0;
    ();
    return digits;
}
pub unsafe fn forward_pack_5(args: *mut Tracked) -> i32 {
    let mut digits: i32 = 0;
    digits = (((digits) * (10)) + ((unsafe { chosen_overload_0(args) }) as i32));
    return digits;
}
pub unsafe fn forward_pack_6(args: *mut Tracked) -> i32 {
    let mut digits: i32 = 0;
    digits = (((digits) * (10)) + ((unsafe { chosen_overload_1(args) }) as i32));
    return digits;
}
pub unsafe fn forward_pack_7(
    args_0: *mut Tracked,
    args_1: *mut Tracked,
    args_2: *mut i32,
    args_3: *mut i32,
) -> i32 {
    let mut digits: i32 = 0;
    {
        digits = (((digits) * (10)) + ((unsafe { chosen_overload_0(args_0) }) as i32));
        {
            digits = (((digits) * (10)) + ((unsafe { chosen_overload_1(args_1) }) as i32));
            {
                digits = (((digits) * (10)) + ((unsafe { chosen_overload_2(args_2) }) as i32));
                digits = (((digits) * (10)) + ((unsafe { chosen_overload_3(args_3) }) as i32))
            }
        }
    };
    return digits;
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Tracked>, RvalueRefUnsafe<Tracked>)> for Pair {
    unsafe fn constructor(
        this: *mut Self,
        (x, y): (LvalueRefUnsafe<Tracked>, RvalueRefUnsafe<Tracked>),
    ) {
        let x = (x.as_ptr() as *mut Tracked);
        let y = (y.as_ptr() as *mut Tracked);
        <Tracked as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Tracked>>,)>>::constructor(
            &raw mut (*this).a,
            (LvalueRefUnsafe::bind(x),),
        );
        <Tracked as ConstructibleFromUnsafe<(RvalueRefUnsafe<Tracked>,)>>::constructor(
            &raw mut (*this).b,
            (RvalueRefUnsafe::bind(y),),
        );
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
pub struct Pair {
    pub a: Tracked,
    pub b: Tracked,
}
pub unsafe fn forward_pack_into_ctor_8(
    __return: *mut Pair,
    args_0: *mut Tracked,
    args_1: *mut Tracked,
) {
    <Pair as ConstructibleFromUnsafe<(LvalueRefUnsafe<Tracked >,RvalueRefUnsafe<Tracked >,)>>::constructor(__return, (LvalueRefUnsafe::bind(args_0 ), RvalueRefUnsafe::bind(args_1 ),)) ;
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((unsafe { forward_pack_4() }) == (0)));
    object_unsafe!(a, Tracked, (i32,), (1,));
    assert!(((unsafe { forward_pack_5(&mut a,) }) == (Overload_kLvalueOverload as i32)));
    assert!(((a.v) == (1)));
    assert!(
        ((unsafe {
            let mut _args: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _args, (2,));
            forward_pack_6(&mut _args)
        }) == (Overload_kRvalueOverload as i32))
    );
    let mut i: i32 = 3;
    assert!(
        ((unsafe {
            let mut _args_1: Tracked = <Tracked>::zero_init();
            <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _args_1, (4,));
            let mut _args_3: i32 = 5;
            forward_pack_7(&mut a, &mut _args_1, &mut i, &mut _args_3)
        }) == (1234))
    );
    assert!(((a.v) == (1)));
    assert!(((i) == (3)));
    object_unsafe!(lhs, Tracked, (i32,), (6,));
    object_unsafe!(p, Pair, |p| (unsafe {
        let mut _args_1: Tracked = <Tracked>::zero_init();
        <Tracked as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _args_1, (7,));
        forward_pack_into_ctor_8(p, &mut lhs, &mut _args_1)
    }));
    assert!(((p.a.v) == (6)));
    assert!(((p.a.copies) == (1)));
    assert!(((p.b.v) == (7)));
    assert!(((p.b.copies) == (0)));
    assert!(((p.b.moves) == (1)));
    assert!(((lhs.v) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
