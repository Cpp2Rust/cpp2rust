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
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Outer {
    fn default() -> Self {
        {
            Outer {
                values: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
pub fn make_0(__return: Ptr<Outer>) {
    __return .write ( Outer { values : {object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , 4 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) )); move_constructed(&__v.as_pointer())} , } ) ;
    return;
}
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct H {
    #[offset(0)]
    pub last: i32,
}
impl H {
    pub fn constructor_1(
        this: Ptr<Self>,
        values: LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>,
    ) {
        let values = values.as_pointer();
        field!(this, last).write(
            (CxxVector::element_const(
                ((values).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
                3_usize,
            )
            .read()),
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(h, H, |h| {
        let __tmp_1: Value<Outer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        H::constructor_1(
            h.clone(),
            LvalueRef::bind(
                (match {
                    ({ make_0(Ptr::clone(&__tmp_1.as_pointer())) });
                    __tmp_1.as_pointer()
                } {
                    __tmp_0 => field_ptr!(__tmp_0, values),
                }),
            ),
        )
    });
    printf!(b"%d\n", { (*h.borrow()).last });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
