#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    let mut f: FnPtr<fn() -> i32> = lambda!(
        {
            let v: CxxVector<i32> = {
                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                Constructor::construct((&raw mut __v), ((&mut v).bind_lvalue_const(),));
                __v
            };
        },
        || -> i32 {
            return ((CxxVector::size((&mut v).bind_lvalue_const())) as i32);
        }
    );
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut g: FnPtr<fn() -> i32> = f.copy_from();
    let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut h: FnPtr<fn() -> i32> = f.move_from();
    let _dtor_h = std::mem::DropGuard::new(&raw mut h, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((g.call()) == (2)));
    assert!(((h.call()) == (2)));
    assert!(((f.call()) == (0)));
    let mut p: FnPtr<fn() -> i32> = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        lambda!(
            {
                let u: Option<Box<i32>> = {
                    let mut __value = Box::new(<i32>::zero_init());
                    <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                        &raw mut *__value,
                        (<RvalueRef<i32>>::bind(temporary!(__tmp_0 = 5)),),
                    );
                    Some(__value)
                };
            },
            || -> i32 {
                return if !((u)
                    .as_deref_mut()
                    .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
                .is_null()
                {
                    (*(u)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                } else {
                    0
                };
            }
        )
    };
    let _dtor_p = std::mem::DropGuard::new(&raw mut p, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut q: FnPtr<fn() -> i32> = p.move_from();
    let _dtor_q = std::mem::DropGuard::new(&raw mut q, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((q.call()) == (5)));
    assert!(((p.call()) == (0)));
    let mut n: i32 = 0;
    let mut inner: FnPtr<fn() -> i32> = lambda!(
        {
            let n: i32 = n;
        },
        || -> i32 {
            return (*n.prefix_inc());
        }
    );
    let mut outer: FnPtr<fn() -> i32> = lambda!(
        {
            let inner: FnPtr<fn() -> i32> = inner.copy_from();
        },
        || -> i32 {
            return inner.call();
        }
    );
    assert!(((outer.call()) == (1)));
    let mut outer2: FnPtr<fn() -> i32> = outer.copy_from();
    assert!(((outer2.call()) == (2)));
    assert!(((outer.call()) == (2)));
    let mut outer3: FnPtr<fn() -> i32> = outer.move_from();
    assert!(((outer3.call()) == (3)));
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    unsafe fn construct_from(p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
