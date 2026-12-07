extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                tag: 0_i32,
                v: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
pub fn add_0(mut v: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>, k: i32) {
    let k: Value<i32> = Rc::new(RefCell::new(k));
    CxxVector::push_back(
        ((v).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        (k.as_pointer()).bind::<LvalueRef<Const<i32>>>(),
    );
}
pub fn run_1(mut h: Ptr<S>) {
    ({ add_0((field_ptr!(h, v)), h.with(|__s| __s.tag)) });
    let mut pv: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = (field_ptr!(h, v));
    match (Rc::new(RefCell::new(
        ((CxxVector::size(
            ((pv).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
        )) as i32),
    ))
    .as_pointer(),)
    {
        (__tmp_0,) => CxxVector::push_back_rvalue(
            ((pv).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ((__tmp_0).clone()).bind::<RvalueRef<i32>>(),
        ),
    };
    assert!(
        ((CxxVector::size(
            (field_ptr!(h, v)).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 2_usize)
            && ((CxxVector::element(
                (field_ptr!(h, v)).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 7))
            && ((CxxVector::element(
                (field_ptr!(h, v)).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 1)
    );
    assert!((h.with(|__s| __s.tag) == 7));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let local: Value<S> = Rc::new(RefCell::new(<S>::default()));
    (*local.borrow_mut()).tag = 7;
    ({ run_1((local.as_pointer())) });
    let mut heap: Ptr<S> = Ptr::alloc(<S>::default());
    field!(heap, tag).write(7);
    ({ run_1((heap).clone()) });
    heap.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
