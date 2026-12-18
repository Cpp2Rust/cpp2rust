extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(
        source,
        ((Value<Option<Value<i32>>>, Value<i32>)),
        |source| (source.clone()).write((
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Option<Value<i32>>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((Ptr::alloc(1)).to_owned_opt());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            )),
            Rc::new(RefCell::new((2)))
        ))
    );
    object!(
        pairs,
        (CxxVector<(Value<Option<Value<i32>>>, Value<i32>)>),
        |pairs| DefaultConstructible::default_constructor((pairs.clone()))
    );
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<(Value<Option<Value<i32>>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<(Value<Option<Value<i32>>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<(Value<Option<Value<i32>>>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                (pairs.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    CopyConstructible::copy_constructor(
                        (__tmp_0.as_pointer()),
                        (temporary!(
                            __tmp_1,
                            (__tmp_1.as_pointer())
                                .write(CxxVector::end((pairs.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (source.as_pointer()).bind_rvalue(),
            ));
        }
    };
    assert!(
        ((({
            (*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
                .upgrade()
                .deref())
            .0
            .borrow())
            .as_pointer()
        })
        .read())
            == 1)
    );
    assert!(({ (*(*source.borrow()).0.borrow()).is_none() }));
    assert!(({ ((*(*source.borrow()).1.borrow()) == 2) }));
}
pub fn test_1() {
    object!(
        source,
        ((Value<Option<Value<i32>>>, Value<i32>)),
        |source| (source.clone()).write((
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Option<Value<i32>>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((Ptr::alloc(1)).to_owned_opt());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            )),
            Rc::new(RefCell::new((2)))
        ))
    );
    object!(
        pairs,
        (CxxVector<(Value<Option<Value<i32>>>, Value<i32>)>),
        |pairs| DefaultConstructible::default_constructor((pairs.clone()))
    );
    CxxVector::push_back_rvalue(
        (pairs.as_pointer()).bind_lvalue(),
        (source.as_pointer()).bind_rvalue(),
    );
    assert!(
        ((({
            (*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
                .upgrade()
                .deref())
            .0
            .borrow())
            .as_pointer()
        })
        .read())
            == 1)
    );
    assert!(({ (*(*source.borrow()).0.borrow()).is_none() }));
    assert!(({ ((*(*source.borrow()).1.borrow()) == 2) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
