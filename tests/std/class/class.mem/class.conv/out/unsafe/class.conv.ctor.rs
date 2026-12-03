extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn construct_1(
        this: *mut Self,
        u: *mut p1_template_constructor_from_own_type_Probe,
    ) {
        (&raw mut (*this).value).write((((*u).value) + (1)));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(i32, construct_2, value)]
pub struct p1_template_constructor_from_own_type_Probe {
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn construct_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
pub unsafe fn test_0() {
    object_unsafe!(
        probe,
        p1_template_constructor_from_own_type_Probe::construct_2(22)
    );
    object_unsafe!(
        converted,
        p1_template_constructor_from_own_type_Probe::construct_1(&mut probe)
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
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(i32, construct, value)]
pub struct p1_implicit_conversion_by_constructor_Meters {
    pub value: i32,
}
impl p1_implicit_conversion_by_constructor_Meters {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.value).write(v);
    }
}
pub unsafe fn test_1() {
    let mut m: p1_implicit_conversion_by_constructor_Meters = {
        let mut __v: p1_implicit_conversion_by_constructor_Meters =
            <p1_implicit_conversion_by_constructor_Meters>::zero_init();
        p1_implicit_conversion_by_constructor_Meters::construct(&mut __v, 5);
        __v
    };
    assert!(((m.value) == (5)));
    let mut source: (i32, i32) = (3, 4);
    let mut copied: (p1_implicit_conversion_by_constructor_Meters, i64) = {
        let mut __first =
            std::mem::MaybeUninit::<p1_implicit_conversion_by_constructor_Meters>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__first.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.0),),
        );
        let mut __second = std::mem::MaybeUninit::<i64>::uninit();
        ConstructibleFromUnsafe::constructor(
            &mut *__second.as_mut_ptr(),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.1),),
        );
        (__first.assume_init(), __second.assume_init())
    };
    assert!(((copied.0.value) == (3)) && ((copied.1) == (4_i64)));
    let mut moved: (p1_implicit_conversion_by_constructor_Meters, i64) =
        match ((&mut (6, 7) as *mut (i32, i32)),) {
            (__tmp_0,) => {
                let mut __first =
                    std::mem::MaybeUninit::<p1_implicit_conversion_by_constructor_Meters>::uninit();
                ConstructibleFromUnsafe::constructor(
                    &mut *__first.as_mut_ptr(),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),),
                );
                let mut __second = std::mem::MaybeUninit::<i64>::uninit();
                ConstructibleFromUnsafe::constructor(
                    &mut *__second.as_mut_ptr(),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).1),),
                );
                (__first.assume_init(), __second.assume_init())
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
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(i32, construct, value, explicit)]
pub struct p2_explicit_constructor_Celsius {
    pub degrees: i32,
}
impl p2_explicit_constructor_Celsius {
    pub unsafe fn construct(&mut self, mut d: i32) {
        (&raw mut self.degrees).write(d);
    }
}
pub unsafe fn test_2() {
    object_unsafe!(direct, p2_explicit_constructor_Celsius(3));
    assert!(((direct.degrees) == (3)));
    let mut cast: p2_explicit_constructor_Celsius = {
        let mut __v: p2_explicit_constructor_Celsius =
            <p2_explicit_constructor_Celsius>::zero_init();
        p2_explicit_constructor_Celsius::construct(&mut __v, 4);
        __v
    };
    assert!(((cast.degrees) == (4)));
    let mut converted: (p2_explicit_constructor_Celsius, i32) =
        match ((&mut (5, 6) as *mut (i32, i32)),) {
            (__tmp_1,) => {
                let mut __first =
                    std::mem::MaybeUninit::<p2_explicit_constructor_Celsius>::uninit();
                ConstructibleFromUnsafe::constructor(
                    &mut *__first.as_mut_ptr(),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).0),),
                );
                let mut __second = std::mem::MaybeUninit::<i32>::uninit();
                ConstructibleFromUnsafe::constructor(
                    &mut *__second.as_mut_ptr(),
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).1),),
                );
                (__first.assume_init(), __second.assume_init())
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
    ConstructibleFromUnsafe,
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
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(
    p2_explicit_constructor_and_conversion_function_Source,
    construct_1,
    ptr,
    explicit
)]
#[constructible_from(i32, construct_2, value)]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    pub from: i32,
}
impl p2_explicit_constructor_and_conversion_function_Target {
    pub unsafe fn construct_1(
        &mut self,
        _a0: *const p2_explicit_constructor_and_conversion_function_Source,
    ) {
        (&raw mut self.from).write(1);
    }
    pub unsafe fn construct_2(&mut self, mut f: i32) {
        (&raw mut self.from).write(f);
    }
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
        let this = unsafe {
            &*(this.as_ptr() as *const p2_explicit_constructor_and_conversion_function_Source)
        };
        p2_explicit_constructor_and_conversion_function_Target::construct_2(&mut *to, 2);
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
        p2_explicit_constructor_and_conversion_function_Target::construct_1(&source)
    );
    assert!(((direct.from) == (1)));
    let mut copied: p2_explicit_constructor_and_conversion_function_Target = {
        let mut __v: p2_explicit_constructor_and_conversion_function_Target =
            <p2_explicit_constructor_and_conversion_function_Target>::default();
        p2_explicit_constructor_and_conversion_function_Source::conversion_function(
            LvalueRefUnsafe::bind(&mut source),
            &mut __v,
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
