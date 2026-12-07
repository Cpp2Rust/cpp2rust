extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn set_0(r: Ptr<i32>) {
    r.write(7);
}
pub fn take_1(r: Ptr<i32>) {
    r.write(8);
}
pub fn test_2() {
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let cr: Ptr<i32> = v.as_pointer();
    ({ set_0((cr).clone()) });
    assert!(({ ((*v.borrow()) == 7) }));
    ({ take_1((cr).clone()) });
    assert!(({ ((*v.borrow()) == 8) }));
    let vec_: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let cvec: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = vec_.as_pointer();
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            ((cvec).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    assert!(
        (CxxVector::size(
            (vec_.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 2_usize)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
