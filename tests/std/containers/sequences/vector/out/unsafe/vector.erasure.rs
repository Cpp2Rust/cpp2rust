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
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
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
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (2)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (3)))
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_erase_records_Item {
    pub key: i32,
    pub payload: i32,
}
impl p1_erase_records_Item {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_erase_records_Item>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_erase_records_Item);
        let other = (other.as_ptr() as *const p1_erase_records_Item);
        return (((*this).key) == ((*other).key));
    }
}
pub unsafe fn test_1() {
    object!(v, (CxxVector<p1_erase_records_Item>), |v| {
        Constructor::construct(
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
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
            as *mut p1_erase_records_Item))
            .key)
            == (2))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut p1_erase_records_Item))
                .payload)
                == (20)))
    );
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
            as *mut p1_erase_records_Item))
            .key)
            == (3))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                as *mut p1_erase_records_Item))
                .payload)
                == (40)))
    );
}
pub unsafe fn is_odd_2(value: LvalueRef<Const<i32>>) -> bool {
    let value = (value.as_ptr() as *const i32);
    return (((*value) % (2)) != (0));
}
pub unsafe fn is_negative_3(mut value: i32) -> bool {
    return ((value) < (0));
}
pub unsafe fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ((CxxVector::erase_if(
            (&mut v).bind_lvalue(),
            (&mut (Some(is_odd_2 as unsafe fn(LvalueRef<Const<i32>>) -> bool)))
                .bind_parameter_object()
        )) == (3_usize))
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (2)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (4)))
    );
    assert!(
        ((CxxVector::erase_if(
            (&mut v).bind_lvalue(),
            (&mut (Some(is_negative_3 as unsafe fn(i32) -> bool))).bind_parameter_object()
        )) == (0_usize))
    );
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_erase_if_function_object_Item {
    pub key: i32,
    pub payload: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_erase_if_function_object_KeyIs {
    pub key: i32,
}
impl p2_erase_if_function_object_KeyIs {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        item: LvalueRef<Const<p2_erase_if_function_object_Item>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p2_erase_if_function_object_KeyIs);
        let item = (item.as_ptr() as *const p2_erase_if_function_object_Item);
        return (((*item).key) == ((*this).key));
    }
}
pub unsafe fn test_5() {
    object!(v, (CxxVector<p2_erase_if_function_object_Item>), |v| {
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p2_erase_if_function_object_Item {
                        key: 1,
                        payload: 10,
                    },
                    p2_erase_if_function_object_Item {
                        key: 2,
                        payload: 20,
                    },
                    p2_erase_if_function_object_Item {
                        key: 1,
                        payload: 30,
                    },
                    p2_erase_if_function_object_Item {
                        key: 3,
                        payload: 40,
                    },
                ]) as *const p2_erase_if_function_object_Item),
                4,
            )))
                .bind_parameter_object(),),
        )
    });
    assert!(
        ((CxxVector::erase_if(
            (&mut v).bind_lvalue(),
            (&mut (p2_erase_if_function_object_KeyIs { key: 1 })).bind_parameter_object()
        )) == (2_usize))
    );
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize)));
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
            as *mut p2_erase_if_function_object_Item))
            .key)
            == (2))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut p2_erase_if_function_object_Item))
                .payload)
                == (20)))
    );
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
            as *mut p2_erase_if_function_object_Item))
            .key)
            == (3))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                as *mut p2_erase_if_function_object_Item))
                .payload)
                == (40)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_erase_if_int_result_Remainder {
    pub divisor: i32,
}
impl p2_erase_if_int_result_Remainder {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, value: LvalueRef<i32>) -> i32 {
        let this = (this.as_ptr() as *const p2_erase_if_int_result_Remainder);
        let value = (value.as_ptr() as *mut i32);
        return ((*value) % ((*this).divisor));
    }
}
pub unsafe fn test_6() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([3, 4, 6, 7, 9,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ((CxxVector::erase_if(
            (&mut v).bind_lvalue(),
            (&mut (p2_erase_if_int_result_Remainder { divisor: 3 })).bind_parameter_object()
        )) == (2_usize))
    );
    assert!(
        (((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (3)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (6)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()) == (9)))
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
    test_4();
    test_5();
    test_6();
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p1_erase_records_Item
{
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
impl Invocable<(LvalueRef<p2_erase_if_function_object_Item>,)>
    for p2_erase_if_function_object_KeyIs
{
    type InvocableResult = bool;
    unsafe fn invoke(
        f: LvalueRef<Self>,
        __args: (LvalueRef<p2_erase_if_function_object_Item>,),
    ) -> bool {
        let (args,) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut p2_erase_if_function_object_Item);
        Self::operator_call(LvalueRef::bind(&raw const (*f)), LvalueRef::bind(args))
    }
}
impl Invocable<(LvalueRef<i32>,)> for p2_erase_if_int_result_Remainder {
    type InvocableResult = i32;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>,)) -> i32 {
        let (args,) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        Self::operator_call(LvalueRef::bind(&raw const (*f)), LvalueRef::bind(args))
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p1_erase_records_Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_erase_if_function_object_Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p1_erase_records_Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_erase_if_function_object_Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
