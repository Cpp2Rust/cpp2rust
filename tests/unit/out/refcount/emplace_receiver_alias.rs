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
    return rows;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(rows, (CxxVector<CxxVector<i32>>), |rows| {
        temporary!(__tmp_0: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::constructor(
            (rows.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_0, {
                    Constructor::constructor(
                        (__tmp_0.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay()),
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
    let mut alias: Ptr<CxxVector<CxxVector<i32>>> = (rows.as_pointer());
    {
        temporary!(__tmp_2: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_1 = { ({ select_rows_0((alias).clone(), (calls.as_pointer())) }) };
            let __init: Value<CxxVector<i32>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    DefaultConstructible::default_constructor((__v.as_pointer()));
                    let __pos: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                    ));
                    CxxVector::insert_iterators(
                        (__v.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(
                            __tmp_2 = Rc::new(RefCell::new(CxxVector::data(
                                ((CxxVector::element(((alias).clone()).bind_lvalue(), (0_usize))
                                    .bind_lvalue())
                                .as_pointer())
                                .bind_lvalue()
                            )))
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_3 = Rc::new(RefCell::new(
                                CxxVector::data(
                                    ((CxxVector::element(
                                        ((alias).clone()).bind_lvalue(),
                                        (0_usize)
                                    )
                                    .bind_lvalue())
                                    .as_pointer())
                                    .bind_lvalue()
                                )
                                .offset((3) as isize)
                            ))
                        ))
                        .bind_parameter_object(),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            let __arg0 = __arg0.as_pointer();
                            __return.write((__arg0.read()));
                        },
                    );
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::push_back_rvalue(
                ((__tmp_1).clone()).bind_lvalue(),
                RvalueRef::<CxxVector<i32>>::bind(__init.as_pointer()),
            )
        }
    };
    printf!(
        b"calls=%d size=%zu last=%d\n",
        (*calls.borrow()),
        CxxVector::size((rows.as_pointer()).bind_lvalue_const()),
        ((CxxVector::element(
            ((CxxVector::element((rows.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read())
    );
    0
}
pub fn __cpp2rust_init_globals() {}
