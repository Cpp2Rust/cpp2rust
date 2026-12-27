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
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        if (((*this).v) < ((*o).v)) {
            return (libcc2rs::STRONG_ORDERING_LESS);
        }
        if (((*this).v) > ((*o).v)) {
            return (libcc2rs::STRONG_ORDERING_GREATER);
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) == ((*o).v));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Defaulted {
    pub n: i32,
}
impl Defaulted {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Defaulted>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const Defaulted);
        let _a0 = (_a0.as_ptr() as *const Defaulted);
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).n), &((*_a0).n)));
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Defaulted>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Defaulted);
        let _a0 = (_a0.as_ptr() as *const Defaulted);
        return (((*this).n) == ((*_a0).n));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Descending {
    pub n: i32,
}
impl Descending {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Descending>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const Descending);
        let o = (o.as_ptr() as *const Descending);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*o).n), &((*this).n)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Descending>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Descending);
        let o = (o.as_ptr() as *const Descending);
        return (((*this).n) == ((*o).n));
    }
}
pub unsafe fn min_max_three_way_0() {
    let mut a: Defaulted = Defaulted { n: 1 };
    let mut b: Defaulted = Defaulted { n: 2 };
    assert!(
        ((((*{
            let __a: *const _ = (&mut a);
            let __b: *const _ = (&mut b);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .n) == (2))
            && (((*{
                let __a: *const _ = (&mut a);
                let __b: *const _ = (&mut b);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .n) == (1)))
    );
    let mut c: Descending = Descending { n: 1 };
    let mut d: Descending = Descending { n: 2 };
    assert!(
        ((((*{
            let __a: *const _ = (&mut c);
            let __b: *const _ = (&mut d);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .n) == (1))
            && (((*{
                let __a: *const _ = (&mut c);
                let __b: *const _ = (&mut d);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .n) == (2)))
    );
    let mut e: [Descending; 2] = ([Descending { n: 1 }, Descending { n: 2 }]);
    let mut f: [Descending; 2] = ([Descending { n: 1 }, Descending { n: 3 }]);
    assert!(
        ((((&(*{
            let __a: *const _ = (&mut e);
            let __b: *const _ = (&mut f);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }))[(1_usize)]
            .n)
            == (2))
            && (((&(*{
                let __a: *const _ = (&mut e);
                let __b: *const _ = (&mut f);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }))[(1_usize)]
                .n)
                == (3)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    assert!(
        (libcc2rs::is_lt((S::operator_cmp(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))))
    );
    assert!(
        (libcc2rs::is_gt((S::operator_cmp(LvalueRef::bind(&raw const b), LvalueRef::bind(&a),))))
    );
    assert!(
        (libcc2rs::is_lteq((S::operator_cmp(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))))
    );
    assert!(
        (libcc2rs::is_gteq((S::operator_cmp(LvalueRef::bind(&raw const b), LvalueRef::bind(&a),))))
    );
    assert!((!(S::operator_eq(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (S::operator_cmp(LvalueRef::bind(&raw const a), LvalueRef::bind(&b))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    min_max_three_way_0();
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Defaulted {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl ThreeWayComparable for Descending {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) -> libcc2rs::StrongOrdering {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterResult = bool;
    unsafe fn greater(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_gt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lteq(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_gteq(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(!(Self::operator_eq(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
