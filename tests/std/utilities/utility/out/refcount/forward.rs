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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
    let points: Value<
        CxxVector<
            p9_move_trivially_copyable_Point,
            CxxStdAllocator<p9_move_trivially_copyable_Point>,
        >,
    > = Rc::new(RefCell::new({
        object!(__v, CxxVector<p9_move_trivially_copyable_Point , CxxStdAllocator<p9_move_trivially_copyable_Point > >);
        move_constructed(&__v.as_pointer())
    }));
    let element: Value<p9_move_trivially_copyable_Point> =
        Rc::new(RefCell::new(p9_move_trivially_copyable_Point {
            x: 5,
            y: 6,
        }));
    CxxVector::push_back_rvalue(
        (points.as_pointer()).bind::<LvalueRef<
            CxxVector<
                p9_move_trivially_copyable_Point,
                CxxStdAllocator<p9_move_trivially_copyable_Point>,
            >,
        >>(),
        (element.as_pointer()).bind::<RvalueRef<p9_move_trivially_copyable_Point>>(),
    );
    assert!(
        (CxxVector::element(
            (points.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    p9_move_trivially_copyable_Point,
                    CxxStdAllocator<p9_move_trivially_copyable_Point>,
                >,
            >>(),
            0_usize
        )
        .with(|__s| __s.x)
            == 5)
            && (CxxVector::element(
                (points.as_pointer()).bind::<LvalueRef<
                    CxxVector<
                        p9_move_trivially_copyable_Point,
                        CxxStdAllocator<p9_move_trivially_copyable_Point>,
                    >,
                >>(),
                0_usize
            )
            .with(|__s| __s.y)
                == 6)
    );
    assert!(({ (*element.borrow()).x } == 5) && ({ (*element.borrow()).y } == 6));
}
#[derive(CppRecord, DefaultInitializable, Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, RvalueRef<p10_move_constructor_A >)]
#[byte_size(4)]
pub struct p10_move_constructor_A {
    #[offset(0)]
    pub value: i32,
}
impl p10_move_constructor_A {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<p10_move_constructor_A>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
pub fn test_2() {
    object!(source, p10_move_constructor_A::constructor_1(1));
    object!(
        target,
        p10_move_constructor_A::constructor_2(RvalueRef::bind(source.as_pointer()))
    );
    assert!(({ (*target.borrow()).value } == 1));
    assert!(({ (*source.borrow()).value } == 0));
    let values: Value<CxxVector<p10_move_constructor_A, CxxStdAllocator<p10_move_constructor_A>>> =
        Rc::new(RefCell::new({
            object!(__v, CxxVector<p10_move_constructor_A , CxxStdAllocator<p10_move_constructor_A > >);
            move_constructed(&__v.as_pointer())
        }));
    object!(element, p10_move_constructor_A::constructor_1(2));
    CxxVector::push_back_rvalue((values .as_pointer() ).bind::<LvalueRef<CxxVector<p10_move_constructor_A , CxxStdAllocator<p10_move_constructor_A > >>>(), (element .as_pointer() ).bind::<RvalueRef<p10_move_constructor_A >>()) ;
    assert!(
        (CxxVector::element(
            (values.as_pointer()).bind::<LvalueRef<
                CxxVector<p10_move_constructor_A, CxxStdAllocator<p10_move_constructor_A>>,
            >>(),
            0_usize
        )
        .with(|__s| __s.value)
            == 2)
    );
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
