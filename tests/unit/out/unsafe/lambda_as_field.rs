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
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
pub struct Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    pub f: FnPtr<fn()>,
}
impl Destructible for Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    unsafe fn destroy(this: *mut Self) {
        (*this).f.call();
    }
}
impl IsNothrowMoveConstructible for Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    type Type = TrueType;
}
impl IsCopyConstructible for Guard__lambda_at_lambda_as_field_cpp_34_13__ {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Copyable)]
pub struct Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    pub f: FnPtr<fn()>,
}
impl Destructible for Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    unsafe fn destroy(this: *mut Self) {
        (*this).f.call();
    }
}
impl IsNothrowMoveConstructible for Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    type Type = TrueType;
}
impl IsCopyConstructible for Guard__lambda_at_lambda_as_field_cpp_45_13__ {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
    pub calls: i32,
}
impl Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    pub unsafe fn call(this: *mut Self, mut x: i32) -> i32 {
        (*this).calls.postfix_inc();
        return (*this).f.call(x);
    }
}
impl IsNothrowMoveConstructible for Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    type Type = TrueType;
}
impl IsCopyConstructible for Holder__lambda_at_lambda_as_field_cpp_39_12__ {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable)]
pub struct Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
    pub calls: i32,
}
impl Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    pub unsafe fn call(this: *mut Self, mut x: i32) -> i32 {
        (*this).calls.postfix_inc();
        return (*this).f.call(x);
    }
}
impl IsNothrowMoveConstructible for Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    type Type = TrueType;
}
impl IsCopyConstructible for Holder__lambda_at_lambda_as_field_cpp_51_12__ {
    type Type = TrueType;
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Constructors)]
#[constructor(constructor_2, RvalueRef<Moving__lambda_at_lambda_as_field_cpp_64_12__ >)]
pub struct Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    pub f: FnPtr<fn(i32) -> i32>,
    pub moves: i32,
}
impl Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    pub unsafe fn constructor_1(this: *mut Self, mut f: FnPtr<fn(i32) -> i32>) {
        (&raw mut (*this).f).write(f.copy_from());
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        o: RvalueRef<Moving__lambda_at_lambda_as_field_cpp_64_12__>,
    ) {
        let o = (o.as_ptr() as *mut Moving__lambda_at_lambda_as_field_cpp_64_12__);
        (&raw mut (*this).f).write((*o).f.move_from());
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
impl IsNothrowMoveConstructible for Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    type Type = FalseType;
}
impl IsCopyConstructible for Moving__lambda_at_lambda_as_field_cpp_64_12__ {
    type Type = FalseType;
}
pub unsafe fn wrap_0(mut fn_: FnPtr<fn(i32) -> i32>) -> FnPtr<fn(i32) -> i32> {
    return lambda!(
        {
            let fn_: FnPtr<fn(i32) -> i32> = fn_.copy_from();
        },
        |mut x: i32| -> i32 {
            return ((fn_.call(x)) + (1));
        }
    );
}
pub unsafe fn wrap_1(mut fn_: FnPtr<fn(i32) -> i32>) -> FnPtr<fn(i32) -> i32> {
    return lambda!(
        {
            let fn_: FnPtr<fn(i32) -> i32> = fn_.copy_from();
        },
        |mut x: i32| -> i32 {
            return ((fn_.call(x)) + (1));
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
        let _dtor_g =
            std::mem::DropGuard::new(&raw mut g, |__p| unsafe { Destructible::destroy(__p) });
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
    assert!(((Holder__lambda_at_lambda_as_field_cpp_39_12__::call(&raw mut n, 2,)) == (3)));
    assert!(((n.calls) == (1)));
    let mut cleaned: i32 = 0;
    {
        let mut g: Guard__lambda_at_lambda_as_field_cpp_45_13__ =
            Guard__lambda_at_lambda_as_field_cpp_45_13__ {
                f: lambda!(
                    {
                        let cleaned: *mut i32 = &mut cleaned;
                    },
                    || {
                        (*cleaned).postfix_inc();
                    }
                ),
            };
        let _dtor_g =
            std::mem::DropGuard::new(&raw mut g, |__p| unsafe { Destructible::destroy(__p) });
        assert!(((cleaned) == (0)));
    }
    assert!(((cleaned) == (1)));
    let mut factor: i32 = 3;
    let mut h: Holder__lambda_at_lambda_as_field_cpp_51_12__ =
        Holder__lambda_at_lambda_as_field_cpp_51_12__ {
            f: lambda!(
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
    assert!(((Holder__lambda_at_lambda_as_field_cpp_51_12__::call(&raw mut h, 2,)) == (6)));
    assert!(((Holder__lambda_at_lambda_as_field_cpp_51_12__::call(&raw mut h, 5,)) == (15)));
    assert!(((h.calls) == (2)));
    let mut w: FnPtr<fn(i32) -> i32> = wrap_0(lambda!(
        {
            let factor: i32 = factor;
        },
        |mut x: i32| -> i32 {
            return ((x) * (factor));
        }
    ));
    factor = 7;
    assert!(((w.call(2,)) == (201)));
    let mut ww: FnPtr<fn(i32) -> i32> = wrap_1(w.copy_from());
    assert!(((ww.call(2,)) == (202)));
    object!(
        m,
        Moving__lambda_at_lambda_as_field_cpp_64_12__::constructor_1(FnPtr::<fn(i32) -> i32>::new(
            |mut x: i32| -> i32 {
                unsafe {
                    return ((x) * (2));
                }
            }
        ))
    );
    object!(
        m2,
        Moving__lambda_at_lambda_as_field_cpp_64_12__::constructor_2(RvalueRef::bind(&mut m))
    );
    assert!(((m2.f.call(3,)) == (6)));
    assert!(((m2.moves) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const count_2);
}
