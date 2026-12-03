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
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct NonCopy {
    pub data: Vec<i32>,
    pub tag: i32,
}
impl ConstructibleFromUnsafe<()> for NonCopy {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).data).write(Vec::new());
        (&raw mut (*this).tag).write(0);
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
    let mut arr: [NonCopy; 3] = std::array::from_fn::<_, 3, _>(|_| {
        let mut __v: NonCopy = <NonCopy>::zero_init();
        <NonCopy as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
        __v
    });
    arr[(0) as usize].tag = 7;
    {
        let mut __tmp_0: i32 = 42;
        arr[(1) as usize].data.push_moved(&mut __tmp_0)
    };
    assert!(((arr[(0) as usize].tag) == (7)));
    assert!(((arr[(1) as usize].data.len()) == (1_usize)));
    assert!(((arr[(1) as usize].data[(0_usize)]) == (42)));
    assert!(((arr[(2) as usize].tag) == (0)));
    assert!(((arr[(2) as usize].data.len()) == (0_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
