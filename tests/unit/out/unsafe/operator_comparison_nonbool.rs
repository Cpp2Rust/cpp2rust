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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct X {
    pub v: i32,
}
impl std::cmp::Ord for X {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if ((operator_lt_1(
                (*(self as *const Self)).clone(),
                (*(other as *const Self)).clone(),
            )) != 0)
            {
                std::cmp::Ordering::Less
            } else if ((operator_lt_1(
                (*(other as *const Self)).clone(),
                (*(self as *const Self)).clone(),
            )) != 0)
            {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for X {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for X {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            ((operator_eq_2(
                (*(self as *const Self)).clone(),
                (*(other as *const Self)).clone(),
            )) != 0)
        }
    }
}
impl std::cmp::Eq for X {}
pub unsafe fn operator_eq_2(mut a: X, mut b: X) -> i32 {
    return if ((a.v) == (b.v)) { 2 } else { 0 };
}
pub unsafe fn operator_ne_0(mut a: X, mut b: X) -> i32 {
    return if ((a.v) != (b.v)) { 3 } else { 0 };
}
pub unsafe fn operator_lt_1(mut a: X, mut b: X) -> i32 {
    return if ((a.v) < (b.v)) { 4 } else { 0 };
}
pub unsafe fn operator_gt_3(mut a: X, mut b: X) -> i32 {
    return if ((a.v) > (b.v)) { 5 } else { 0 };
}
pub unsafe fn operator_le_4(mut a: X, mut b: X) -> i32 {
    return if ((a.v) <= (b.v)) { 6 } else { 0 };
}
pub unsafe fn operator_ge_5(mut a: X, mut b: X) -> i32 {
    return if ((a.v) >= (b.v)) { 7 } else { 0 };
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
pub struct Result {
    pub r: i32,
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
pub struct Custom {
    pub v: i32,
}
impl Custom {
    pub unsafe fn operator_cmp(this: *const Self, o: *const Custom) -> Result {
        return Result {
            r: (((*this).v) - ((*o).v)),
        };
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
pub struct Mixed {
    pub v: i32,
}
impl Mixed {
    pub unsafe fn operator_cmp(this: *const Self, o: *const Mixed) -> Result {
        return Result {
            r: (((*this).v) - ((*o).v)),
        };
    }
    pub unsafe fn operator_lt(this: *const Self, o: *const Mixed) -> i32 {
        return if (((*this).v) < ((*o).v)) { 8 } else { 0 };
    }
    pub unsafe fn operator_eq(this: *const Self, o: *const Mixed) -> i32 {
        return if (((*this).v) == ((*o).v)) { 9 } else { 0 };
    }
}
impl std::cmp::Ord for Mixed {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if ((Mixed::operator_lt((self as *const Self), (other as *const Self))) != 0) {
                std::cmp::Ordering::Less
            } else if ((Mixed::operator_lt((other as *const Self), (self as *const Self))) != 0) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for Mixed {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Mixed {
    fn eq(&self, other: &Self) -> bool {
        unsafe { ((Mixed::operator_eq((self as *const Self), (other as *const Self))) != 0) }
    }
}
impl std::cmp::Eq for Mixed {}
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
pub struct MyBool {
    pub value: bool,
}
impl ConstructibleFromUnsafe<(bool,)> for MyBool {
    unsafe fn constructor(this: *mut Self, (mut v,): (bool,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<bool>>,)> for MyBool {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<bool>>,)) {
        unsafe {
            <MyBool as ConstructibleFromUnsafe<(bool,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<bool>,)> for MyBool {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<bool>,)) {
        unsafe {
            <MyBool as ConstructibleFromUnsafe<(bool,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut bool) {
        let this = this.as_ptr() as *mut MyBool;
        to.write((*this).value);
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut i8) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut u8) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut i16) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut u16) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut i32) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut u32) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut i64) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut u64) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut i128) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut u128) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut isize) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut usize) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut f32) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<MyBool>>> for MyBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<MyBool>>, to: *mut f64) {
        unsafe {
            let mut __v: bool = false;
            MyBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<MyBool>>> for MyBool {}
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
pub struct Boolish {
    pub v: i32,
}
impl std::cmp::Ord for Boolish {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if {
                let __cmp = operator_lt_6(
                    (*(self as *const Self)).clone(),
                    (*(other as *const Self)).clone(),
                );
                let mut __v: bool = false;
                MyBool::conversion_function(LvalueRefUnsafe::bind(&raw const __cmp), &raw mut __v);
                __v
            } {
                std::cmp::Ordering::Less
            } else if {
                let __cmp = operator_lt_6(
                    (*(other as *const Self)).clone(),
                    (*(self as *const Self)).clone(),
                );
                let mut __v: bool = false;
                MyBool::conversion_function(LvalueRefUnsafe::bind(&raw const __cmp), &raw mut __v);
                __v
            } {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for Boolish {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Boolish {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            {
                let __cmp = operator_eq_7(
                    (*(self as *const Self)).clone(),
                    (*(other as *const Self)).clone(),
                );
                let mut __v: bool = false;
                MyBool::conversion_function(LvalueRefUnsafe::bind(&raw const __cmp), &raw mut __v);
                __v
            }
        }
    }
}
impl std::cmp::Eq for Boolish {}
pub unsafe fn operator_eq_7(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = <MyBool>::zero_init();
        <MyBool as ConstructibleFromUnsafe<(bool,)>>::constructor(
            &raw mut __v,
            (((a.v) == (b.v)),),
        );
        __v
    };
}
pub unsafe fn operator_lt_6(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = <MyBool>::zero_init();
        <MyBool as ConstructibleFromUnsafe<(bool,)>>::constructor(&raw mut __v, (((a.v) < (b.v)),));
        __v
    };
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
pub struct RefBool {
    pub value: bool,
}
impl ConstructibleFromUnsafe<(bool,)> for RefBool {
    unsafe fn constructor(this: *mut Self, (mut v,): (bool,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<bool>>,)> for RefBool {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<bool>>,)) {
        unsafe {
            <RefBool as ConstructibleFromUnsafe<(bool,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<bool>,)> for RefBool {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<bool>,)) {
        unsafe {
            <RefBool as ConstructibleFromUnsafe<(bool,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut bool) {
        let this = this.as_ptr() as *mut RefBool;
        to.write((*this).value);
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut i8) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut u8) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut i16) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut u16) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut i32) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut u32) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut i64) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut u64) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut i128) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut u128) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut isize) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut usize) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut f32) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<RefBool>>> for RefBool {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<RefBool>>, to: *mut f64) {
        unsafe {
            let mut __v: bool = false;
            RefBool::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<RefBool>>> for RefBool {}
pub static mut ref_true_8: std::cell::LazyCell<RefBool> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RefBool = <RefBool>::zero_init();
        <RefBool as ConstructibleFromUnsafe<(bool,)>>::constructor(&raw mut __v, (true,));
        __v
    }
});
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
pub struct RefInt {
    pub v: i32,
}
impl RefInt {
    pub unsafe fn operator_eq(this: *const Self, _a0: *const RefInt) -> *mut RefBool {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ref_true_8));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: X = X { v: 1 };
    let mut b: X = X { v: 2 };
    let mut c: X = X { v: 1 };
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_eq_2(_a, c)
        }) == (2))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_eq_2(_a, b)
        }) == (0))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_ne_0(_a, b)
        }) == (3))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_lt_1(_a, b)
        }) == (4))
    );
    assert!(
        ((unsafe {
            let _a: X = b;
            operator_gt_3(_a, a)
        }) == (5))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_le_4(_a, c)
        }) == (6))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_ge_5(_a, c)
        }) == (7))
    );
    let mut xs: [X; 3] = [X { v: 3 }, X { v: 1 }, X { v: 2 }];
    {
        let mut __tmp_0 = { xs.as_mut_ptr() };
        let __n = xs.as_mut_ptr().offset((3) as isize).iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| (*__tmp_0.iter_at(__x)).cmp(&*__tmp_0.iter_at(__y)));
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_0.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_0.iter_at(__i), __v);
        }
    };
    assert!(
        (((xs[(0) as usize].v) == (1)) && ((xs[(1) as usize].v) == (2)))
            && ((xs[(2) as usize].v) == (3))
    );
    let mut p: Custom = Custom { v: 5 };
    let mut q: Custom = Custom { v: 2 };
    let mut r: Result = (unsafe { Custom::operator_cmp(&raw const p, &q) });
    assert!(((r.r) == (3)));
    let mut m: Mixed = Mixed { v: 4 };
    let mut n: Mixed = Mixed { v: 4 };
    assert!(((unsafe { Mixed::operator_eq(&raw const m, &n,) }) == (9)));
    assert!((((unsafe { Mixed::operator_cmp(&raw const m, &n,) }).r) == (0)));
    let mut ms: [Mixed; 3] = [Mixed { v: 6 }, Mixed { v: 4 }, Mixed { v: 5 }];
    {
        let mut __tmp_1 = { ms.as_mut_ptr() };
        let __n = ms.as_mut_ptr().offset((3) as isize).iter_distance(&__tmp_1);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| (*__tmp_1.iter_at(__x)).cmp(&*__tmp_1.iter_at(__y)));
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_1.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_1.iter_at(__i), __v);
        }
    };
    assert!(
        (((ms[(0) as usize].v) == (4)) && ((ms[(1) as usize].v) == (5)))
            && ((ms[(2) as usize].v) == (6))
    );
    assert!(
        ((unsafe {
            let _o: *const Mixed = &ms[(1) as usize];
            Mixed::operator_lt(&raw const ms[(0) as usize], _o)
        }) == (8))
    );
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    assert!({
        let mut __v: bool = false;
        MyBool::conversion_function(
            LvalueRefUnsafe::bind(
                &mut (unsafe {
                    let _a: Boolish = b1;
                    operator_eq_7(_a, Boolish { v: 1 })
                }),
            ),
            &raw mut __v,
        );
        __v
    });
    assert!(
        !({
            let mut __v: bool = false;
            MyBool::conversion_function(
                LvalueRefUnsafe::bind(
                    &mut (unsafe {
                        let _a: Boolish = b2;
                        operator_lt_6(_a, b1)
                    }),
                ),
                &raw mut __v,
            );
            __v
        })
    );
    let mut lt: MyBool = (unsafe {
        let _a: Boolish = b1;
        operator_lt_6(_a, b2)
    });
    assert!(lt.value);
    let mut bs: [Boolish; 3] = [Boolish { v: 3 }, Boolish { v: 1 }, Boolish { v: 2 }];
    {
        let mut __tmp_2 = { bs.as_mut_ptr() };
        let __n = bs.as_mut_ptr().offset((3) as isize).iter_distance(&__tmp_2);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| (*__tmp_2.iter_at(__x)).cmp(&*__tmp_2.iter_at(__y)));
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_2.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_2.iter_at(__i), __v);
        }
    };
    assert!(
        (((bs[(0) as usize].v) == (1)) && ((bs[(1) as usize].v) == (2)))
            && ((bs[(2) as usize].v) == (3))
    );
    let mut ri1: RefInt = RefInt { v: 1 };
    let mut ri2: RefInt = RefInt { v: 2 };
    assert!({
        let mut __v: bool = false;
        RefBool::conversion_function(
            LvalueRefUnsafe::bind((unsafe { RefInt::operator_eq(&raw const ri1, &ri2) })),
            &raw mut __v,
        );
        __v
    });
    let mut ris: [RefInt; 2] = [RefInt { v: 1 }, RefInt { v: 2 }];
    assert!(
        (({
            let mut __tmp_3 = { ris.as_mut_ptr().offset((2) as isize) };
            let mut __it = ris.as_mut_ptr();
            while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_3)
                && !WeaklyEqualityComparableWithUnsafe::equal(&*__it.iter_deref(), &ri2)
            {
                __it.iter_inc();
            }
            __it
        }) == (ris.as_mut_ptr()))
    );
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for Boolish {
    unsafe fn equal(a: *const Self, b: *const Self) -> bool {
        {
            let __cmp = operator_eq_7((*a).clone(), (*b).clone());
            let mut __v: bool = false;
            MyBool::conversion_function(LvalueRefUnsafe::bind(&raw const __cmp), &raw mut __v);
            __v
        }
    }
}
impl WeaklyEqualityComparableWithUnsafe for Mixed {
    unsafe fn equal(this: *const Self, o: *const Self) -> bool {
        ((Mixed::operator_eq(this, o)) != 0)
    }
}
impl WeaklyEqualityComparableWithUnsafe for RefInt {
    unsafe fn equal(this: *const Self, _a0: *const Self) -> bool {
        {
            let __cmp = RefInt::operator_eq(this, _a0);
            let mut __v: bool = false;
            RefBool::conversion_function(LvalueRefUnsafe::bind(&raw const *__cmp), &raw mut __v);
            __v
        }
    }
}
impl WeaklyEqualityComparableWithUnsafe for X {
    unsafe fn not_equal(a: *const Self, b: *const Self) -> bool {
        ((operator_ne_0((*a).clone(), (*b).clone())) != 0)
    }
    unsafe fn equal(a: *const Self, b: *const Self) -> bool {
        ((operator_eq_2((*a).clone(), (*b).clone())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ref_true_8);
}
