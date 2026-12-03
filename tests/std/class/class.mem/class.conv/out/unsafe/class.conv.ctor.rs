extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<p1_template_constructor_from_own_type_Probe>,)>
    for p1_template_constructor_from_own_type_Probe
{
    unsafe fn constructor(
        this: *mut Self,
        (u,): (LvalueRefUnsafe<p1_template_constructor_from_own_type_Probe>,),
    ) {
        let u = (u.as_ptr() as *mut p1_template_constructor_from_own_type_Probe);
        (&raw mut (*this).value).write((((*u).value) + (1)));
    }
}
impl ConvertibleToUnsafe<p1_template_constructor_from_own_type_Probe>
    for LvalueRefUnsafe<p1_template_constructor_from_own_type_Probe>
{
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p1_template_constructor_from_own_type_Probe {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_template_constructor_from_own_type_Probe {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConvertibleToUnsafe<p1_template_constructor_from_own_type_Probe> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p1_template_constructor_from_own_type_Probe
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p1_template_constructor_from_own_type_Probe as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p1_template_constructor_from_own_type_Probe>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p1_template_constructor_from_own_type_Probe
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p1_template_constructor_from_own_type_Probe as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p1_template_constructor_from_own_type_Probe> for RvalueRefUnsafe<i32> {}
pub unsafe fn test_0() {
    object_unsafe!(
        probe,
        p1_template_constructor_from_own_type_Probe,
        (i32,),
        (22,)
    );
    object_unsafe!(
        converted,
        p1_template_constructor_from_own_type_Probe,
        (LvalueRefUnsafe<p1_template_constructor_from_own_type_Probe>,),
        (LvalueRefUnsafe::bind(&mut probe),)
    );
    assert!(((converted.value) == (23)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p1_implicit_conversion_by_constructor_Meters {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_implicit_conversion_by_constructor_Meters {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConvertibleToUnsafe<p1_implicit_conversion_by_constructor_Meters> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p1_implicit_conversion_by_constructor_Meters
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p1_implicit_conversion_by_constructor_Meters as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p1_implicit_conversion_by_constructor_Meters>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p1_implicit_conversion_by_constructor_Meters
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p1_implicit_conversion_by_constructor_Meters as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p1_implicit_conversion_by_constructor_Meters> for RvalueRefUnsafe<i32> {}
pub unsafe fn test_1() {
    let mut m: p1_implicit_conversion_by_constructor_Meters = {
        let mut __v: p1_implicit_conversion_by_constructor_Meters =
            <p1_implicit_conversion_by_constructor_Meters>::zero_init();
        ConvertibleToUnsafe::convert(5, &raw mut __v);
        __v
    };
    assert!(((m.value) == (5)));
    let mut source: (i32, i32) = (3, 4);
    let mut copied: (p1_implicit_conversion_by_constructor_Meters, i64) = {
        object_unsafe!(
            __first,
            p1_implicit_conversion_by_constructor_Meters,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.0),)
        );
        object_unsafe!(
            __second,
            i64,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.1),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((copied.0.value) == (3)) && ((copied.1) == (4_i64)));
    let mut moved: (p1_implicit_conversion_by_constructor_Meters, i64) =
        match ((&mut (6, 7) as *mut (i32, i32)),) {
            (__tmp_0,) => {
                object_unsafe!(
                    __first,
                    p1_implicit_conversion_by_constructor_Meters,
                    (RvalueRefUnsafe<i32>,),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),)
                );
                object_unsafe!(
                    __second,
                    i64,
                    (RvalueRefUnsafe<i32>,),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).1),)
                );
                (
                    move_constructed_unsafe(&raw mut __first),
                    move_constructed_unsafe(&raw mut __second),
                )
            }
        };
    assert!(((moved.0.value) == (6)) && ((moved.1) == (7_i64)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p2_explicit_constructor_Celsius {
    pub degrees: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p2_explicit_constructor_Celsius {
    unsafe fn constructor(this: *mut Self, (mut d,): (i32,)) {
        (&raw mut (*this).degrees).write(d);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p2_explicit_constructor_Celsius {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p2_explicit_constructor_Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p2_explicit_constructor_Celsius {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p2_explicit_constructor_Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
pub unsafe fn test_2() {
    object_unsafe!(direct, p2_explicit_constructor_Celsius, (i32,), (3,));
    assert!(((direct.degrees) == (3)));
    let mut cast: p2_explicit_constructor_Celsius = {
        let mut __v: p2_explicit_constructor_Celsius =
            <p2_explicit_constructor_Celsius>::zero_init();
        <p2_explicit_constructor_Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(
            &raw mut __v,
            (4,),
        );
        __v
    };
    assert!(((cast.degrees) == (4)));
    let mut converted: (p2_explicit_constructor_Celsius, i32) =
        match ((&mut (5, 6) as *mut (i32, i32)),) {
            (__tmp_1,) => {
                object_unsafe!(
                    __first,
                    p2_explicit_constructor_Celsius,
                    (RvalueRefUnsafe<i32>,),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).0),)
                );
                object_unsafe!(
                    __second,
                    i32,
                    (RvalueRefUnsafe<i32>,),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).1),)
                );
                (
                    move_constructed_unsafe(&raw mut __first),
                    move_constructed_unsafe(&raw mut __second),
                )
            }
        };
    assert!(((converted.0.degrees) == (5)) && ((converted.1) == (6)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p2_explicit_constructor_and_conversion_function_Source {
    pub value: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    pub from: i32,
}
impl
    ConstructibleFromUnsafe<(
        LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    )> for p2_explicit_constructor_and_conversion_function_Target
{
    unsafe fn constructor(
        this: *mut Self,
        (_a0,): (LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,),
    ) {
        let _a0 = (_a0.as_ptr() as *const p2_explicit_constructor_and_conversion_function_Source);
        (&raw mut (*this).from).write(1);
    }
}
impl
    ConstructibleFromUnsafe<(
        RvalueRefUnsafe<p2_explicit_constructor_and_conversion_function_Source>,
    )> for p2_explicit_constructor_and_conversion_function_Target
{
    unsafe fn constructor(
        this: *mut Self,
        (src,): (RvalueRefUnsafe<p2_explicit_constructor_and_conversion_function_Source>,),
    ) {
        unsafe {
            <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFromUnsafe<(
                LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,
            )>>::constructor(this, (src.into(),))
        }
    }
}
impl ConstructibleFromUnsafe<(i32,)> for p2_explicit_constructor_and_conversion_function_Target {
    unsafe fn constructor(this: *mut Self, (mut f,): (i32,)) {
        (&raw mut (*this).from).write(f);
    }
}
impl ConvertibleToUnsafe<p2_explicit_constructor_and_conversion_function_Target> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p2_explicit_constructor_and_conversion_function_Target
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFromUnsafe<(
                i32,
            )>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p2_explicit_constructor_and_conversion_function_Target>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p2_explicit_constructor_and_conversion_function_Target
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFromUnsafe<(
                i32,
            )>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p2_explicit_constructor_and_conversion_function_Target>
    for RvalueRefUnsafe<i32>
{
}
impl
    ConversionFunctionUnsafe<
        p2_explicit_constructor_and_conversion_function_Target,
        LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    > for p2_explicit_constructor_and_conversion_function_Source
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,
        to: *mut p2_explicit_constructor_and_conversion_function_Target,
    ) {
        let this = this.as_ptr() as *mut p2_explicit_constructor_and_conversion_function_Source;
        <p2_explicit_constructor_and_conversion_function_Target as ConstructibleFromUnsafe<(
            i32,
        )>>::constructor(to, (2,));
        return;
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        p2_explicit_constructor_and_conversion_function_Target,
        LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    > for p2_explicit_constructor_and_conversion_function_Source
{
}
pub unsafe fn test_3() {
    let mut source: p2_explicit_constructor_and_conversion_function_Source =
        p2_explicit_constructor_and_conversion_function_Source { value: 0 };
    object_unsafe!(
        direct,
        p2_explicit_constructor_and_conversion_function_Target,
        (LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,),
        (LvalueRefUnsafe::bind(&source),)
    );
    assert!(((direct.from) == (1)));
    let mut copied: p2_explicit_constructor_and_conversion_function_Target = {
        let mut __v: p2_explicit_constructor_and_conversion_function_Target =
            <p2_explicit_constructor_and_conversion_function_Target>::default();
        p2_explicit_constructor_and_conversion_function_Source::conversion_function(
            LvalueRefUnsafe::bind(&mut source),
            &raw mut __v,
        );
        __v
    };
    assert!(((copied.from) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
