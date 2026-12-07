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
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl Inner {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Inner {
    fn default() -> Self {
        {
            Inner {
                values: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32, CxxStdAllocator<i32>>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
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
                inner: <Inner>::default(),
            }
        }
    }
}
pub fn make_0(__return: Ptr<Outer>) {
    __return .write ( Outer { values : {object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) )); move_constructed(&__v.as_pointer())} , inner : Inner { values : {object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 4 , 5 , 6 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) )); move_constructed(&__v.as_pointer())} , } , } ) ;
    return;
}
pub fn two_1(
    a: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
    b: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>,
) -> i32 {
    return ({
        (CxxVector::element_const(
            ((a).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
            0_usize,
        )
        .read())
    } + {
        (CxxVector::element_const(
            ((b).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
            2_usize,
        )
        .read())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let __tmp_1: Value<Outer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_3: Value<Outer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        printf!(
            b"%d\n",
            ({
                two_1(
                    (match {
                        ({ make_0(Ptr::clone(&__tmp_1.as_pointer())) });
                        __tmp_1.as_pointer()
                    } {
                        __tmp_0 => field_ptr!(__tmp_0, values),
                    }),
                    (match {
                        ({ make_0(Ptr::clone(&__tmp_3.as_pointer())) });
                        __tmp_3.as_pointer()
                    } {
                        __tmp_2 => field_ptr!(field_ptr!(__tmp_2, inner), values),
                    }),
                )
            })
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
