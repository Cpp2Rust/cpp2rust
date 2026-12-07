extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn select_rows_0(
    mut rows: Ptr<
        CxxVector<
            CxxVector<i32, CxxStdAllocator<i32>>,
            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
        >,
    >,
    mut calls: Ptr<i32>,
) -> Ptr<
    CxxVector<
        CxxVector<i32, CxxStdAllocator<i32>>,
        CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
    >,
> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(
        (CxxVector::element(
            ((rows).clone()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            0_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        2_usize,
    )
    .write(9);
    return rows;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut bound: i32 = 0;
        'loop_: while (bound < 2) {
            'for_body: {
                let rows: Value<
                    CxxVector<
                        CxxVector<i32, CxxStdAllocator<i32>>,
                        CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                    >,
                > = Rc::new(RefCell::new({
                    object!(
                        __v,
                        CxxVector<
                            CxxVector<i32, CxxStdAllocator<i32>>,
                            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                        >,
                        |__this| {
                            Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ {object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , 3 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) )); move_constructed(&__v.as_pointer())} , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<CxxVector<i32 , CxxStdAllocator<i32 > > >>>(),) )
                        }
                    );
                    move_constructed(&__v.as_pointer())
                }));
                CxxVector::reserve(
                    (rows.as_pointer()).bind::<LvalueRef<
                        CxxVector<
                            CxxVector<i32, CxxStdAllocator<i32>>,
                            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                        >,
                    >>(),
                    2_usize,
                );
                let calls: Value<i32> = Rc::new(RefCell::new(0));
                if (bound != 0) {
                    let mut receiver: Ptr<
                        CxxVector<
                            CxxVector<i32, CxxStdAllocator<i32>>,
                            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                        >,
                    > = ({ select_rows_0((rows.as_pointer()), (calls.as_pointer())) });
                    {
                        let __init: Value<CxxVector<i32, CxxStdAllocator<i32>>> =
                            Rc::new(RefCell::new({
                                object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                                CxxVector::insert_iterators(
                                    LvalueRef::bind(__v.as_pointer()),
                                    CxxVector::end(LvalueRef::bind(__v.as_pointer())),
                                    CxxVector::data(
                                        (CxxVector::element(
                                            (rows.as_pointer()).bind::<LvalueRef<
                                                CxxVector<
                                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                                    CxxStdAllocator<
                                                        CxxVector<i32, CxxStdAllocator<i32>>,
                                                    >,
                                                >,
                                            >>(
                                            ),
                                            0_usize,
                                        ))
                                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                                    ),
                                    CxxVector::data(
                                        (CxxVector::element(
                                            (rows.as_pointer()).bind::<LvalueRef<
                                                CxxVector<
                                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                                    CxxStdAllocator<
                                                        CxxVector<i32, CxxStdAllocator<i32>>,
                                                    >,
                                                >,
                                            >>(
                                            ),
                                            0_usize,
                                        ))
                                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                                    )
                                    .offset((3) as isize),
                                );
                                move_constructed(&__v.as_pointer())
                            }));
                        object!(@guard __init);
                        CxxVector::push_back_rvalue(
                            ((receiver).clone()).bind::<LvalueRef<
                                CxxVector<
                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                                >,
                            >>(),
                            RvalueRef::<CxxVector<i32, CxxStdAllocator<i32>>>::bind(
                                __init.as_pointer(),
                            ),
                        )
                    };
                } else {
                    {
                        let mut __tmp_0 =
                            { ({ select_rows_0((rows.as_pointer()), (calls.as_pointer())) }) };
                        let __init: Value<CxxVector<i32, CxxStdAllocator<i32>>> =
                            Rc::new(RefCell::new({
                                object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                                CxxVector::insert_iterators(
                                    LvalueRef::bind(__v.as_pointer()),
                                    CxxVector::end(LvalueRef::bind(__v.as_pointer())),
                                    CxxVector::data(
                                        (CxxVector::element(
                                            (rows.as_pointer()).bind::<LvalueRef<
                                                CxxVector<
                                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                                    CxxStdAllocator<
                                                        CxxVector<i32, CxxStdAllocator<i32>>,
                                                    >,
                                                >,
                                            >>(
                                            ),
                                            0_usize,
                                        ))
                                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                                    ),
                                    CxxVector::data(
                                        (CxxVector::element(
                                            (rows.as_pointer()).bind::<LvalueRef<
                                                CxxVector<
                                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                                    CxxStdAllocator<
                                                        CxxVector<i32, CxxStdAllocator<i32>>,
                                                    >,
                                                >,
                                            >>(
                                            ),
                                            0_usize,
                                        ))
                                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                                    )
                                    .offset((3) as isize),
                                );
                                move_constructed(&__v.as_pointer())
                            }));
                        object!(@guard __init);
                        CxxVector::push_back_rvalue(
                            ((__tmp_0).clone()).bind::<LvalueRef<
                                CxxVector<
                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                                >,
                            >>(),
                            RvalueRef::<CxxVector<i32, CxxStdAllocator<i32>>>::bind(
                                __init.as_pointer(),
                            ),
                        )
                    };
                }
                printf!(
                    b"source=%d inserted=%d calls=%d\n",
                    (CxxVector::element(
                        (CxxVector::element(
                            (rows.as_pointer()).bind::<LvalueRef<
                                CxxVector<
                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                                >,
                            >>(),
                            0_usize
                        ))
                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        2_usize
                    )
                    .read()),
                    (CxxVector::element(
                        (CxxVector::element(
                            (rows.as_pointer()).bind::<LvalueRef<
                                CxxVector<
                                    CxxVector<i32, CxxStdAllocator<i32>>,
                                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                                >,
                            >>(),
                            1_usize
                        ))
                        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                        2_usize
                    )
                    .read()),
                    (*calls.borrow())
                );
            }
            bound.prefix_inc();
        }
    }
    0
}
pub fn __cpp2rust_init_globals() {}
