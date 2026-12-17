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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_add_1(this: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return (((*this).v) + (a));
    }
    pub unsafe fn operator_add_2(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return ((((*this).v) + (a)) + (1));
    }
    pub unsafe fn operator_add_3(this: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return ((((*this).v) + (a)) + (2));
    }
    pub unsafe fn operator_sub_4(this: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return (((*this).v) - (a));
    }
    pub unsafe fn operator_sub_5(this: RvalueRef<Self>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return ((((*this).v) - (a)) - (1));
    }
    pub unsafe fn operator_mul_6(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).v) * (a));
    }
    pub unsafe fn operator_mul_7(this: RvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return ((((*this).v) * (a)) * (2));
    }
    pub unsafe fn operator_index_8(this: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return (((*this).v) + (i));
    }
    pub unsafe fn operator_index_9(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return ((((*this).v) + (i)) + (100));
    }
}
operators!(
    S,
    i32,
    multiplication = |__return, __lhs, __rhs| -> i32 {
        __return.write(S::operator_mul_6(
            LvalueRef::bind(&raw const (*__lhs)),
            (*__rhs),
        ));
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write(S::operator_add_2(
            LvalueRef::bind(&raw const (*__lhs)),
            (*__rhs),
        ));
    },
    subscripting = |__lhs, __rhs| -> i32 {
        S::operator_index_9(LvalueRef::bind(&raw const (*__lhs)), (*__rhs))
    },
);
operators!(
    S,
    i32,
    multiplication = |__return, __lhs: RvalueRef<Const<S>>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(S::operator_mul_7(RvalueRef::bind(&(*__lhs)), (*__rhs)));
    },
);
operators!(
    S,
    i32,
    addition = |__return, __lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(S::operator_add_1(
            LvalueRef::bind(&raw mut (*__lhs)),
            (*__rhs),
        ));
    },
);
operators!(
    S,
    i32,
    addition = |__return, __lhs: LvalueRef<Volatile<S>>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(S::operator_add_3(
            LvalueRef::bind(&raw mut (*__lhs)),
            (*__rhs),
        ));
    },
);
operators!(
    S,
    i32,
    subtraction = |__return, __lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(S::operator_sub_4(
            LvalueRef::bind(&raw mut (*__lhs)),
            (*__rhs),
        ));
    },
);
operators!(
    S,
    i32,
    subtraction = |__return, __lhs: RvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        __return.write(S::operator_sub_5(RvalueRef::bind(&mut (*__lhs)), (*__rhs)));
    },
);
operators!(
    S,
    i32,
    subscripting = |__lhs: LvalueRef<S>, __rhs: LvalueRef<Const<i32>>| -> i32 {
        S::operator_index_8(LvalueRef::bind(&raw mut (*__lhs)), (*__rhs))
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 10 };
    let cs: S = S { v: 10 };
    let mut vs: S = S { v: 10 };
    assert!(((S::operator_add_1(LvalueRef::bind(&raw mut s), 1,)) == (11)));
    assert!(((S::operator_add_2(LvalueRef::bind(&raw const cs), 1,)) == (12)));
    assert!(((S::operator_add_3(LvalueRef::bind(&raw mut vs), 1,)) == (13)));
    assert!(((S::operator_sub_4(LvalueRef::bind(&raw mut s), 1,)) == (9)));
    {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        assert!(
            ((S::operator_sub_5(
                RvalueRef::bind(&mut (*(temporary!(__tmp_0 = S { v: 10 })))),
                1,
            )) == (8))
        )
    };
    assert!(((S::operator_mul_6(LvalueRef::bind(&raw const s), 3,)) == (30)));
    assert!(((S::operator_mul_6(LvalueRef::bind(&raw const cs), 3,)) == (30)));
    {
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        assert!(
            ((S::operator_mul_7(RvalueRef::bind(&(*(temporary!(__tmp_1 = S { v: 10 })))), 3,))
                == (60))
        )
    };
    assert!(((S::operator_index_8(LvalueRef::bind(&raw mut s), 2,)) == (12)));
    assert!(((S::operator_index_9(LvalueRef::bind(&raw const cs), 2,)) == (112)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
