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
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Chain >>)]
#[constructor(constructor_3, RvalueRef<Chain >)]
pub struct Chain {
    pub v: i32,
}
impl Chain {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Chain>>) {
        let o = (o.as_ptr() as *const Chain);
        (&raw mut (*this).v).write((((*o).v) + (100)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Chain>) {
        let o = (o.as_ptr() as *mut Chain);
        (&raw mut (*this).v).write((((*o).v) + (1)));
        (*o).v = 0;
    }
    pub unsafe fn add_4(this: LvalueRef<Chain>, mut n: i32) -> LvalueRef<Chain> {
        let this = (this.as_ptr() as *mut Chain);
        (*this).v += n;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn add_5(this: RvalueRef<Chain>, mut n: i32) -> RvalueRef<Chain> {
        let this = (this.as_ptr() as *mut Chain);
        (*this).v += n;
        return RvalueRef::bind(&mut (*this));
    }
    pub unsafe fn take(this: RvalueRef<Chain>, __return: *mut Chain) {
        let this = (this.as_ptr() as *mut Chain);
        Chain::constructor_3(__return, RvalueRef::bind(&mut (*this)));
        return;
    }
    pub unsafe fn copy(this: LvalueRef<Const<Chain>>, __return: *mut Chain) {
        let this = (this.as_ptr() as *const Chain);
        Chain::constructor_2(__return, LvalueRef::bind(&(*this)));
        return;
    }
    pub unsafe fn self_(this: RvalueRef<Chain>) -> RvalueRef<Chain> {
        let this = (this.as_ptr() as *mut Chain);
        return RvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn consume_0(c: ParameterObject<Chain>) -> i32 {
    let c = (c.as_ptr() as *mut Chain);
    return (*c).v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Chain::constructor_1(1));
    ((Chain::add_4(
        LvalueRef::bind(
            &raw mut (*((Chain::add_4(LvalueRef::bind(&raw mut a), 1)).as_ptr() as *mut Chain)),
        ),
        1,
    ))
    .as_ptr() as *mut Chain);
    assert!(((a.v) == (3)));
    object!(b0, Chain::constructor_1(5));
    object!(
        b,
        Chain::constructor_3(RvalueRef::bind(
            ((Chain::add_5(
                RvalueRef::bind(
                    &mut (*((Chain::add_5(RvalueRef::bind(&raw mut b0), 1,)).as_ptr()
                        as *mut Chain))
                ),
                1,
            ))
            .as_ptr() as *mut Chain)
        ))
    );
    assert!(((b.v) == (8)) && ((b0.v) == (0)));
    object!(c, (Chain), |c| {
        temporary!(__tmp_0: Chain = ZeroInitialization::zero_init());
        Chain::take(
            RvalueRef::bind(
                &mut (*(temporary!(__tmp_0, Chain::constructor_1(&raw mut __tmp_0, 10)))),
            ),
            c,
        )
    });
    assert!(((c.v) == (11)));
    object!(d, (Chain), |d| Chain::copy(
        LvalueRef::bind(&raw const c),
        d,
    ));
    assert!(((d.v) == (111)) && ((c.v) == (11)));
    object!(g, Chain::constructor_1(20));
    {
        temporary!(__tmp_1: Chain = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    Chain::constructor_3(
                        &raw mut __tmp_1,
                        RvalueRef::bind(
                            ((Chain::self_(RvalueRef::bind(&raw mut g),)).as_ptr() as *mut Chain)
                        )
                    )
                );
                consume_0(ParameterObject::bind(&mut __tmp_1))
            }) == (21))
        )
    };
    object!(e, Chain::constructor_1(30));
    object!(f, (Chain), |f| Chain::take(RvalueRef::bind(&raw mut e), f,));
    assert!(((f.v) == (31)) && ((e.v) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
