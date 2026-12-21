#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct UserDefined {
    pub a: [i32; 1],
    pub v: CxxVector<i32>,
}
impl UserDefined {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<UserDefined>) {
        let _a0 = (_a0.as_ptr() as *mut UserDefined);
        for __i in 0..1 {
            Constructor::construct(
                &raw mut (*(&raw mut (*self).a))[__i],
                ((&raw mut ((&mut (*_a0)).a)[__i]).bind_rvalue(),),
            );
        }
        Constructor::construct((&raw mut (*self).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        (&raw mut (*self).a).write(std::array::from_fn::<_, 1, _>(|_| 0_i32));
        Constructor::construct((&raw mut (*self).v), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct FieldIsLibcType {
    pub addr: libc::sockaddr,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: ::libc::pollfd = std::mem::zeroed();
    p.fd = -1_i32;
    p.events = 0_i16;
    p.revents = 2_i16;
    assert!(((p.fd) == (-1_i32)));
    assert!(((p.events as i32) == (0)));
    assert!(((p.revents as i32) == (2)));
    let mut ia: ::libc::in_addr = std::mem::zeroed();
    ia.s_addr = (1 as ::libc::in_addr_t);
    assert!(((ia.s_addr) == (1 as ::libc::in_addr_t)));
    let mut t: ::libc::tm = std::mem::zeroed();
    t.tm_year = 124;
    t.tm_mon = 5;
    t.tm_mday = 15;
    assert!(((t.tm_year) == (124)));
    assert!(((t.tm_mon) == (5)));
    assert!(((t.tm_mday) == (15)));
    let mut st: ::libc::stat = std::mem::zeroed();
    st.st_size = (1024 as ::libc::off_t);
    assert!(((st.st_size) == (1024 as ::libc::off_t)));
    object!(ud, UserDefined::constructor_1());
    ud.a[(0_usize)] = 3;
    assert!(((ud.a[(0_usize)]) == (3)));
    assert!(((CxxVector::size((&mut ud.v).bind_lvalue_const())) == (0_usize)));
    let mut filt: FieldIsLibcType = <FieldIsLibcType>::default();
    filt.addr.sa_family = (2 as libc::sa_family_t);
    assert!(((filt.addr.sa_family as i32) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
