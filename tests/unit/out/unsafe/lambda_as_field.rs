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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    pub f: FnPtr<fn()>,
}
impl DestructibleUnsafe for Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).f.call() });
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    pub f: FnPtr<fn()>,
}
impl DestructibleUnsafe for Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).f.call() });
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
    pub calls: i32,
}
impl Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    pub unsafe fn call(this: *mut Self, mut x: i32) -> i32 {
        (*this).calls.postfix_inc();
        return (unsafe { (*this).f.call(x) });
    }
}
impl Default for Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    fn default() -> Self {
        unsafe {
            Holder__lambda_at_lambda_as_field_cpp_39_12__ {
                f: FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    unsafe {
                        return ((x) + (1));
                    }
                }),
                calls: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
    pub calls: i32,
}
impl Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    pub unsafe fn call(this: *mut Self, mut x: i32) -> i32 {
        (*this).calls.postfix_inc();
        return (unsafe { (*this).f.call(x) });
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe)]
pub struct Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
    pub moves: i32,
}
impl ConstructibleFromUnsafe<(FnPtr<fn(i32) -> i32>,)>
    for Moving__lambda_at_lambda_as_field_cpp_64_12__
{
    unsafe fn constructor(this: *mut Self, (mut f,): (FnPtr<fn(i32) -> i32>,)) {
        (&raw mut (*this).f).write(f.copy_from());
        (&raw mut (*this).moves).write(0);
    }
}
impl ConvertibleToUnsafe<Moving__lambda_at_lambda_as_field_cpp_64_12__> for FnPtr<fn(i32) -> i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<FnPtr<fn(i32) -> i32>>>,)>
    for Moving__lambda_at_lambda_as_field_cpp_64_12__
{
    unsafe fn constructor(
        this: *mut Self,
        (src,): (LvalueRefUnsafe<Const<FnPtr<fn(i32) -> i32>>>,),
    ) {
        unsafe {
            <Moving__lambda_at_lambda_as_field_cpp_64_12__ as ConstructibleFromUnsafe<(
                FnPtr<fn(i32) -> i32>,
            )>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<Moving__lambda_at_lambda_as_field_cpp_64_12__>
    for LvalueRefUnsafe<Const<FnPtr<fn(i32) -> i32>>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<FnPtr<fn(i32) -> i32>>,)>
    for Moving__lambda_at_lambda_as_field_cpp_64_12__
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<FnPtr<fn(i32) -> i32>>,)) {
        unsafe {
            <Moving__lambda_at_lambda_as_field_cpp_64_12__ as ConstructibleFromUnsafe<(
                FnPtr<fn(i32) -> i32>,
            )>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<Moving__lambda_at_lambda_as_field_cpp_64_12__>
    for RvalueRefUnsafe<FnPtr<fn(i32) -> i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)>
    for Moving__lambda_at_lambda_as_field_cpp_64_12__
{
    unsafe fn constructor(
        this: *mut Self,
        (o,): (RvalueRefUnsafe<Moving__lambda_at_lambda_as_field_cpp_64_12__>,),
    ) {
        let o = (o.as_ptr() as *mut Moving__lambda_at_lambda_as_field_cpp_64_12__);
        (&raw mut (*this).f).write((*o).f.move_from());
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
impl MoveConstructibleUnsafe for Moving__lambda_at_lambda_as_field_cpp_64_12__ {}
impl ConvertibleToUnsafe<Moving__lambda_at_lambda_as_field_cpp_64_12__>
    for RvalueRefUnsafe<Moving__lambda_at_lambda_as_field_cpp_64_12__>
{
}
impl Default for Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    fn default() -> Self {
        unsafe { <Moving__lambda_at_lambda_as_field_cpp_64_12__>::zero_init() }
    }
}
pub unsafe fn wrap_0(mut fn_: FnPtr<fn(i32) -> i32>) -> FnPtr<fn(i32) -> i32> {
    return lambda_unsafe!(
        {
            let fn_: FnPtr<fn(i32) -> i32> = fn_.copy_from();
        },
        |mut x: i32| -> i32 {
            return ((unsafe { fn_.call(x) }) + (1));
        }
    );
}
pub unsafe fn wrap_1(mut fn_: FnPtr<fn(i32) -> i32>) -> FnPtr<fn(i32) -> i32> {
    return lambda_unsafe!(
        {
            let fn_: FnPtr<fn(i32) -> i32> = fn_.copy_from();
        },
        |mut x: i32| -> i32 {
            return ((unsafe { fn_.call(x) }) + (1));
        }
    );
}
pub static mut count_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut g: Guard__lambda_at_lambda_as_field_cpp_34_13__ =
            Guard__lambda_at_lambda_as_field_cpp_34_13__ {
                f: FnPtr::<fn()>::new(|| unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut count_2)).postfix_inc();
                }),
            };
        let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut count_2)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut count_2)) == (1)));
    let mut n: Holder__lambda_at_lambda_as_field_cpp_39_12__ =
        Holder__lambda_at_lambda_as_field_cpp_39_12__ {
            f: FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                unsafe {
                    return ((x) + (1));
                }
            }),
            calls: 0,
        };
    assert!(
        ((unsafe { Holder__lambda_at_lambda_as_field_cpp_39_12__::call(&raw mut n, 2,) }) == (3))
    );
    assert!(((n.calls) == (1)));
    let mut cleaned: i32 = 0;
    {
        let mut g: Guard__lambda_at_lambda_as_field_cpp_45_13__ =
            Guard__lambda_at_lambda_as_field_cpp_45_13__ {
                f: lambda_unsafe!(
                    {
                        let cleaned: *mut i32 = &mut cleaned;
                    },
                    || {
                        (*cleaned).postfix_inc();
                    }
                ),
            };
        let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        assert!(((cleaned) == (0)));
    }
    assert!(((cleaned) == (1)));
    let mut factor: i32 = 3;
    let mut h: Holder__lambda_at_lambda_as_field_cpp_51_12__ =
        Holder__lambda_at_lambda_as_field_cpp_51_12__ {
            f: lambda_unsafe!(
                {
                    let factor: i32 = factor;
                },
                |mut x: i32| -> i32 {
                    return ((x) * (factor));
                }
            ),
            calls: 0,
        };
    factor = 100;
    assert!(
        ((unsafe { Holder__lambda_at_lambda_as_field_cpp_51_12__::call(&raw mut h, 2,) }) == (6))
    );
    assert!(
        ((unsafe { Holder__lambda_at_lambda_as_field_cpp_51_12__::call(&raw mut h, 5,) }) == (15))
    );
    assert!(((h.calls) == (2)));
    let mut w: FnPtr<fn(i32) -> i32> = (unsafe {
        wrap_0(lambda_unsafe!(
            {
                let factor: i32 = factor;
            },
            |mut x: i32| -> i32 {
                return ((x) * (factor));
            }
        ))
    });
    factor = 7;
    assert!(((unsafe { w.call(2,) }) == (201)));
    let mut ww: FnPtr<fn(i32) -> i32> = (unsafe { wrap_1(w.copy_from()) });
    assert!(((unsafe { ww.call(2,) }) == (202)));
    object_unsafe!(
        m,
        Moving__lambda_at_lambda_as_field_cpp_64_12__,
        (FnPtr<fn(i32) -> i32>,),
        (FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            unsafe {
                return ((x) * (2));
            }
        }),)
    );
    object_unsafe!(
        m2,
        Moving__lambda_at_lambda_as_field_cpp_64_12__,
        RvalueRefUnsafe::bind(&mut m)
    );
    assert!(((unsafe { m2.f.call(3,) }) == (6)));
    assert!(((m2.moves) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const count_2);
}
