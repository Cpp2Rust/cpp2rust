#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(v: LvalueRef<CxxVector<i32>>, v3: ParameterObject<CxxVector<i32>>) {
    let v3 = (v3.as_ptr() as *mut CxxVector<i32>);
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    CxxVector::push_back_rvalue((v).bind_lvalue(), (&mut (20)).bind_rvalue());
    let mut x: i32 = 0_i32;
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    let mut v4: *mut CxxVector<i32> = (v3);
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (0)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    x = (*((CxxVector::element((v).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr() as *mut i32));
    (*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 1;
    (*((CxxVector::element((if true { (v3) } else { (v) }).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_ptr() as *mut i32)) = 7;
    CopyAssignable::copy_assign((&mut v2).bind_lvalue(), (v).bind_lvalue_const());
    (*((CxxVector::element((v4).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr() as *mut i32)) =
        13;
    assert!(((x) == (6)));
    assert!(((*((CxxVector::front((v).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (4)));
    assert!(
        ((*((CxxVector::element((v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (5))
    );
    assert!(
        ((*((CxxVector::element((v).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (6))
    );
    assert!(((*((CxxVector::back((v).bind_lvalue()).bind_lvalue()).as_ptr() as *mut i32)) == (20)));
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (4))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (5))
    );
    assert!(
        ((*((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (6))
    );
    assert!(
        ((*((CxxVector::element((v3).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
    );
    assert!(
        ((*((CxxVector::element((v3).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (13))
    );
    CxxVector::push_back_rvalue((v).bind_lvalue(), (&mut (20)).bind_rvalue());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (4)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (5)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (6)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (8)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (9)).bind_rvalue());
    {
        temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_0),
                    (&mut v2).bind_lvalue_const()
                )
            );
            fn_0(LvalueRef::bind(&mut v), ParameterObject::bind(&mut __tmp_0))
        })
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
