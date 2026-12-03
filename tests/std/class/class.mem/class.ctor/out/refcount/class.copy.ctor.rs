extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Default,
)]
#[memberwise(move_constructor)]
#[byte_size(4)]
pub struct p11_defaulted_move_constructor_is_trivial_MoveOnly {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p11_defaulted_move_constructor_is_trivial_MoveOnly {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
    }
}
impl ConvertibleTo<p11_defaulted_move_constructor_is_trivial_MoveOnly> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)>
    for p11_defaulted_move_constructor_is_trivial_MoveOnly
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p11_defaulted_move_constructor_is_trivial_MoveOnly as ConstructibleFrom<(i32 ,)>>::constructor(this, (copy_constructed(src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p11_defaulted_move_constructor_is_trivial_MoveOnly> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p11_defaulted_move_constructor_is_trivial_MoveOnly {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p11_defaulted_move_constructor_is_trivial_MoveOnly as ConstructibleFrom<(i32 ,)>>::constructor(this, (move_constructed(&src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p11_defaulted_move_constructor_is_trivial_MoveOnly> for RvalueRef<i32> {}
pub fn pass_0(
    object: p11_defaulted_move_constructor_is_trivial_MoveOnly,
) -> p11_defaulted_move_constructor_is_trivial_MoveOnly {
    let object: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> =
        Rc::new(RefCell::new(object));
    return {
        let __v: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> = Rc::new(RefCell::new(
            <p11_defaulted_move_constructor_is_trivial_MoveOnly>::zero_init(),
        ));
        ConvertibleTo::convert(
            <RvalueRef<p11_defaulted_move_constructor_is_trivial_MoveOnly>>::bind(
                object.as_pointer(),
            ),
            __v.as_pointer(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn test_1() {
    let mut result: p11_defaulted_move_constructor_is_trivial_MoveOnly = ({
        pass_0({
            let __v: Value<p11_defaulted_move_constructor_is_trivial_MoveOnly> = Rc::new(
                RefCell::new(<p11_defaulted_move_constructor_is_trivial_MoveOnly>::zero_init()),
            );
            <p11_defaulted_move_constructor_is_trivial_MoveOnly as ConstructibleFrom<(i32 ,)>>::constructor(__v.as_pointer(), (7 ,)) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    assert!((result.value == 7));
}
pub fn read_by_value_2(it: RandomAccessIterator<i32>) -> i32 {
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(it));
    return (({ (*it.borrow()).iter_deref() }).read());
}
pub fn test_3() {
    let source: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3])));
    let moved: Value<Vec<i32>> = Rc::new(RefCell::new((*source.borrow_mut()).clone()));
    assert!(({ ((*moved.borrow()).len() == 3_usize) }));
    assert!(({ ((*source.borrow()).len() == 3_usize) }));
    let values: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([7, 8])));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(values.decay().begin()));
    assert!((({ read_by_value_2({ (*it.borrow()).clone() },) }) == 7));
    assert!(((({ (*it.borrow()).iter_deref() }).read()) == 7));
    let moved_it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*it.borrow()).clone()));
    assert!(((({ (*moved_it.borrow()).iter_deref() }).read()) == 7));
    assert!(((({ (*it.borrow()).iter_deref() }).read()) == 7));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
