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
pub struct MoveOnly {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<MoveOnly> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<MoveOnly> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<MoveOnly> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for MoveOnly {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<MoveOnly>,)) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for MoveOnly {}
impl ConvertibleToUnsafe<MoveOnly> for RvalueRefUnsafe<MoveOnly> {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstructibleFromUnsafe<()> for ConstMove {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).mark).write(0);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<ConstMove>,)> for ConstMove {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<ConstMove>,)) {
        let o = (o.as_ptr() as *mut ConstMove);
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
}
impl ConvertibleToUnsafe<ConstMove> for RvalueRefUnsafe<ConstMove> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Const<ConstMove>>,)> for ConstMove {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Const<ConstMove>>,)) {
        let o = (o.as_ptr() as *const ConstMove);
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl ConvertibleToUnsafe<ConstMove> for RvalueRefUnsafe<Const<ConstMove>> {}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConstMove = <ConstMove>::zero_init();
                <ConstMove as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for ThrowingMove {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
}
impl ConvertibleToUnsafe<ThrowingMove> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for ThrowingMove {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <ThrowingMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<ThrowingMove> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for ThrowingMove {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <ThrowingMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<ThrowingMove> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for ThrowingMove {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<ThrowingMove>>,)) {
        let o = (o.as_ptr() as *const ThrowingMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
}
impl CopyConstructibleUnsafe for ThrowingMove {}
impl ConvertibleToUnsafe<ThrowingMove> for LvalueRefUnsafe<Const<ThrowingMove>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for ThrowingMove {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<ThrowingMove>,)) {
        let o = (o.as_ptr() as *mut ThrowingMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for ThrowingMove {}
impl ConvertibleToUnsafe<ThrowingMove> for RvalueRefUnsafe<ThrowingMove> {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for NoexceptMove {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
}
impl ConvertibleToUnsafe<NoexceptMove> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for NoexceptMove {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <NoexceptMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<NoexceptMove> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for NoexceptMove {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <NoexceptMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<NoexceptMove> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for NoexceptMove {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<NoexceptMove>>,)) {
        let o = (o.as_ptr() as *const NoexceptMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
}
impl CopyConstructibleUnsafe for NoexceptMove {}
impl ConvertibleToUnsafe<NoexceptMove> for LvalueRefUnsafe<Const<NoexceptMove>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for NoexceptMove {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<NoexceptMove>,)) {
        let o = (o.as_ptr() as *mut NoexceptMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for NoexceptMove {}
impl ConvertibleToUnsafe<NoexceptMove> for RvalueRefUnsafe<NoexceptMove> {}
pub unsafe fn by_value_0(m: *mut MoveOnly) -> i32 {
    return (*m).v;
}
pub unsafe fn make_1(__return: *mut MoveOnly, mut v: i32) {
    object_unsafe!(m, MoveOnly, (i32,), (v,));
    ConvertibleToUnsafe::convert(<RvalueRefUnsafe<MoveOnly>>::bind(&mut m), __return);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, MoveOnly, (i32,), (1,));
    object_unsafe!(b, MoveOnly, RvalueRefUnsafe::bind(&mut a));
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    object_unsafe!(c, MoveOnly = <RvalueRefUnsafe<MoveOnly>>::bind(&mut b));
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    object_unsafe!(d, MoveOnly, RvalueRefUnsafe::bind(&mut c));
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    object_unsafe!(e, MoveOnly, |e| (unsafe { make_1(e, 5,) }));
    assert!(((e.v) == (5)));
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = <MoveOnly>::zero_init();
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut _m, (6,));
            by_value_0(&mut _m)
        }) == (6))
    );
    assert!(
        ((unsafe {
            let mut _m: MoveOnly = <MoveOnly>::zero_init();
            <MoveOnly as ConstructibleFromUnsafe<(RvalueRefUnsafe<MoveOnly>,)>>::constructor(
                &raw mut _m,
                (RvalueRefUnsafe::bind(&mut e),),
            );
            by_value_0(&mut _m)
        }) == (5))
    );
    assert!(((e.v) == (0)));
    let mut vec_: Vec<MoveOnly> = Vec::new();
    {
        let mut __tmp_1: MoveOnly = <MoveOnly>::zero_init();
        match (({
            <MoveOnly as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_1, (7,));
            &mut __tmp_1
        } as *mut MoveOnly),)
        {
            (__tmp_0,) => vec_.push_moved(__tmp_0),
        }
    };
    object_unsafe!(f, MoveOnly, (i32,), (8,));
    vec_.push_moved(&mut f);
    assert!(((vec_[(0_usize)].v) == (7)) && ((vec_[(1_usize)].v) == (8)));
    assert!(((f.v) == (0)));
    object_unsafe!(m, ConstMove);
    object_unsafe!(
        m1,
        ConstMove,
        (RvalueRefUnsafe<ConstMove>,),
        (RvalueRefUnsafe::bind(&mut m),)
    );
    object_unsafe!(cm, ConstMove);
    object_unsafe!(
        m2,
        ConstMove,
        (RvalueRefUnsafe<Const<ConstMove>>,),
        (RvalueRefUnsafe::bind(&cm),)
    );
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    object_unsafe!(t, ThrowingMove, (i32,), (1,));
    object_unsafe!(t1, ThrowingMove, LvalueRefUnsafe::bind(&t));
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    object_unsafe!(n, NoexceptMove, (i32,), (2,));
    object_unsafe!(n1, NoexceptMove, RvalueRefUnsafe::bind(&mut n));
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    object_unsafe!(g, MoveOnly, (i32,), (3,));
    object_unsafe!(g1, MoveOnly, RvalueRefUnsafe::bind(&mut g));
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    let mut nv: Vec<NoexceptMove> = Vec::new();
    {
        let mut __tmp_3: NoexceptMove = <NoexceptMove>::zero_init();
        match (({
            <NoexceptMove as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_3, (4,));
            &mut __tmp_3
        } as *mut NoexceptMove),)
        {
            (__tmp_2,) => nv.push_moved(__tmp_2),
        }
    };
    assert!(
        (((nv[(0_usize)].v) == (4)) && ((nv[(0_usize)].moves) == (1)))
            && ((nv[(0_usize)].copies) == (0))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
