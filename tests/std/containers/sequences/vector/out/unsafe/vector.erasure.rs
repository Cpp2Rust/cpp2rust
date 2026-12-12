#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 1, 3, 1,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ((CxxVector::erase_value((&mut v).bind_lvalue(), (&mut (1)).bind_lvalue_const()))
            == (3_usize))
    );
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (2)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (3))
    );
    assert!(
        ((CxxVector::erase_value((&mut v).bind_lvalue(), (&mut (4)).bind_lvalue_const()))
            == (0_usize))
    );
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_erase_records_Item {
    pub key: i32,
    pub payload: i32,
}
impl p1_erase_records_Item {
    pub unsafe fn operator_eq(this: *const Self, other: *const p1_erase_records_Item) -> bool {
        return (((*this).key) == ((*other).key));
    }
}
operators!(
    p1_erase_records_Item,
    is_equal = |__lhs, __rhs| { p1_erase_records_Item::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal =
        |__lhs, __rhs| { !(p1_erase_records_Item::operator_eq(&raw const (*__lhs), __rhs,)) },
);
pub unsafe fn test_1() {
    object!(v, (CxxVector<p1_erase_records_Item>), |v| {
        Constructor::constructor(
            (v),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p1_erase_records_Item {
                        key: 1,
                        payload: 10,
                    },
                    p1_erase_records_Item {
                        key: 2,
                        payload: 20,
                    },
                    p1_erase_records_Item {
                        key: 1,
                        payload: 30,
                    },
                    p1_erase_records_Item {
                        key: 3,
                        payload: 40,
                    },
                ]) as *const p1_erase_records_Item),
                4,
            )))
                .bind_parameter_object(),),
        )
    });
    assert!(
        ((CxxVector::erase_value(
            (&mut v).bind_lvalue(),
            (&mut (p1_erase_records_Item { key: 1, payload: 0 })).bind_lvalue_const()
        )) == (2_usize))
    );
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize)));
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).key) == (2))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).payload) == (20))
    );
    assert!(
        (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).key) == (3))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)).payload) == (40))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
impl
    Cpp17EqualityComparable<
        p1_erase_records_Item,
        LvalueRef<Const<p1_erase_records_Item>>,
        LvalueRef<Const<p1_erase_records_Item>>,
    > for p1_erase_records_Item
{
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRef<Const<p1_erase_records_Item>>,
        b: LvalueRef<Const<p1_erase_records_Item>>,
    ) {
        let a = (a.as_ptr() as *const p1_erase_records_Item);
        let b = (b.as_ptr() as *const p1_erase_records_Item);
        __return.write(p1_erase_records_Item::operator_eq(&raw const (*a), b));
    }
    unsafe fn is_equal(
        a: LvalueRef<Const<p1_erase_records_Item>>,
        b: LvalueRef<Const<p1_erase_records_Item>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p1_erase_records_Item);
        let b = (b.as_ptr() as *const p1_erase_records_Item);
        {
            temporary!(__tmp_0: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_0 = p1_erase_records_Item::operator_eq(&raw const (*a), b,));
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_0))
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
