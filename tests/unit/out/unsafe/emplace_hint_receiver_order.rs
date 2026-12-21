#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn receiver_0(
    mut m: *mut Map<i32, (i32, CxxVector<i32>)>,
    mut v: *mut CxxVector<i32>,
    mut calls: *mut i32,
) -> *mut Map<i32, (i32, CxxVector<i32>)> {
    (*calls).prefix_inc();
    (*CxxVector::element((v).bind_lvalue(), (2_usize))) = 9;
    return m;
}
pub unsafe fn hint_1(
    __return: *mut BidirectionalIterator<(i32, CxxVector<i32>)>,
    mut m: *mut Map<i32, (i32, CxxVector<i32>)>,
    mut v: *mut CxxVector<i32>,
    mut calls: *mut i32,
) {
    (*calls).prefix_inc();
    (*CxxVector::element((v).bind_lvalue(), (2_usize))) = 7;
    (__return).write((*m).end());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut select_receiver: i32 = 1;
        'loop_: while ((select_receiver) >= (0)) {
            'for_body: {
                let mut m: Map<i32, (i32, CxxVector<i32>)> = Map::new();
                let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                object!(v, (CxxVector<i32>), |v| Constructor::construct(
                    (v),
                    (
                        (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                            .bind_parameter_object(),
                    )
                ));
                let mut a: i32 = 0;
                let mut b: i32 = 0;
                if (select_receiver != 0) {
                    {
                        temporary!(__tmp_2: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        temporary!(__tmp_1: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
                        {
                            let mut __v: BidirectionalIterator<(i32, CxxVector<i32>)> =
                                ZeroInitialization::zero_init();
                            {
                                let mut __tmp_0 = {
                                    receiver_0(
                                        (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                        (&mut v as *mut CxxVector<i32>),
                                        (&mut a as *mut i32),
                                    )
                                };
                                let _ = (temporary!(
                                    __tmp_1,
                                    Constructor::construct(
                                        (&raw mut __tmp_1),
                                        ((temporary!(
                                            __tmp_2,
                                            hint_1(
                                                &raw mut __tmp_2,
                                                (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                                (&mut v as *mut CxxVector<i32>),
                                                (&mut b as *mut i32),
                                            )
                                        ))
                                        .bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object();
                                (&raw mut __v).write(
                                    (*__tmp_0)
                                        .emplace(map_emplace_constructed::<
                                            (i32, CxxVector<i32>),
                                            CxxAllocator<(i32, CxxVector<i32>)>,
                                            OrphanRuleMarker,
                                            _,
                                        >((
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_3 = 1)),
                                            <LvalueRef<CxxVector<i32>>>::bind(&mut v),
                                        )))
                                        .0,
                                )
                            };
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_5: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        temporary!(__tmp_4: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
                        {
                            let mut __v: BidirectionalIterator<(i32, CxxVector<i32>)> =
                                ZeroInitialization::zero_init();
                            {
                                let _ = (temporary!(
                                    __tmp_4,
                                    Constructor::construct(
                                        (&raw mut __tmp_4),
                                        ((temporary!(
                                            __tmp_5,
                                            hint_1(
                                                &raw mut __tmp_5,
                                                (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                                (&mut v as *mut CxxVector<i32>),
                                                (&mut b as *mut i32),
                                            )
                                        ))
                                        .bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object();
                                (&raw mut __v).write(
                                    (m).emplace(map_emplace_constructed::<
                                        (i32, CxxVector<i32>),
                                        CxxAllocator<(i32, CxxVector<i32>)>,
                                        OrphanRuleMarker,
                                        _,
                                    >((
                                        <RvalueRef<i32>>::bind(temporary!(__tmp_6 = 1)),
                                        <LvalueRef<CxxVector<i32>>>::bind(&mut v),
                                    )))
                                    .0,
                                )
                            };
                        }
                    };
                }
                let inserted: *const CxxVector<i32> =
                    &raw const (*(m).get(&(1)).expect("out of range!")).1;
                libc::printf(
                    c"receiver=%d hint=%d source=%d inserted=%d\n".as_ptr() as *const libc::c_char,
                    (a),
                    (b),
                    (*CxxVector::element((&mut v).bind_lvalue(), (2_usize))),
                    (*CxxVector::element_const((inserted).bind_lvalue_const(), (2_usize))),
                );
            }
            select_receiver.prefix_dec();
        }
    }
    0
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, CxxVector<i32>)>,
        (RvalueRef<i32>, LvalueRef<CxxVector<i32>>),
        OrphanRuleMarker,
    > for (i32, CxxVector<i32>)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, CxxVector<i32>)>>,
        p: *mut (i32, CxxVector<i32>),
        __args: (RvalueRef<i32>, LvalueRef<CxxVector<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, CxxVector<i32>)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut CxxVector<i32>);
        &({
            let __p: *mut (i32, CxxVector<i32>) = (p as *mut ::libc::c_void).cast();
            (__p).write(((cpp_move!(args_2)), ((*args_3).clone())));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
