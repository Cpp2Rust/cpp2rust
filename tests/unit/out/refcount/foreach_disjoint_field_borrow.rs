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
    #[byte_size(24)]
    pub v: CxxVector<i32, CxxStdAllocator<i32>>,
    #[offset(24)]
    pub a: i32,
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
                v: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
                a: 0_i32,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(<S>::default()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (field_ptr!(s.as_pointer(), v))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    'loop_: for e in IterRange::new(
        CxxVector::begin(
            (field_ptr!(s.as_pointer(), v))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end(
            (field_ptr!(s.as_pointer(), v))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
    ) {
        let mut e: i32 = (e.iter_deref().read());
        (*s.borrow_mut()).a.postfix_inc();
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
