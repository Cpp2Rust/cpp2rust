extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let source: Value<(Value<Option<Value<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(Ptr::alloc(1).to_owned_opt())),
        Rc::new(RefCell::new(2)),
    )));
    object!(pairs, std_vector_std_pair_std_unique_ptr_int__std_default_delete_int____int___std_allocator_std_pair_std_unique_ptr_int__std_default_delete_int____int___, |pairs| DefaultConstructible::default_constructor(Ptr::clone(&pairs.clone())) );
    CxxVector::insert_rvalue(
        (pairs.as_pointer()).bind_lvalue(),
        <RandomAccessIterator<(Value<Option<Value<i32>>>, Value<i32>)>>::from(CxxVector::end(
            (pairs.as_pointer()).bind_lvalue(),
        )),
        (source.as_pointer()).bind_rvalue(),
    );
    assert!(
        ((({
            (*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), 0_usize)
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
    let source: Value<(Value<Option<Value<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(Ptr::alloc(1).to_owned_opt())),
        Rc::new(RefCell::new(2)),
    )));
    object!(pairs, std_vector_std_pair_std_unique_ptr_int__std_default_delete_int____int___std_allocator_std_pair_std_unique_ptr_int__std_default_delete_int____int___, |pairs| DefaultConstructible::default_constructor(Ptr::clone(&pairs.clone())) );
    CxxVector::push_back_rvalue(
        (pairs.as_pointer()).bind_lvalue(),
        (source.as_pointer()).bind_rvalue(),
    );
    assert!(
        ((({
            (*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), 0_usize)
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
