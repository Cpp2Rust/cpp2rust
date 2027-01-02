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
    CxxVector::push_back((v).bind_lvalue(), (20));
    let mut x: i32 = 0_i32;
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct((v2), ()));
    let mut v4: *mut CxxVector<i32> = (v3);
    CxxVector::push_back((&mut v2).bind_lvalue(), (0));
    CxxVector::push_back((&mut v2).bind_lvalue(), (1));
    CxxVector::push_back((&mut v2).bind_lvalue(), (3));
    x = (*(*v).element((2_usize)));
    (*(v2).element((0_usize))) = 1;
    (*(*if true { (v3) } else { (v) }).element((0_usize))) = 7;
    CopyAssignable::copy_assign((&mut v2).bind_lvalue(), (v).bind_lvalue_const()).as_ptr();
    (*(*v4).element((1_usize))) = 13;
    assert!(((x) == (6)));
    assert!(((*(*v).front()) == (4)));
    assert!(((*(*v).element((1_usize))) == (5)));
    assert!(((*(*v).element((2_usize))) == (6)));
    assert!(((*(*v).back()) == (20)));
    assert!(((*(v2).element((0_usize))) == (4)));
    assert!(((*(v2).element((1_usize))) == (5)));
    assert!(((*(v2).element((2_usize))) == (6)));
    assert!(((*(*v3).element((0_usize))) == (7)));
    assert!(((*(*v3).element((1_usize))) == (13)));
    CxxVector::push_back((v).bind_lvalue(), (20));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct((v2), ()));
    CxxVector::push_back((&mut v).bind_lvalue(), (4));
    CxxVector::push_back((&mut v).bind_lvalue(), (5));
    CxxVector::push_back((&mut v).bind_lvalue(), (6));
    CxxVector::push_back((&mut v2).bind_lvalue(), (8));
    CxxVector::push_back((&mut v2).bind_lvalue(), (9));
    {
        temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                Constructor::construct((&raw mut __tmp_0), ((&mut v2).bind_lvalue_const(),))
            );
            fn_0(LvalueRef::bind(&mut v), ParameterObject::bind(&mut __tmp_0))
        })
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
