extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static total_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn const_method(this: Ptr<Self>) -> i32 {
        return (this.with(|__s| __s.v) * 2);
    }
    pub fn mut_method(this: Ptr<Self>) {
        {
            field!(this, v).with_mut(|__v| *__v = *__v + 1)
        };
    }
}
impl ConstructibleFrom<(i32,)> for S {
    fn constructor(this: Ptr<Self>, (mut init,): (i32,)) {
        field!(this, v).write(init);
        ({ S::mut_method(this.clone()) });
        let __rhs = ({ S::const_method(this.clone()) });
        total_0.with(|rc| *rc.borrow_mut() += __rhs);
    }
}
impl ConvertibleTo<S> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for S {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <S as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for S {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <S as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<S> for RvalueRef<i32> {}
impl Destructible for S {
    fn destroy(this: Ptr<Self>) {
        ({ S::mut_method(this.clone()) });
        let __rhs = ({ S::const_method(this.clone()) });
        total_0.with(|rc| *rc.borrow_mut() += __rhs);
    }
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl ConstructibleFrom<(i32, i32)> for Point {
    fn constructor(this: Ptr<Self>, (mut x, mut y): (i32, i32)) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
impl ConstructibleFrom<(i32,)> for Point {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        <Point as ConstructibleFrom<(i32, i32)>>::constructor(this.clone(), (v, (v + 1)));
        {
            field!(this, y).with_mut(|__v| *__v = *__v * 10)
        };
    }
}
impl ConvertibleTo<Point> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Point {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Point as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Point> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Point {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Point as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Point> for RvalueRef<i32> {}
impl ConstructibleFrom<()> for Point {
    fn constructor(this: Ptr<Self>, _: ()) {
        <Point as ConstructibleFrom<(i32,)>>::constructor(this.clone(), (4,));
        {
            field!(this, x).with_mut(|__v| *__v = *__v + 100)
        };
    }
}
impl Default for Point {
    fn default() -> Self {
        {
            {
                let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
                <Point as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(s, S, (i32,), (3,));
        assert!(({ (*s.borrow()).v } == 4));
        assert!((total_0.with(|rc| *rc.borrow()) == 8));
    }
    assert!((total_0.with(|rc| *rc.borrow()) == 18));
    object!(p, Point);
    assert!(({ (*p.borrow()).x } == 104));
    assert!(({ (*p.borrow()).y } == 50));
    object!(q, Point, (i32,), (7,));
    assert!(({ (*q.borrow()).x } == 7));
    assert!(({ (*q.borrow()).y } == 80));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = total_0.with(|_| ());
}
