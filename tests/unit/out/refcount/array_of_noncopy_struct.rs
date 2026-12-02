extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[byte_size(32)]
pub struct NonCopy {
    #[offset(0)]
    #[byte_size(24)]
    pub data: Vec<i32>,
    #[offset(24)]
    pub tag: i32,
}
impl DefaultConstructible for NonCopy {
    fn default_constructor(this: &Ptr<Self>) {
        {
            NonCopyImpl::construct_1(this);
        }
    }
}
impl Default for NonCopy {
    fn default() -> Self {
        {
            NonCopy {
                data: Default::default(),
                tag: 0,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut arr: [NonCopy; 3] = std::array::from_fn::<_, 3, _>(|_| {
        let __v: Value<NonCopy> = Rc::new(RefCell::new(<NonCopy>::zero_init()));
        NonCopyImpl::construct_1(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    arr[(0) as usize].tag = 7;
    {
        let __a1 = 42;
        arr[(1) as usize].data.push(__a1)
    };
    assert!((arr[(0) as usize].tag == 7));
    assert!((arr[(1) as usize].data.len() == 1_usize));
    assert!((arr[(1) as usize].data[0_usize] == 42));
    assert!((arr[(2) as usize].tag == 0));
    assert!((arr[(2) as usize].data.len() == 0_usize));
    return 0;
}
pub trait NonCopyImpl {
    fn construct_1(&self);
}
impl NonCopyImpl for Ptr<NonCopy> {
    fn construct_1(&self) {
        field!((*self), data).write(Vec::new());
        field!((*self), tag).write(0);
    }
}
pub fn __cpp2rust_init_globals() {}
