extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_reference_const_cast_Pair {
    #[offset(0)]
    pub x: i32,
}
pub fn take_0(r: Ptr<i32>) {
    r.write(8);
}
pub fn test_1() {
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let cr: Ptr<i32> = v.as_pointer();
    cr.write(2);
    assert!(({ ((*v.borrow()) == 2) }));
    ({ take_0((cr).clone()) });
    assert!(({ ((*v.borrow()) == 8) }));
    let pair: Value<p4_reference_const_cast_Pair> =
        Rc::new(RefCell::new(p4_reference_const_cast_Pair { x: 1 }));
    let cpair: Ptr<p4_reference_const_cast_Pair> = pair.as_pointer();
    field!(cpair, x).write(2);
    assert!(({ (*pair.borrow()).x } == 2));
    object!(vec_, CxxVector<i32>, |vec_| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (vec_.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1,]))));
                            __tmp_1.decay()
                        },
                        1
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let cvec: Ptr<CxxVector<i32>> = vec_.as_pointer();
    {
        temporary!(__tmp_2: Value<i32 >);
        CxxVector::push_back_rvalue(
            ((cvec).clone()).bind_lvalue(),
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(2)));
                __tmp_2.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    assert!((CxxVector::size((vec_.as_pointer()).bind_lvalue_const()) == 2_usize));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
