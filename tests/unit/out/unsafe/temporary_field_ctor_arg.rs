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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Outer {
    pub values: CxxVector<i32>,
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).values));
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    {
        temporary!(__tmp_1: [ i32 ; 4] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        {
            Constructor::constructor(
                (&raw mut (*__return).values),
                (({
                    temporary!(
                        __tmp_0 = CxxInitializerList::new(
                            ({
                                temporary!(__tmp_1 = [1, 2, 3, 4,]);
                                &mut __tmp_1
                            } as *const i32),
                            4
                        )
                    );
                    &mut __tmp_0
                })
                .bind_parameter_object(),),
            );
        }
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable)]
pub struct H {
    pub last: i32,
}
impl H {
    pub unsafe fn constructor_1(this: *mut Self, values: LvalueRef<Const<CxxVector<i32>>>) {
        let values = (values.as_ptr() as *const CxxVector<i32>);
        (&raw mut (*this).last)
            .write((*CxxVector::element_const((values).bind_lvalue_const(), 3_usize)));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(h, H, |h| {
        temporary!(__tmp_2: Outer  = ZeroInitialization::zero_init());
        H::constructor_1(
            h,
            LvalueRef::bind(
                &(*({
                    temporary!(__tmp_2, make_0(&raw mut __tmp_2,));
                    &mut __tmp_2
                }))
                .values,
            ),
        )
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h.last));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
