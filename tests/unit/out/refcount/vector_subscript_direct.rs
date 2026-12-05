extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn sum(this: Ptr<Self>) -> i32 {
        return (this.with(|__s| __s.x) + this.with(|__s| __s.y));
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub values: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub points: Vec<Point>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        {
            Holder {
                values: Vec::new(),
                points: Vec::new(),
            }
        }
    }
}
pub fn push_and_index_0(v: Ptr<Vec<i32>>) -> i32 {
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(42));
        MoveConstructible::push_moved(&v, __tmp_0.as_pointer())
    });
    return ((((*v.upgrade().deref()).len()) as i32) - 1);
}
pub fn sum_ref_1(v: Ptr<Vec<i32>>) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { (*v.upgrade().deref()).len() }) {
            'for_body: {
                s += (index!(v, i).read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1, 2, 3])));
    (*v.borrow_mut())[0_usize] = 10;
    assert!(({ (*v.borrow())[0_usize] } == 10));
    (*v.borrow_mut())[1_usize] += 5;
    (*v.borrow_mut())[2_usize].postfix_inc();
    assert!(({ (*v.borrow())[1_usize] } == 7) && ({ (*v.borrow())[2_usize] } == 4));
    (*v.borrow_mut())[0_usize] = { (*v.borrow())[1_usize] };
    assert!(({ (*v.borrow())[0_usize] } == 7));
    (*v.borrow_mut())[1_usize] = 0;
    assert!(((elem!(v.decay(), ({ (*v.borrow())[1_usize] } as usize)).read()) == 7));
    let mut i: i32 = 0;
    elem!(v.decay(), (i.postfix_inc() as usize)).write(3);
    assert!((i == 1) && ({ (*v.borrow())[0_usize] } == 3));
    assert!(
        ((elem!(
            v.decay(),
            (({ push_and_index_0(v.as_pointer(),) }) as usize)
        )
        .read())
            == 42)
    );
    elem!(
        v.decay(),
        (({ push_and_index_0(v.as_pointer(),) }) as usize)
    )
    .write(5);
    assert!(({ ((*v.borrow()).len() == 5_usize) && ({ (*v.borrow())[4_usize] } == 5) }));
    let mut p: Ptr<i32> = (v.decay().offset(2_usize));
    p.write(9);
    assert!(({ (*v.borrow())[2_usize] } == 9));
    assert!((({ sum_ref_1(v.as_pointer(),) }) == ((((3 + 0) + 9) + 42) + 5)));
    let h: Value<Holder> = Rc::new(RefCell::new(<Holder>::default()));
    (*h.borrow_mut()).values.resize_with(2_usize, || 0_i32);
    vec_elem!(h.as_pointer(), values, 1_usize).write(6);
    ({
        let __tmp_1: Value<Point> = Rc::new(RefCell::new(Point { x: 1, y: 2 }));
        MoveConstructible::push_moved(
            &field_ref!(h.as_pointer(), points).as_pointer(),
            (__tmp_1.as_pointer()),
        )
    });
    field!(vec_elem!(h.as_pointer(), points, 0_usize), y).write(5);
    assert!(((vec_elem!(h.as_pointer(), values, 1_usize).read()) == 6));
    assert!((({ Point::sum(field_ref!(h.as_pointer(), points).decay().offset(0_usize),) }) == 6));
    let mut hp: Ptr<Holder> = (h.as_pointer());
    vec_elem!(hp, values, 0_usize).write(((vec_elem!(hp, values, 1_usize).read()) + 1));
    field!(vec_elem!(hp, points, 0_usize), x).write((vec_elem!(hp, values, 0_usize).read()));
    assert!(
        ((vec_elem!(h.as_pointer(), values, 0_usize).read()) == 7)
            && (vec_elem!(h.as_pointer(), points, 0_usize).with(|__s| __s.x) == 7)
    );
    let mut q: Point = vec_elem!(h.as_pointer(), points, 0_usize).read();
    q.x = 0;
    assert!((vec_elem!(h.as_pointer(), points, 0_usize).with(|__s| __s.x) == 7));
    let grid: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
    match (Rc::new(RefCell::new(
        (0..3_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0)).as_pointer().clone()))
            .collect(),
    ))
    .as_pointer(),)
    {
        (__tmp_2,) => MoveConstructible::push_moved(&grid.as_pointer(), (__tmp_2).clone()),
    };
    match (Rc::new(RefCell::new(
        (0..3_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0)).as_pointer().clone()))
            .collect(),
    ))
    .as_pointer(),)
    {
        (__tmp_3,) => MoveConstructible::push_moved(&grid.as_pointer(), (__tmp_3).clone()),
    };
    index!(elem!(grid.decay(), 1_usize), 2_usize).write(8);
    assert!(
        ((index!(elem!(grid.decay(), 1_usize), 2_usize).read()) == 8)
            && ((index!(elem!(grid.decay(), 0_usize), 2_usize).read()) == 0)
    );
    index!(elem!(grid.decay(), 0_usize), 1_usize)
        .write((index!(elem!(grid.decay(), 1_usize), 2_usize).read()));
    {
        let __rhs = (index!(elem!(grid.decay(), 0_usize), 1_usize).read());
        index!(elem!(grid.decay(), 1_usize), 0_usize).with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        ((index!(elem!(grid.decay(), 0_usize), 1_usize).read()) == 8)
            && ((index!(elem!(grid.decay(), 1_usize), 0_usize).read()) == 8)
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from([4, 5, 6])));
    (*a.borrow_mut())[1_usize] = ({ (*a.borrow())[0_usize] } + { (*a.borrow())[2_usize] });
    assert!(({ (*a.borrow())[1_usize] } == 10));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
