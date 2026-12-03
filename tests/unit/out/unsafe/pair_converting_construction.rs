extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct Celsius {
    pub degrees: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Celsius {
    unsafe fn constructor(this: *mut Self, (mut d,): (i32,)) {
        (&raw mut (*this).degrees).write(d);
    }
}
impl ConvertibleToUnsafe<Celsius> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Celsius {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Celsius> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Celsius {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Celsius> for RvalueRefUnsafe<i32> {}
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
pub struct Meters {
    pub value: i32,
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut i32) {
        let this = this.as_ptr() as *mut Meters;
        to.write((*this).value);
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut bool) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut i8) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut u8) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut i16) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut u16) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut u32) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut i64) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut u64) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut i128) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut u128) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut isize) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut usize) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut f32) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<Meters>>> for Meters {}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<Meters>>> for Meters {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Meters>>, to: *mut f64) {
        unsafe {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<Meters>>> for Meters {}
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
pub struct Label {
    pub id: i32,
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Celsius>>,)> for Label {
    unsafe fn constructor(this: *mut Self, (c,): (LvalueRefUnsafe<Const<Celsius>>,)) {
        let c = (c.as_ptr() as *const Celsius);
        (&raw mut (*this).id).write((*c).degrees);
    }
}
impl ConvertibleToUnsafe<Label> for LvalueRefUnsafe<Const<Celsius>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Celsius>,)> for Label {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Celsius>,)) {
        unsafe {
            <Label as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Celsius>>,)>>::constructor(
                this,
                (src.into(),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Label> for RvalueRefUnsafe<Celsius> {}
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
pub struct Owner {
    pub taken: i32,
    pub copied: i32,
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Celsius>>,)> for Owner {
    unsafe fn constructor(this: *mut Self, (c,): (LvalueRefUnsafe<Const<Celsius>>,)) {
        let c = (c.as_ptr() as *const Celsius);
        (&raw mut (*this).taken).write(0);
        (&raw mut (*this).copied).write((*c).degrees);
    }
}
impl ConvertibleToUnsafe<Owner> for LvalueRefUnsafe<Const<Celsius>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Celsius>,)> for Owner {
    unsafe fn constructor(this: *mut Self, (c,): (RvalueRefUnsafe<Celsius>,)) {
        let c = (c.as_ptr() as *mut Celsius);
        (&raw mut (*this).taken).write((*c).degrees);
        (&raw mut (*this).copied).write(0);
    }
}
impl ConvertibleToUnsafe<Owner> for RvalueRefUnsafe<Celsius> {}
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
pub struct Holder {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(Celsius,)> for Holder {
    unsafe fn constructor(this: *mut Self, (mut c,): (Celsius,)) {
        (&raw mut (*this).value).write(c.degrees);
    }
}
impl ConvertibleToUnsafe<Holder> for Celsius {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Celsius>>,)> for Holder {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Celsius>>,)) {
        unsafe {
            <Holder as ConstructibleFromUnsafe<(Celsius,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Holder> for LvalueRefUnsafe<Const<Celsius>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Celsius>,)> for Holder {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Celsius>,)) {
        unsafe {
            <Holder as ConstructibleFromUnsafe<(Celsius,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Holder> for RvalueRefUnsafe<Celsius> {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Fallback {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Fallback {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConvertibleToUnsafe<Fallback> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Fallback {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Fallback as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Fallback> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Fallback {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Fallback as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Fallback> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<()> for Fallback {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            <Fallback as ConstructibleFromUnsafe<(i32,)>>::constructor(this, (-1_i32,));
        }
    }
}
impl Default for Fallback {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Fallback = <Fallback>::zero_init();
                <Fallback as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (-1_i32,));
                __v
            }
        }
    }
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
pub struct Counter {
    pub hits: i32,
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
pub struct Observer {
    pub seen: i32,
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Counter>,)> for Observer {
    unsafe fn constructor(this: *mut Self, (c,): (LvalueRefUnsafe<Counter>,)) {
        let c = (c.as_ptr() as *mut Counter);
        (&raw mut (*this).seen).write((*c).hits);
        (*c).hits.postfix_inc();
    }
}
impl ConvertibleToUnsafe<Observer> for LvalueRefUnsafe<Counter> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Celsius>>,)> for Tag {
    unsafe fn constructor(this: *mut Self, (u,): (LvalueRefUnsafe<Const<Celsius>>,)) {
        let u = (u.as_ptr() as *const Celsius);
        (&raw mut (*this).code).write((((*u).degrees) + (100)));
    }
}
impl ConvertibleToUnsafe<Tag> for LvalueRefUnsafe<Const<Celsius>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Celsius>,)> for Tag {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Celsius>,)) {
        unsafe {
            <Tag as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Celsius>>,)>>::constructor(
                this,
                (src.into(),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Tag> for RvalueRefUnsafe<Celsius> {}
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
pub struct Tag {
    pub code: i32,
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
pub struct Name {
    pub len: i32,
}
impl ConstructibleFromUnsafe<(*const libc::c_char,)> for Name {
    unsafe fn constructor(this: *mut Self, (mut s,): (*const libc::c_char,)) {
        (&raw mut (*this).len).write(0);
        'loop_: while ((*s.offset(((*this).len) as isize)) != 0) {
            (*this).len.prefix_inc();
        }
    }
}
impl ConvertibleToUnsafe<Name> for *const libc::c_char {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<*const libc::c_char>>,)> for Name {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<*const libc::c_char>>,)) {
        unsafe {
            <Name as ConstructibleFromUnsafe<(*const libc::c_char,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Name> for LvalueRefUnsafe<Const<*const libc::c_char>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<*const libc::c_char>,)> for Name {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<*const libc::c_char>,)) {
        unsafe {
            <Name as ConstructibleFromUnsafe<(*const libc::c_char,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Name> for RvalueRefUnsafe<*const libc::c_char> {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut widened: (i64, u32) = ((-1_i32 as i64), 2_u32);
    assert!(((widened.0) == (-1_i64)));
    assert!(((widened.1) == (2_u32)));
    let mut from_ints: (Celsius, Celsius) = (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (2,));
            __v
        },
    );
    assert!(((from_ints.0.degrees) == (1)));
    assert!(((from_ints.1.degrees) == (2)));
    let mut m: Meters = Meters { value: 7 };
    let mut from_operators: (i32, i64) = (
        {
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(LvalueRefUnsafe::bind(&mut m), &raw mut __v);
            __v
        },
        ({
            let mut __v: i32 = 0_i32;
            Meters::conversion_function(LvalueRefUnsafe::bind(&mut m), &raw mut __v);
            __v
        } as i64),
    );
    assert!(((from_operators.0) == (7)));
    assert!(((from_operators.1) == (7_i64)));
    let mut from_moved_pair: (i64, f64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_0,) => {
            object_unsafe!(
                __first,
                i64,
                (RvalueRefUnsafe<i32>,),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),)
            );
            object_unsafe!(
                __second,
                f64,
                (RvalueRefUnsafe<i32>,),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).1),)
            );
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!(((from_moved_pair.0) == (3_i64)));
    assert!(((from_moved_pair.1) == (4_f64)));
    let mut ints: (i32, i32) = (5, 6);
    let mut from_copied_pair: (Celsius, i64) = {
        object_unsafe!(
            __first,
            Celsius,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.0),)
        );
        object_unsafe!(
            __second,
            i64,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.1),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_copied_pair.0.degrees) == (5)));
    assert!(((from_copied_pair.1) == (6_i64)));
    let mut meters: (Meters, Meters) = ((Meters { value: 8 }), (Meters { value: 9 }));
    let mut from_operator_pair: (i32, i32) = {
        object_unsafe!(
            __first,
            i32,
            (LvalueRefUnsafe<Const<Meters>>,),
            (LvalueRefUnsafe::<Const<Meters>>::bind(&raw const meters.0),)
        );
        object_unsafe!(
            __second,
            i32,
            (LvalueRefUnsafe<Const<Meters>>,),
            (LvalueRefUnsafe::<Const<Meters>>::bind(&raw const meters.1),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_operator_pair.0) == (8)));
    assert!(((from_operator_pair.1) == (9)));
    let mut celsius: (Celsius, Celsius) = (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (10,));
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (11,));
            __v
        },
    );
    let mut from_record_pair: (Label, Owner) = {
        object_unsafe!(
            __first,
            Label,
            (LvalueRefUnsafe<Const<Celsius>>,),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0
            ),)
        );
        object_unsafe!(
            __second,
            Owner,
            (LvalueRefUnsafe<Const<Celsius>>,),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.1
            ),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_record_pair.0.id) == (10)));
    assert!(((from_record_pair.1.copied) == (11)));
    assert!(((from_record_pair.1.taken) == (0)));
    let mut from_moved_record_pair: (Label, Owner) = match ((&mut (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (12,));
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (13,));
            __v
        },
    ) as *mut (Celsius, Celsius)),)
    {
        (__tmp_1,) => {
            object_unsafe!(
                __first,
                Label,
                (RvalueRefUnsafe<Celsius>,),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_1).0),)
            );
            object_unsafe!(
                __second,
                Owner,
                (RvalueRefUnsafe<Celsius>,),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_1).1),)
            );
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!(((from_moved_record_pair.0.id) == (12)));
    assert!(((from_moved_record_pair.1.taken) == (13)));
    assert!(((from_moved_record_pair.1.copied) == (0)));
    let mut from_by_value_pair: (Holder, Holder) = {
        object_unsafe!(
            __first,
            Holder,
            (LvalueRefUnsafe<Const<Celsius>>,),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0
            ),)
        );
        object_unsafe!(
            __second,
            Holder,
            (LvalueRefUnsafe<Const<Celsius>>,),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.1
            ),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_by_value_pair.0.value) == (10)));
    assert!(((from_by_value_pair.1.value) == (11)));
    let mut from_moved_by_value_pair: (Holder, Holder) = match ((&mut (
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (14,));
            __v
        },
        {
            let mut __v: Celsius = <Celsius>::zero_init();
            <Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (15,));
            __v
        },
    ) as *mut (Celsius, Celsius)),)
    {
        (__tmp_2,) => {
            object_unsafe!(
                __first,
                Holder,
                (RvalueRefUnsafe<Celsius>,),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_2).0),)
            );
            object_unsafe!(
                __second,
                Holder,
                (RvalueRefUnsafe<Celsius>,),
                (RvalueRefUnsafe::<Celsius>::bind(&raw mut (*__tmp_2).1),)
            );
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!(((from_moved_by_value_pair.0.value) == (14)));
    assert!(((from_moved_by_value_pair.1.value) == (15)));
    object_unsafe!(defaulted, Fallback, (i32,), (-1_i32,));
    assert!(((defaulted.value) == (-1_i32)));
    let mut from_defaulted_ctor: (Fallback, i64) = {
        object_unsafe!(
            __first,
            Fallback,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.0),)
        );
        object_unsafe!(
            __second,
            i64,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const ints.1),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_defaulted_ctor.0.value) == (5)));
    assert!(((from_defaulted_ctor.1) == (6_i64)));
    let mut counter: Counter = Counter { hits: 3 };
    let mut forwarded_mutable_ref: (Observer, i32) = (
        {
            let mut __v: Observer = <Observer>::zero_init();
            <Observer as ConstructibleFromUnsafe<(LvalueRefUnsafe<Counter>,)>>::constructor(
                &raw mut __v,
                (LvalueRefUnsafe::bind(&mut counter),),
            );
            __v
        },
        0,
    );
    assert!(((forwarded_mutable_ref.0.seen) == (3)));
    assert!(((counter.hits) == (4)));
    let mut from_template_ctor: (Tag, Tag) = {
        object_unsafe!(
            __first,
            Tag,
            (LvalueRefUnsafe<Const<Celsius>>,),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.0
            ),)
        );
        object_unsafe!(
            __second,
            Tag,
            (LvalueRefUnsafe<Const<Celsius>>,),
            (LvalueRefUnsafe::<Const<Celsius>>::bind(
                &raw const celsius.1
            ),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((from_template_ctor.0.code) == (110)));
    assert!(((from_template_ctor.1.code) == (111)));
    object_unsafe!(lvalue_source, Celsius, (i32,), (16,));
    object_unsafe!(moved_source, Celsius, (i32,), (17,));
    let mut forwarded_records: (Label, Owner) = (
        {
            let mut __v: Label = <Label>::zero_init();
            <Label as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Celsius>>,)>>::constructor(
                &raw mut __v,
                (LvalueRefUnsafe::bind(&lvalue_source),),
            );
            __v
        },
        {
            let mut __v: Owner = <Owner>::zero_init();
            <Owner as ConstructibleFromUnsafe<(RvalueRefUnsafe<Celsius>,)>>::constructor(
                &raw mut __v,
                (RvalueRefUnsafe::bind(&mut moved_source),),
            );
            __v
        },
    );
    assert!(((forwarded_records.0.id) == (16)));
    assert!(((forwarded_records.1.taken) == (17)));
    assert!(((forwarded_records.1.copied) == (0)));
    let mut from_string_literals: (Name, Name) = (
        {
            let mut __v: Name = <Name>::zero_init();
            <Name as ConstructibleFromUnsafe<(*const libc::c_char,)>>::constructor(
                &raw mut __v,
                (c"ab".as_ptr(),),
            );
            __v
        },
        {
            let mut __v: Name = <Name>::zero_init();
            <Name as ConstructibleFromUnsafe<(*const libc::c_char,)>>::constructor(
                &raw mut __v,
                (c"cde".as_ptr(),),
            );
            __v
        },
    );
    assert!(((from_string_literals.0.len) == (2)));
    assert!(((from_string_literals.1.len) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
