extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
#[derive(
    CppRecord, DefaultInitializable, Memberwise, MoveConstructible, MoveAssignable, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub value: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Counted>>) {
        let other = other.as_pointer();
        field!(this, value).write((other.with(|__s| __s.value) + 100));
    }
}
pub fn twice_0(v: Ptr<i64>) -> i64 {
    return ((v.read()) * 2_i64);
}
pub fn sum_1(p: Ptr<Pair>) -> i32 {
    return ({ p.with(|__s| __s.first) } + { p.with(|__s| __s.second) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut x: i32 = 1;
    let mut y: i32 = {
        x = 2;
        (x + 1)
    };
    assert!((x == 2));
    assert!((y == 3));
    let mut z: i32 = {
        {
            1;
            2
        };
        3
    };
    assert!((z == 3));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    let mut w: i32 = {
        {
            (*counter.borrow_mut()).postfix_inc();
            (*counter.borrow_mut()).postfix_inc()
        };
        (*counter.borrow())
    };
    assert!(({ ((*counter.borrow()) == 2) }));
    assert!((w == 2));
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    if {
        {
            a = 1;
            b = 2
        };
        ((a + b) > 0)
    } {
        assert!((a == 1));
        assert!((b == 2));
    }
    let v1: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let v2: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| CopyConstructible::copy_constructor( __this, ({ a = 5 ;
v1 .as_pointer() } ).bind::<LvalueRef<Const<CxxVector<i32 , CxxStdAllocator<i32 > >>>>() ));
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    assert!((a == 5));
    assert!(
        (CxxVector::size(
            (v1.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 2_usize)
    );
    assert!(
        (CxxVector::size(
            (v2.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    let p1: Value<Pair> = Rc::new(RefCell::new(Pair {
        first: 1,
        second: 2,
    }));
    let mut p2: Pair = {
        b = 6;
        (*p1.borrow())
    };
    p2.first = 10;
    assert!(({ (*p1.borrow()).first } == 1));
    assert!((p2.first == 10));
    assert!(
        (({
            let _v: Value<i64> = Rc::new(RefCell::new((a as i64)));
            twice_0(_v.as_pointer())
        }) == 10_i64)
    );
    assert!(
        (({
            sum_1({
                a = 7;
                p1.as_pointer()
            })
        }) == 3)
    );
    assert!((a == 7));
    object!(c, Counted, |c| {
        a = 8;
        Counted::constructor_1(c.clone(), 4)
    });
    assert!((a == 8));
    assert!(({ (*c.borrow()).value } == 4));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
