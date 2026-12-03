extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let mut source: i32 = 1;
    let mut target: i32 = source;
    assert!((target == 1));
    assert!((source == 1));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(8)]
pub struct p9_move_trivially_copyable_Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn test_1() {
    let mut source: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 1, y: 2 };
    let mut target: p9_move_trivially_copyable_Point = source;
    assert!((target.x == 1) && (target.y == 2));
    assert!((source.x == 1) && (source.y == 2));
    let mut assigned: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 0, y: 0 };
    let mut other: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 3, y: 4 };
    assigned = other;
    assert!((assigned.x == 3) && (assigned.y == 4));
    assert!((other.x == 3) && (other.y == 4));
    let points: Value<Vec<p9_move_trivially_copyable_Point>> = Rc::new(RefCell::new(Vec::new()));
    let element: Value<p9_move_trivially_copyable_Point> =
        Rc::new(RefCell::new(p9_move_trivially_copyable_Point {
            x: 5,
            y: 6,
        }));
    MoveConstructible::push_moved(&points.as_pointer(), element.as_pointer());
    assert!(
        ({ { (*points.borrow())[0_usize] }.x } == 5)
            && ({ { (*points.borrow())[0_usize] }.y } == 6)
    );
    assert!(({ (*element.borrow()).x } == 5) && ({ (*element.borrow()).y } == 6));
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct p10_move_constructor_A {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p10_move_constructor_A {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
    }
}
impl ConvertibleTo<p10_move_constructor_A> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p10_move_constructor_A {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p10_move_constructor_A as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p10_move_constructor_A> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p10_move_constructor_A {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p10_move_constructor_A as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p10_move_constructor_A> for RvalueRef<i32> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for p10_move_constructor_A {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<p10_move_constructor_A>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl MoveConstructible for p10_move_constructor_A {}
impl ConvertibleTo<p10_move_constructor_A> for RvalueRef<p10_move_constructor_A> {}
pub fn test_2() {
    object!(source, p10_move_constructor_A, (i32,), (1,));
    object!(
        target,
        p10_move_constructor_A = <RvalueRef<p10_move_constructor_A>>::bind(source.as_pointer())
    );
    assert!(({ (*target.borrow()).value } == 1));
    assert!(({ (*source.borrow()).value } == 0));
    let values: Value<Vec<p10_move_constructor_A>> = Rc::new(RefCell::new(Vec::new()));
    object!(element, p10_move_constructor_A, (i32,), (2,));
    MoveConstructible::push_moved(&values.as_pointer(), element.as_pointer());
    assert!(({ (*values.borrow())[0_usize].value } == 2));
    assert!(({ (*element.borrow()).value } == 0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
