#![feature(arbitrary_self_types)]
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
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(72)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
    #[offset(8)]
    #[byte_size(20)]
    #[array_len(5)]
    pub a: Box<[i32]>,
    #[offset(32)]
    #[byte_size(8)]
    pub r: Ptr<i32>,
    #[offset(40)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
    #[offset(48)]
    #[byte_size(8)]
    pub pair: Ptr<Pair>,
    #[offset(56)]
    #[byte_size(16)]
    #[array_len(2)]
    pub ap: Box<[Ptr<i32>]>,
}
impl Pair {
    pub fn method(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        field!(this, x).with_mut(|__v| __v.postfix_inc());
        field!(this, y).with_mut(|__v| {
            __v.prefix_inc();
        });
        array_elem!(this, a, 4).write(1);
        this.with(|__s| __s.r.clone()).write(1);
        field!(this, p).write(Ptr::<i32>::null());
        field!(this, pair).write(Ptr::<Pair>::null());
        array_elem!(this, ap, 0).write(Ptr::<i32>::null());
    }
    pub fn as_val(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.x);
    }
    pub fn as_ref(self: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = self.as_pointer();
        return LvalueRef::bind(field_ptr!(this, x));
    }
    pub fn as_ptr_(self: LvalueRef<Self>) -> Ptr<i32> {
        let this = self.as_pointer();
        return (field_ptr!(this, x));
    }
}
pub fn zero_0() -> i32 {
    return 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct X1 {}
pub fn foo_1(
    mut x1: i32,
    x2: LvalueRef<i32>,
    mut x3: Ptr<i32>,
    p2: LvalueRef<Pair>,
    mut p3: Ptr<Pair>,
) {
    let x2 = x2.as_pointer();
    let p2 = p2.as_pointer();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(1));
    let c1: Value<i32> = Rc::new(RefCell::new((*x1.borrow())));
    let rx1: Ptr<i32> = x1.as_pointer();
    let px1: Value<Ptr<i32>> = Rc::new(RefCell::new((x1.as_pointer())));
    let x2: Value<i32> = Rc::new(RefCell::new((rx1.read())));
    let rx2: Ptr<i32> = (rx1).clone();
    let mut px2: Ptr<i32> = (rx1).clone();
    let mut x3: i32 = ((*px1.borrow()).read());
    let rx3: Ptr<i32> = (*px1.borrow()).clone();
    let mut px3: Ptr<i32> = (*px1.borrow()).clone();
    let mut res: i32 = ((*x1.borrow()) + (*x2.borrow()));
    res = ((*x1.borrow()) + (*x2.borrow()));
    let y1: Value<Pair> = Rc::new(RefCell::new(Pair {
        x: 1,
        y: 2,
        a: Box::<[_]>::from([1, 2, 3, 4, 5]),
        r: x1.as_pointer(),
        p: Ptr::<i32>::null(),
        pair: Ptr::<Pair>::null(),
        ap: Box::<[_]>::from([Ptr::<i32>::null(), Ptr::<i32>::null()]),
    }));
    let mut y4: Pair = Pair {
        x: { (*y1.borrow()).x },
        y: { (*y1.borrow()).y },
        a: Box::<[_]>::from([
            (array_elem!(y1.as_pointer(), a, 0).read()),
            (array_elem!(y1.as_pointer(), a, 1).read()),
            (array_elem!(y1.as_pointer(), a, 2).read()),
            (array_elem!(y1.as_pointer(), a, 3).read()),
            (array_elem!(y1.as_pointer(), a, 4).read()),
        ]),
        r: ({ (*y1.borrow()).r.clone() }).clone(),
        p: { (*y1.borrow()).p.clone() },
        pair: { (*y1.borrow()).pair.clone() },
        ap: Box::<[_]>::from([
            (array_elem!(y1.as_pointer(), ap, 0).read()),
            (array_elem!(y1.as_pointer(), ap, 1).read()),
        ]),
    };
    let ry1: Ptr<Pair> = y1.as_pointer();
    let py1: Value<Ptr<Pair>> = Rc::new(RefCell::new((y1.as_pointer())));
    let y2: Value<Pair> = Rc::new(RefCell::new(Pair {
        x: ry1.with(|__s| __s.x),
        y: ry1.with(|__s| __s.y),
        a: Box::<[_]>::from([
            (array_elem!(ry1, a, 0).read()),
            (array_elem!(ry1, a, 1).read()),
            (array_elem!(ry1, a, 2).read()),
            (array_elem!(ry1, a, 3).read()),
            (array_elem!(ry1, a, 4).read()),
        ]),
        r: (ry1.with(|__s| __s.r.clone())).clone(),
        p: ry1.with(|__s| __s.p.clone()),
        pair: ry1.with(|__s| __s.pair.clone()),
        ap: Box::<[_]>::from([
            (array_elem!(ry1, ap, 0).read()),
            (array_elem!(ry1, ap, 1).read()),
        ]),
    }));
    let ry2: Ptr<Pair> = (ry1).clone();
    let mut py2: Ptr<Pair> = (ry1).clone();
    let y3: Value<Pair> = Rc::new(RefCell::new(Pair {
        x: (*py1.borrow()).with(|__s| __s.x),
        y: (*py1.borrow()).with(|__s| __s.y),
        a: Box::<[_]>::from([
            (array_elem!((*py1.borrow()), a, 0).read()),
            (array_elem!((*py1.borrow()), a, 1).read()),
            (array_elem!((*py1.borrow()), a, 2).read()),
            (array_elem!((*py1.borrow()), a, 3).read()),
            (array_elem!((*py1.borrow()), a, 4).read()),
        ]),
        r: ((*py1.borrow()).with(|__s| __s.r.clone())).clone(),
        p: (*py1.borrow()).with(|__s| __s.p.clone()),
        pair: (*py1.borrow()).with(|__s| __s.pair.clone()),
        ap: Box::<[_]>::from([
            (array_elem!((*py1.borrow()), ap, 0).read()),
            (array_elem!((*py1.borrow()), ap, 1).read()),
        ]),
    }));
    let ry3: Ptr<Pair> = (*py1.borrow()).clone();
    let mut py3: Ptr<Pair> = (*py1.borrow()).clone();
    py3 = Ptr::<Pair>::null();
    let mut ptr2pair: Ptr<Pair> = (py3).clone();
    ({
        foo_1(
            { (*x1.borrow()) },
            LvalueRef::bind(x1.as_pointer()),
            (x1.as_pointer()),
            LvalueRef::bind(y1.as_pointer()),
            (y1.as_pointer()),
        )
    });
    ({
        foo_1(
            (rx1.read()),
            LvalueRef::bind((rx1).clone()),
            (rx1).clone(),
            LvalueRef::bind((ry1).clone()),
            (ry1).clone(),
        )
    });
    ({
        foo_1(
            { ((*px1.borrow()).read()) },
            LvalueRef::bind({ (*px1.borrow()).clone() }),
            { (*px1.borrow()).clone() },
            LvalueRef::bind({ (*py1.borrow()).clone() }),
            { (*py1.borrow()).clone() },
        )
    });
    let cr1: Ptr<i32> = c1.as_pointer();
    let mut cp1: Ptr<i32> = (c1.as_pointer());
    (*x1.borrow_mut()) = (*c1.borrow());
    (*x1.borrow_mut()) = 1;
    (*x1.borrow_mut()) = (cr1.read());
    (*x1.borrow_mut()) = (cp1.read());
    rx1.write({ (*c1.borrow()) });
    rx2.write((cr1.read()));
    rx3.write((cp1.read()));
    (*px1.borrow()).write({ (*c1.borrow()) });
    px2.write((cr1.read()));
    px3.write((cp1.read()));
    (*px1.borrow_mut()) = (c1.as_pointer());
    px2 = (cr1).clone();
    px3 = (cp1).clone();
    (*y1.borrow_mut()).x = 2;
    (*y1.borrow_mut()).y = 3;
    array_elem!(y1.as_pointer(), a, 0).write(100);
    { (*y1.borrow()).r.clone() }.write(10);
    (*y1.borrow_mut()).p = (px3).clone();
    px3 = (px2).clone();
    (*y1.borrow_mut()).pair = (y3.as_pointer());
    field!({ (*y1.borrow()).pair.clone() }, x).write(100);
    field!({ (*y1.borrow()).pair.clone() }, pair).write((y2.as_pointer()));
    field!(
        { (*y1.borrow()).pair.clone() }.with(|__s| (__s).pair.clone()),
        x
    )
    .write(100);
    array_elem!(y1.as_pointer(), ap, 0).write((x1.as_pointer()));
    array_elem!(y1.as_pointer(), ap, 1).write((x2.as_pointer()));
    (array_elem!(y1.as_pointer(), ap, 0).read()).write(0);
    (*c1.borrow_mut()) = ((*x1.borrow()) + 1);
    let j: Value<i32> = Rc::new(RefCell::new(0));
    let mut new_y: Pair = Pair {
        x: 1,
        y: 2,
        a: Box::<[_]>::from([1, 2, 3, 4, 5]),
        r: j.as_pointer(),
        p: Ptr::<i32>::null(),
        pair: Ptr::<Pair>::null(),
        ap: Box::<[_]>::from([Ptr::<i32>::null(), Ptr::<i32>::null()]),
    };
    (*y1.borrow_mut()).x = new_y.x;
    let mut i: u32 = 1_u32;
    array_elem!(y1.as_pointer(), a, i).write(-1_i32);
    (*x1.borrow_mut()).postfix_inc();
    (*x1.borrow_mut()).prefix_inc();
    (*y1.borrow_mut()).x.postfix_inc();
    field!({ (*y1.borrow()).pair.clone() }, pair).write((y2.as_pointer()));
    field!(
        { (*y1.borrow()).pair.clone() }.with(|__s| __s.pair.clone()),
        x
    )
    .write(10);
    ({ y1.as_pointer().bind_lvalue().method() });
    (*y1.borrow_mut()).pair = (y2.as_pointer());
    (*y2.borrow_mut()).pair = (y3.as_pointer());
    ({
        { (*y1.borrow()).pair.clone() }
            .with(|__s| __s.pair.clone())
            .bind_lvalue()
            .method()
    });
    let mut x: X1 = <X1>::default();
    let mut y: X1 = <X1>::default();
    let __rhs = (({ zero_0() }) + { (*y1.borrow()).x });
    (*x1.borrow_mut()) = __rhs;
    let __rhs = (({ zero_0() }) + 5);
    (*y1.borrow_mut()).x = __rhs;
    let mut ptr2ptr_1: Ptr<Ptr<i32>> = (px1.as_pointer());
    let mut ptr2ptr_2: Ptr<Ptr<Pair>> = (py1.as_pointer());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
