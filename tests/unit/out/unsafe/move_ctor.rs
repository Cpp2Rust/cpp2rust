#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<MoveOnly >)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<MoveOnly>) {
        let o = (o.as_ptr() as *mut MoveOnly);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, RvalueRef<ConstMove >)]
#[constructor(constructor_3, RvalueRef<Const<ConstMove >>)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<ConstMove>) {
        let o = (o.as_ptr() as *mut ConstMove);
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Const<ConstMove>>) {
        let o = (o.as_ptr() as *const ConstMove);
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe { ConstMove { mark: 0 } }
    }
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<ThrowingMove >>)]
#[constructor(constructor_3, RvalueRef<ThrowingMove >)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ThrowingMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<ThrowingMove>>) {
        let o = (o.as_ptr() as *const ThrowingMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<ThrowingMove>) {
        let o = (o.as_ptr() as *mut ThrowingMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<NoexceptMove >>)]
#[constructor(constructor_3, RvalueRef<NoexceptMove >)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl NoexceptMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<NoexceptMove>>) {
        let o = (o.as_ptr() as *const NoexceptMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<NoexceptMove>) {
        let o = (o.as_ptr() as *mut NoexceptMove);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
pub unsafe fn by_value_0(m: ParameterObject<MoveOnly>) -> i32 {
    let m = (m.as_ptr() as *mut MoveOnly);
    return (*m).v;
}
pub unsafe fn make_1(__return: *mut MoveOnly, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return, RvalueRef::bind(&mut m));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_3(RvalueRef::bind(&mut a)));
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    object!(c, MoveOnly::constructor_3(RvalueRef::bind(&mut b)));
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    object!(d, MoveOnly::constructor_3(RvalueRef::bind(&mut c)));
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    object!(e, MoveOnly, |e| make_1(e, 5,));
    assert!(((e.v) == (5)));
    assert!(
        (({
            let mut _m: MoveOnly = ZeroInitialization::zero_init();
            MoveOnly::constructor_1(&raw mut _m, 6);
            by_value_0(ParameterObject::bind(&mut _m))
        }) == (6))
    );
    assert!(
        (({
            let mut _m: MoveOnly = ZeroInitialization::zero_init();
            MoveOnly::constructor_3(&raw mut _m, RvalueRef::bind(&mut e));
            by_value_0(ParameterObject::bind(&mut _m))
        }) == (5))
    );
    assert!(((e.v) == (0)));
    let mut vec_: UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>> = {
        let mut __v: UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut vec_ as LvalueRef<UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>>>).bind(),
        (temporary!(MoveOnly::constructor_1(7))).bind(),
    );
    object!(f, MoveOnly::constructor_1(8));
    UnsafeCxxVector::push_back(
        (&mut vec_ as LvalueRef<UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>>>).bind(),
        (&mut f).bind(),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut vec_ as LvalueRef<UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>>>)
                .bind(),
            0_usize
        )
        .v) == (7))
            && ((*UnsafeCxxVector::element(
                (&mut vec_
                    as LvalueRef<UnsafeCxxVector<MoveOnly, UnsafeCxxStdAllocator<MoveOnly>>>)
                    .bind(),
                1_usize
            )
            .v) == (8))
    );
    assert!(((f.v) == (0)));
    let mut m: ConstMove = <ConstMove>::default();
    object!(m1, ConstMove::constructor_2(RvalueRef::bind(&mut m)));
    let cm: ConstMove = <ConstMove>::default();
    object!(m2, ConstMove::constructor_3(RvalueRef::bind(&cm)));
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    object!(t, ThrowingMove::constructor_1(1));
    object!(t1, ThrowingMove::constructor_2(LvalueRef::bind(&t)));
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    object!(n, NoexceptMove::constructor_1(2));
    object!(n1, NoexceptMove::constructor_3(RvalueRef::bind(&mut n)));
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    object!(g, MoveOnly::constructor_1(3));
    object!(g1, MoveOnly::constructor_3(RvalueRef::bind(&mut g)));
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    let mut nv: UnsafeCxxVector<NoexceptMove, UnsafeCxxStdAllocator<NoexceptMove>> = {
        let mut __v: UnsafeCxxVector<NoexceptMove, UnsafeCxxStdAllocator<NoexceptMove>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut nv as LvalueRef<UnsafeCxxVector<NoexceptMove, UnsafeCxxStdAllocator<NoexceptMove>>>)
            .bind(),
        (temporary!(NoexceptMove::constructor_1(4))).bind(),
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut nv
                as LvalueRef<UnsafeCxxVector<NoexceptMove, UnsafeCxxStdAllocator<NoexceptMove>>>)
                .bind(),
            0_usize
        )
        .v) == (4))
            && ((*UnsafeCxxVector::element(
                (&mut nv
                    as LvalueRef<
                        UnsafeCxxVector<NoexceptMove, UnsafeCxxStdAllocator<NoexceptMove>>,
                    >)
                    .bind(),
                0_usize
            )
            .moves)
                == (1)))
            && ((*UnsafeCxxVector::element(
                (&mut nv
                    as LvalueRef<
                        UnsafeCxxVector<NoexceptMove, UnsafeCxxStdAllocator<NoexceptMove>>,
                    >)
                    .bind(),
                0_usize
            )
            .copies)
                == (0))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
