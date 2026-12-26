extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn select_rows_0(
    mut rows: Ptr<CxxVector<CxxVector<i32>>>,
    mut calls: Ptr<i32>,
) -> Ptr<CxxVector<CxxVector<i32>>> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    (CxxVector::element(
        ((CxxVector::element(((rows).clone()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        (2_usize),
    ))
    .as_pointer()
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
                object!(rows, (CxxVector<CxxVector<i32>>), |rows| {
                    temporary!(__tmp_0: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
                    Constructor::construct(
                        (rows.clone()),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(__tmp_0, {
                                Constructor::construct(
                                    (__tmp_0.as_pointer().decay().offset(0)),
                                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                                        ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3]))))
                                            .decay()),
                                        3,
                                    ))))
                                    .as_pointer())
                                    .bind_parameter_object(),),
                                );
                            })
                            .decay()),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    )
                });
                CxxVector::reserve((rows.as_pointer()).bind_lvalue(), (2_usize));
                let calls: Value<i32> = Rc::new(RefCell::new(0));
                if (bound != 0) {
                    let mut receiver: Ptr<CxxVector<CxxVector<i32>>> =
                        ({ select_rows_0((rows.as_pointer()), (calls.as_pointer())) });
                    {
                        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_2: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::emplace_back(
                            ((receiver).clone()).bind_lvalue(),
                            (
                                <RvalueRef<Ptr<i32>>>::bind(temporary!(
                                    __tmp_1 = Rc::new(RefCell::new(CxxVector::data(
                                        ((CxxVector::element(
                                            (rows.as_pointer()).bind_lvalue(),
                                            (0_usize)
                                        ))
                                        .as_pointer())
                                        .bind_lvalue()
                                    )))
                                )),
                                <RvalueRef<Ptr<i32>>>::bind(temporary!(
                                    __tmp_2 = Rc::new(RefCell::new(
                                        CxxVector::data(
                                            ((CxxVector::element(
                                                (rows.as_pointer()).bind_lvalue(),
                                                (0_usize)
                                            ))
                                            .as_pointer())
                                            .bind_lvalue()
                                        )
                                        .offset((3) as isize)
                                    ))
                                )),
                            ),
                        );
                    };
                } else {
                    {
                        temporary!(__tmp_3: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_4: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::emplace_back(
                            ({ select_rows_0((rows.as_pointer()), (calls.as_pointer())) })
                                .bind_lvalue(),
                            (
                                <RvalueRef<Ptr<i32>>>::bind(temporary!(
                                    __tmp_3 = Rc::new(RefCell::new(CxxVector::data(
                                        ((CxxVector::element(
                                            (rows.as_pointer()).bind_lvalue(),
                                            (0_usize)
                                        ))
                                        .as_pointer())
                                        .bind_lvalue()
                                    )))
                                )),
                                <RvalueRef<Ptr<i32>>>::bind(temporary!(
                                    __tmp_4 = Rc::new(RefCell::new(
                                        CxxVector::data(
                                            ((CxxVector::element(
                                                (rows.as_pointer()).bind_lvalue(),
                                                (0_usize)
                                            ))
                                            .as_pointer())
                                            .bind_lvalue()
                                        )
                                        .offset((3) as isize)
                                    ))
                                )),
                            ),
                        );
                    };
                }
                printf!(
                    b"source=%d inserted=%d calls=%d\n",
                    (CxxVector::element(
                        ((CxxVector::element((rows.as_pointer()).bind_lvalue(), (0_usize)))
                            .as_pointer())
                        .bind_lvalue(),
                        (2_usize)
                    )
                    .read()),
                    (CxxVector::element(
                        ((CxxVector::element((rows.as_pointer()).bind_lvalue(), (1_usize)))
                            .as_pointer())
                        .bind_lvalue(),
                        (2_usize)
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
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<i32>>,
        (RvalueRef<Ptr<i32>>, RvalueRef<Ptr<i32>>),
        OrphanRuleMarker,
    > for CxxVector<i32>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<i32>>>,
        p: Ptr<CxxVector<i32>>,
        __args: (RvalueRef<Ptr<i32>>, RvalueRef<Ptr<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<i32>>();
            {
                temporary!(__tmp_5: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_6: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    Constructor::construct((__p.clone()), ());
                    let __pos: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(CxxVector::end((__p.clone()).bind_lvalue())));
                    CxxVector::insert_iterators(
                        (__p.clone()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(__tmp_5 = Rc::new(RefCell::new((args_2.read())))))
                            .bind_parameter_object(),
                        (temporary!(__tmp_6 = Rc::new(RefCell::new((args_3.read())))))
                            .bind_parameter_object(),
                    );
                }
            };
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
