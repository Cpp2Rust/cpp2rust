#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn select_rows_0(
    mut rows: *mut CxxVector<CxxVector<i32>>,
    mut calls: *mut i32,
) -> *mut CxxVector<CxxVector<i32>> {
    (*calls).prefix_inc();
    (*((CxxVector::element(
        ((CxxVector::element((rows).bind_lvalue(), (0_usize))).as_ptr() as *mut CxxVector<i32>)
            .bind_lvalue(),
        (2_usize),
    ))
    .as_ptr() as *mut i32)) = 9;
    return rows;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut bound: i32 = 0;
        'loop_: while ((bound) < (2)) {
            'for_body: {
                object!(rows, (CxxVector<CxxVector<i32>>), |rows| {
                    temporary!(__tmp_0: [ CxxVector<i32> ; 1] = ZeroInitialization::zero_init());
                    Constructor::construct(
                        (rows),
                        ((&mut (CxxInitializerList::new(
                            (temporary!(__tmp_0, {
                                Constructor::construct(
                                    (&raw mut (*&raw mut __tmp_0)[0]),
                                    ((&mut (CxxInitializerList::new(
                                        (&mut ([1, 2, 3]) as *const i32),
                                        3,
                                    )))
                                        .bind_parameter_object(),),
                                );
                            }) as *const CxxVector<i32>),
                            1,
                        )))
                            .bind_parameter_object(),),
                    )
                });
                CxxVector::reserve((&mut rows).bind_lvalue(), (2_usize));
                let mut calls: i32 = 0;
                if (bound != 0) {
                    let mut receiver: *mut CxxVector<CxxVector<i32>> = select_rows_0(
                        (&mut rows as *mut CxxVector<CxxVector<i32>>),
                        (&mut calls as *mut i32),
                    );
                    {
                        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
                        temporary!(__tmp_2: *mut i32 = ZeroInitialization::zero_init());
                        CxxVector::emplace_back(
                            (receiver).bind_lvalue(),
                            (
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_1 = CxxVector::data(
                                        ((CxxVector::element((&mut rows).bind_lvalue(), (0_usize)))
                                            .as_ptr()
                                            as *mut CxxVector<i32>)
                                            .bind_lvalue()
                                    )
                                )),
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_2 = CxxVector::data(
                                        ((CxxVector::element((&mut rows).bind_lvalue(), (0_usize)))
                                            .as_ptr()
                                            as *mut CxxVector<i32>)
                                            .bind_lvalue()
                                    )
                                    .offset((3) as isize)
                                )),
                            ),
                        );
                    };
                } else {
                    {
                        temporary!(__tmp_3: *mut i32 = ZeroInitialization::zero_init());
                        temporary!(__tmp_4: *mut i32 = ZeroInitialization::zero_init());
                        CxxVector::emplace_back(
                            (select_rows_0(
                                (&mut rows as *mut CxxVector<CxxVector<i32>>),
                                (&mut calls as *mut i32),
                            ))
                            .bind_lvalue(),
                            (
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_3 = CxxVector::data(
                                        ((CxxVector::element((&mut rows).bind_lvalue(), (0_usize)))
                                            .as_ptr()
                                            as *mut CxxVector<i32>)
                                            .bind_lvalue()
                                    )
                                )),
                                <RvalueRef<*mut i32>>::bind(temporary!(
                                    __tmp_4 = CxxVector::data(
                                        ((CxxVector::element((&mut rows).bind_lvalue(), (0_usize)))
                                            .as_ptr()
                                            as *mut CxxVector<i32>)
                                            .bind_lvalue()
                                    )
                                    .offset((3) as isize)
                                )),
                            ),
                        );
                    };
                }
                libc::printf(
                    c"source=%d inserted=%d calls=%d\n".as_ptr() as *const libc::c_char,
                    (CxxVector::element(
                        ((CxxVector::element((&mut rows).bind_lvalue(), (0_usize))).as_ptr()
                            as *mut CxxVector<i32>)
                            .bind_lvalue(),
                        (2_usize),
                    )
                    .read()),
                    (CxxVector::element(
                        ((CxxVector::element((&mut rows).bind_lvalue(), (1_usize))).as_ptr()
                            as *mut CxxVector<i32>)
                            .bind_lvalue(),
                        (2_usize),
                    )
                    .read()),
                    (calls),
                );
            }
            bound.prefix_inc();
        }
    }
    0
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<i32>>,
        (RvalueRef<*mut i32>, RvalueRef<*mut i32>),
        OrphanRuleMarker,
    > for CxxVector<i32>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<i32>>>,
        p: *mut CxxVector<i32>,
        __args: (RvalueRef<*mut i32>, RvalueRef<*mut i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<CxxVector<i32>>);
        let args_2 = (args_2.as_ptr() as *mut *mut i32);
        let args_3 = (args_3.as_ptr() as *mut *mut i32);
        &({
            let __p: *mut CxxVector<i32> = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_6: *mut i32 = ZeroInitialization::zero_init());
                {
                    Constructor::construct((__p), ());
                    let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end((__p).bind_lvalue());
                    CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_5 = (*args_2))).bind_parameter_object(),
                        (temporary!(__tmp_6 = (*args_3))).bind_parameter_object(),
                    );
                }
            };
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
