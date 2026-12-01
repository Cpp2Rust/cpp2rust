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
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct NonCopy {
    pub data: Vec<i32>,
    pub tag: i32,
}
impl MoveConstructibleUnsafe for NonCopy {
    unsafe fn move_constructor(&mut self, _a0: *mut NonCopy) {
        (&raw mut self.data).write(std::mem::take(&mut (*_a0).data));
        (&raw mut self.tag).write((*_a0).tag);
    }
}
impl MoveAssignableUnsafe for NonCopy {
    unsafe fn move_assign(&mut self, _a0: *mut NonCopy) -> *mut NonCopy {
        {
            self.data = std::mem::take(&mut (*_a0).data);
        };
        self.tag = (*_a0).tag;
        return &mut (*(self as *mut NonCopy));
    }
}
impl Default for NonCopy {
    fn default() -> Self {
        unsafe {
            NonCopy {
                data: Default::default(),
                tag: 0,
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
    let mut arr: [NonCopy; 3] = std::array::from_fn::<_, 3, _>(|_| <NonCopy>::default());
    arr[(0) as usize].tag = 7;
    {
        let __a1 = 42;
        arr[(1) as usize].data.push(__a1)
    };
    assert!(((arr[(0) as usize].tag) == (7)));
    assert!(((arr[(1) as usize].data.len()) == (1_usize)));
    assert!(((arr[(1) as usize].data[(0_usize)]) == (42)));
    assert!(((arr[(2) as usize].tag) == (0)));
    assert!(((arr[(2) as usize].data.len()) == (0_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
