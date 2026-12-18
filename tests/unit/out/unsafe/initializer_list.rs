#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(bytes: ParameterObject<CxxInitializerList<i32>>) -> usize {
    let bytes = (bytes.as_ptr() as *mut CxxInitializerList<i32>);
    let mut buf: *mut CxxVector<i32> = {
        let __p: *mut CxxVector<i32> = Box::leak(Box::new(<CxxVector<i32>>::zero_init()));
        {
            temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            Constructor::constructor(
                (__p),
                ((temporary!(
                    __tmp_0,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_0),
                        (bytes).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),),
            )
        };
        __p
    };
    object!(n, (usize), |n| (n)
        .write(CxxInitializerList::size((bytes).bind_lvalue_const())));
    {
        let __p = buf;
        if !__p.is_null() {
            Destructible::destroy(BindTo::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_2: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_1: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_1 = CxxInitializerList::new(
                        (temporary!(__tmp_2 = [1, 2, 3,]) as *const i32),
                        3
                    )
                );
                f_0(ParameterObject::bind(&mut __tmp_1))
            }) == (3_usize))
        )
    };
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([4, 5, 6,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*CxxVector::element((&mut v).bind_lvalue(), 0_usize))
            + (*CxxVector::element((&mut v).bind_lvalue(), 1_usize)))
            + (*CxxVector::element((&mut v).bind_lvalue(), 2_usize)))
            == (15))
    );
    temporary!(__tmp_3: [ i32 ; 2] = ZeroInitialization::zero_init());
    let mut l: CxxInitializerList<i32> =
        CxxInitializerList::new((temporary!(__tmp_3 = [7, 8,]) as *const i32), 2);
    assert!(
        (({
            let mut __v: usize = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxInitializerList::size((&mut l).bind_lvalue_const()));
            __v
        }) == (2_usize))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
