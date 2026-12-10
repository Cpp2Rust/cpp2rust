extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn second_row_0() -> Ptr<i32> {
    object!(rows, CxxVector<CxxVector<i32>>, |rows| {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > );
        temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_5: Value<Box<[ i32 ]> > );
        temporary!(__tmp_4: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_1: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<CxxVector<i32>> >);
        Constructor::constructor(
            (rows.clone()),
            (({
                temporary!(
                    __tmp_0 =
                        Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(__tmp_1, {
                                    Constructor::constructor(
                                        (__tmp_1.as_pointer().decay().offset(0)),
                                        (({
                                            temporary!(
                                                __tmp_2 =
                                                    Rc::new(RefCell::new(CxxInitializerList::new(
                                                        {
                                                            temporary!(
                                                                __tmp_3 = Rc::new(RefCell::new(
                                                                    Box::new([1, 2, 3,])
                                                                ))
                                                            );
                                                            __tmp_3.decay()
                                                        },
                                                        3
                                                    )))
                                            );
                                            __tmp_2.as_pointer()
                                        })
                                        .bind_parameter_object(),),
                                    );
                                    Constructor::constructor(
                                        (__tmp_1.as_pointer().decay().offset(1)),
                                        (({
                                            temporary!(
                                                __tmp_4 =
                                                    Rc::new(RefCell::new(CxxInitializerList::new(
                                                        {
                                                            temporary!(
                                                                __tmp_5 = Rc::new(RefCell::new(
                                                                    Box::new([4, 5, 6,])
                                                                ))
                                                            );
                                                            __tmp_5.decay()
                                                        },
                                                        3
                                                    )))
                                            );
                                            __tmp_4.as_pointer()
                                        })
                                        .bind_parameter_object(),),
                                    );
                                });
                                __tmp_1.decay()
                            },
                            2
                        )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    return CxxVector::data(
        (CxxVector::element((rows.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Ptr<i32> = ({ second_row_0() });
    return (elem!(p, 0).read());
}
pub fn __cpp2rust_init_globals() {}
