#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        u: LvalueRef<p1_template_constructor_from_own_type_Probe>,
    ) {
        let u = (u.as_ptr() as *mut p1_template_constructor_from_own_type_Probe);
        (&raw mut (*this).value).write((((*u).value) + (1)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2_1, LvalueRef<p1_template_constructor_from_own_type_Probe >)]
pub struct p1_template_constructor_from_own_type_Probe {
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
pub unsafe fn test_0() {
    object!(
        probe,
        p1_template_constructor_from_own_type_Probe::constructor_1(22)
    );
    object!(
        converted,
        p1_template_constructor_from_own_type_Probe::constructor_2_1(LvalueRef::bind(&mut probe))
    );
    assert!(((converted.value) == (23)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p1_implicit_conversion_by_constructor_Meters {
    pub value: i32,
}
impl p1_implicit_conversion_by_constructor_Meters {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
pub unsafe fn test_1() {
    object!(
        m,
        p1_implicit_conversion_by_constructor_Meters::constructor_1(5)
    );
    assert!(((m.value) == (5)));
    let mut source: (i32, i32) = ((3), (4));
    object!(
        copied,
        ((p1_implicit_conversion_by_constructor_Meters, i64)),
        |copied| {
            {
                let (__return, (__arg0,)) =
                    (&raw mut (*(copied)).0, ((&(source).0).bind_lvalue_const(),));
                let __arg0 = (__arg0.as_ptr() as *const i32);
                p1_implicit_conversion_by_constructor_Meters::constructor_1(__return, (*__arg0));
            };
            {
                let (__return, (__arg0,)) =
                    (&raw mut (*(copied)).1, ((&(source).1).bind_lvalue_const(),));
                let __arg0 = (__arg0.as_ptr() as *const i32);
                __return.write(((*__arg0) as i64));
            };
        }
    );
    assert!(
        ((((*(((&raw const (*(&mut copied
            as *const (p1_implicit_conversion_by_constructor_Meters, i64)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut p1_implicit_conversion_by_constructor_Meters))
            .value)
            == (3))
            && ((*(((&raw const (*(&mut copied
                as *const (p1_implicit_conversion_by_constructor_Meters, i64)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i64))
                == (4_i64)))
    );
    object!(
        moved,
        ((p1_implicit_conversion_by_constructor_Meters, i64)),
        |moved| {
            temporary!(__tmp_1: (i32, i32) = ZeroInitialization::zero_init());
            match ((temporary!(__tmp_1 = ((6), (7))) as *mut (i32, i32)),) {
                (__tmp_0,) => {
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(moved)).0, ((&mut (*__tmp_0).0).bind_rvalue(),));
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        p1_implicit_conversion_by_constructor_Meters::constructor_1(
                            __return,
                            (*__arg0),
                        );
                    };
                    {
                        let (__return, (__arg0,)) =
                            (&raw mut (*(moved)).1, ((&mut (*__tmp_0).1).bind_rvalue(),));
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        __return.write(((*__arg0) as i64));
                    };
                }
            }
        }
    );
    assert!(
        ((((*(((&raw const (*(&mut moved
            as *const (p1_implicit_conversion_by_constructor_Meters, i64)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut p1_implicit_conversion_by_constructor_Meters))
            .value)
            == (6))
            && ((*(((&raw const (*(&mut moved
                as *const (p1_implicit_conversion_by_constructor_Meters, i64)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i64))
                == (7_i64)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p2_explicit_constructor_Celsius {
    pub degrees: i32,
}
impl p2_explicit_constructor_Celsius {
    pub unsafe fn constructor_1(this: *mut Self, mut d: i32) {
        (&raw mut (*this).degrees).write(d);
    }
}
pub unsafe fn test_2() {
    object!(direct, p2_explicit_constructor_Celsius::constructor_1(3));
    assert!(((direct.degrees) == (3)));
    object!(cast, p2_explicit_constructor_Celsius::constructor_1(4));
    assert!(((cast.degrees) == (4)));
    object!(
        converted,
        ((p2_explicit_constructor_Celsius, i32)),
        |converted| {
            temporary!(__tmp_3: (i32, i32) = ZeroInitialization::zero_init());
            match ((temporary!(__tmp_3 = ((5), (6))) as *mut (i32, i32)),) {
                (__tmp_2,) => {
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(converted)).0,
                            ((&mut (*__tmp_2).0).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        p2_explicit_constructor_Celsius::constructor_1(__return, (*__arg0));
                    };
                    {
                        let (__return, (__arg0,)) = (
                            &raw mut (*(converted)).1,
                            ((&mut (*__tmp_2).1).bind_rvalue(),),
                        );
                        let __arg0 = (__arg0.as_ptr() as *mut i32);
                        __return.write((*__arg0));
                    };
                }
            }
        }
    );
    assert!(
        ((((*(((&raw const (*(&mut converted as *const (p2_explicit_constructor_Celsius, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut p2_explicit_constructor_Celsius))
            .degrees) == (5))
            && ((*(((&raw const (*(&mut converted
                as *const (p2_explicit_constructor_Celsius, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (6)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_explicit_constructor_and_conversion_function_Source {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source >>)]
#[constructor(constructor_2, i32)]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    pub from: i32,
}
impl p2_explicit_constructor_and_conversion_function_Target {
    pub unsafe fn constructor_1(
        this: *mut Self,
        _a0: LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p2_explicit_constructor_and_conversion_function_Source);
        (&raw mut (*this).from).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut f: i32) {
        (&raw mut (*this).from).write(f);
    }
}
impl p2_explicit_constructor_and_conversion_function_Source {
    pub unsafe fn to_p2_explicit_constructor_and_conversion_function_Target(
        this: LvalueRef<Const<Self>>,
    ) -> p2_explicit_constructor_and_conversion_function_Target {
        let this = (this.as_ptr() as *const p2_explicit_constructor_and_conversion_function_Source);
        return {
            let mut __v: p2_explicit_constructor_and_conversion_function_Target =
                ZeroInitialization::zero_init();
            p2_explicit_constructor_and_conversion_function_Target::constructor_2(&raw mut __v, 2);
            __v
        };
    }
}
pub unsafe fn test_3() {
    let mut source: p2_explicit_constructor_and_conversion_function_Source =
        p2_explicit_constructor_and_conversion_function_Source { value: 0 };
    object!(
        direct,
        p2_explicit_constructor_and_conversion_function_Target::constructor_1(LvalueRef::bind(
            &source
        ))
    );
    assert!(((direct.from) == (1)));
    let mut copied : p2_explicit_constructor_and_conversion_function_Target = p2_explicit_constructor_and_conversion_function_Source :: to_p2_explicit_constructor_and_conversion_function_Target ( LvalueRef::bind(&raw const source ) , ) ;
    assert!(((copied.from) == (2)));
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
    test_2();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
