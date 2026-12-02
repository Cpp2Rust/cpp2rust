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
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl DefaultConstructible for S {
    fn default_constructor(this: &Ptr<Self>) {
        field!((*this), tag).write(0_i32);
        field!((*this), v).write(Vec::new());
    }
}
pub fn add_0(mut v: Ptr<Vec<i32>>, mut k: i32) {
    {
        let a0_clone = k.clone();
        v.with_mut(|__v: &mut Vec<i32>| __v.push(a0_clone))
    };
}
pub fn run_1(mut h: Ptr<S>) {
    ({ add_0((field_ref!(h, v).as_pointer()), h.with(|__s| __s.tag)) });
    let mut pv: Ptr<Vec<i32>> = (field_ref!(h, v).as_pointer());
    match (Rc::new(RefCell::new((((*pv.upgrade().deref()).len()) as i32))).as_pointer(),) {
        (__tmp_0,) => {
            let __a1 = move_constructed(&(__tmp_0).clone());
            pv.with_mut(|__v: &mut Vec<i32>| __v.push(__a1))
        }
    };
    assert!(
        ({
            (((*h.upgrade().deref()).v.len() == 2_usize)
                && ((vec_elem!(h, v, 0_usize).read()) == 7))
                && ((vec_elem!(h, v, 1_usize).read()) == 1)
        })
    );
    assert!((h.with(|__s| __s.tag) == 7));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let local: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    DefaultConstructible::default_constructor(&local.as_pointer());
    (*local.borrow_mut()).tag = 7;
    ({ run_1((local.as_pointer())) });
    let mut heap: Ptr<S> = {
        let __p = Ptr::alloc(<S>::zero_init());
        DefaultConstructible::default_constructor(&__p);
        __p
    };
    field!(heap, tag).write(7);
    ({ run_1((heap).clone()) });
    heap.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
