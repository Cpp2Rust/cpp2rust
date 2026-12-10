#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn second_row_0() -> *mut i32 {
    object!(rows, CxxVector<CxxVector<i32>>, |rows| {
        temporary!(__tmp_3: [ i32 ; 3] );
        temporary!(__tmp_2: CxxInitializerList<i32> );
        temporary!(__tmp_5: [ i32 ; 3] );
        temporary!(__tmp_4: CxxInitializerList<i32> );
        temporary!(__tmp_1: [ CxxVector<i32> ; 2]  = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<CxxVector<i32>> );
        Constructor::constructor(
            (rows),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1, {
                                Constructor::constructor(
                                    (&raw mut (*&raw mut __tmp_1)[0]),
                                    (({
                                        temporary!(
                                            __tmp_2 = CxxInitializerList::new(
                                                ({
                                                    temporary!(__tmp_3 = [1, 2, 3,]);
                                                    &mut __tmp_3
                                                }
                                                    as *const i32),
                                                3
                                            )
                                        );
                                        &mut __tmp_2
                                    })
                                    .bind_parameter_object(),),
                                );
                                Constructor::constructor(
                                    (&raw mut (*&raw mut __tmp_1)[1]),
                                    (({
                                        temporary!(
                                            __tmp_4 = CxxInitializerList::new(
                                                ({
                                                    temporary!(__tmp_5 = [4, 5, 6,]);
                                                    &mut __tmp_5
                                                }
                                                    as *const i32),
                                                3
                                            )
                                        );
                                        &mut __tmp_4
                                    })
                                    .bind_parameter_object(),),
                                );
                            });
                            &mut __tmp_1
                        } as *const CxxVector<i32>),
                        2
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    return CxxVector::data(
        (&mut *CxxVector::element((&mut rows).bind_lvalue(), 1_usize)).bind_lvalue(),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: *mut i32 = second_row_0();
    return (*p.offset((0) as isize));
}
pub unsafe fn __cpp2rust_init_globals() {}
