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
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyConstructibleUnsafe, CopyAssignableUnsafe,
)]
pub struct UserDefined {
    pub a: [i32; 1],
    pub v: Vec<i32>,
}
impl MoveConstructibleUnsafe for UserDefined {
    unsafe fn move_constructor(&mut self, _a0: *mut UserDefined) {
        (&raw mut self.a).write((*_a0).a.clone());
        (&raw mut self.v).write(std::mem::take(&mut (*_a0).v));
    }
}
impl MoveAssignableUnsafe for UserDefined {
    unsafe fn move_assign(&mut self, _a0: *mut UserDefined) -> *mut UserDefined {
        {
            for __i in 0..1 {
                self.a[__i].move_assign(&mut (&mut (*_a0)).a[__i]);
            }
        };
        {
            self.v = std::mem::take(&mut (*_a0).v);
        };
        return &mut (*(self as *mut UserDefined));
    }
}
impl Default for UserDefined {
    fn default() -> Self {
        unsafe {
            UserDefined {
                a: std::array::from_fn::<_, 1, _>(|_| 0_i32),
                v: Default::default(),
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
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub struct FieldIsLibcType {
    pub addr: libc::sockaddr,
}
impl Default for FieldIsLibcType {
    fn default() -> Self {
        unsafe {
            FieldIsLibcType {
                addr: std::mem::zeroed(),
            }
        }
    }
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
    let mut ud: UserDefined = <UserDefined>::default();
    ud.a[(0_usize)] = 3;
    assert!(((ud.a[(0_usize)]) == (3)));
    assert!(((ud.v.len()) == (0_usize)));
    let mut filt: FieldIsLibcType = <FieldIsLibcType>::default();
    filt.addr.sa_family = (2 as libc::sa_family_t);
    assert!(((filt.addr.sa_family as i32) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
