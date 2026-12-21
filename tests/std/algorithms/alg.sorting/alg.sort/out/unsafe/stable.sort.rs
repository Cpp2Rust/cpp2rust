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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_function_pointer_Item {
    pub key: i32,
    pub payload: i32,
}
pub unsafe fn by_key_0(
    a: LvalueRef<Const<p4_function_pointer_Item>>,
    b: LvalueRef<Const<p4_function_pointer_Item>>,
) -> bool {
    let a = (a.as_ptr() as *const p4_function_pointer_Item);
    let b = (b.as_ptr() as *const p4_function_pointer_Item);
    return (((*a).key) < ((*b).key));
}
pub unsafe fn test_1() {
    object!(v, (CxxVector<p4_function_pointer_Item>), |v| {
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p4_function_pointer_Item { key: 3, payload: 0 },
                    p4_function_pointer_Item { key: 1, payload: 1 },
                    p4_function_pointer_Item { key: 3, payload: 2 },
                    p4_function_pointer_Item { key: 2, payload: 3 },
                    p4_function_pointer_Item { key: 1, payload: 4 },
                ]) as *const p4_function_pointer_Item),
                5,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_0: RandomAccessIterator<p4_function_pointer_Item> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<p4_function_pointer_Item> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (&mut (Some(
                by_key_0
                    as unsafe fn(
                        LvalueRef<Const<p4_function_pointer_Item>>,
                        LvalueRef<Const<p4_function_pointer_Item>>,
                    ) -> bool,
            )))
                .bind_parameter_object(),
        )
    };
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
            as *mut p4_function_pointer_Item))
            .key)
            == (1))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut p4_function_pointer_Item))
                .payload)
                == (1)))
    );
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
            as *mut p4_function_pointer_Item))
            .key)
            == (1))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                as *mut p4_function_pointer_Item))
                .payload)
                == (4)))
    );
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr()
            as *mut p4_function_pointer_Item))
            .key)
            == (2))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr()
                as *mut p4_function_pointer_Item))
                .payload)
                == (3)))
    );
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (3_usize))).as_ptr()
            as *mut p4_function_pointer_Item))
            .key)
            == (3))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (3_usize))).as_ptr()
                as *mut p4_function_pointer_Item))
                .payload)
                == (0)))
    );
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (4_usize))).as_ptr()
            as *mut p4_function_pointer_Item))
            .key)
            == (3))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (4_usize))).as_ptr()
                as *mut p4_function_pointer_Item))
                .payload)
                == (2)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_function_object_Descending {}
impl p4_function_object_Descending {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p4_function_object_Descending);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) > (*b));
    }
}
pub unsafe fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([2, 5, 1, 4, 3,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_3,
                (&raw mut __tmp_3).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (&mut (<p4_function_object_Descending>::default())).bind_parameter_object(),
        )
    };
    assert!(
        ((((((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (5))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (4)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()) == (3)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).read()) == (2)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (4_usize)).read()) == (1)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_int_result_ByRemainder {
    pub divisor: i32,
}
impl p4_int_result_ByRemainder {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const p4_int_result_ByRemainder);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((((*a) % ((*this).divisor)) < ((*b) % ((*this).divisor))) as i32);
    }
}
pub unsafe fn test_3() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([5, 3, 4, 6, 7,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_4,
                (&raw mut __tmp_4).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (&mut (p4_int_result_ByRemainder { divisor: 3 })).bind_parameter_object(),
        )
    };
    assert!(
        ((((((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (3))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (6)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()) == (4)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).read()) == (7)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (4_usize)).read()) == (5)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    return 0;
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_function_object_Descending {
    type InvocableResult = bool;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        Self::operator_call(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        )
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_int_result_ByRemainder {
    type InvocableResult = i32;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> i32 {
        let (args_1, args_2) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        Self::operator_call(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        )
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_function_pointer_Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_function_pointer_Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
