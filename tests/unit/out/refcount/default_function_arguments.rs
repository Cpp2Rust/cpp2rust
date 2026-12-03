extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(mut a: i32, mut b: i32) -> i32 {
    return (a + b);
}
pub fn baz_1(mut a: Ptr<i32>, mut b: Ptr<i32>) -> bool {
    return ({ a } == { b });
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Bar {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for Bar {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<Bar> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Bar {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Bar as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Bar> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Bar {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Bar as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Bar> for RvalueRef<i32> {}
impl ConstructibleFrom<()> for Bar {
    fn constructor(this: Ptr<Self>, _: ()) {
        {
            <Bar as ConstructibleFrom<(i32,)>>::constructor(this.clone(), (1,));
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        {
            {
                let __v: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
                <Bar as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
thread_local!(
    pub static counter_2: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn next_3() -> i32 {
    return (*(*counter_2.with(Value::clone).borrow_mut()).prefix_inc());
}
pub fn lazy_4(mut x: i32) -> i32 {
    return x;
}
pub fn by_ref_5(b: Ptr<Bar>) -> i32 {
    return b.with(|__s| __s.v);
}
thread_local!(
    pub static global_bar_6: Value<Bar> = Rc::new(RefCell::new({
        let __v: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
        <Bar as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (9,));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn by_global_ref_7(b: Ptr<Bar>) -> i32 {
    return b.with(|__s| __s.v);
}
pub fn shifted_8(mut x: i32, mut y: i32) -> i32 {
    return (x + y);
}
pub fn first_9(r: Ptr<i32>) -> i32 {
    return (elem!(r, 0).read());
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(4)]
pub struct Holder_int_ {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for Holder_int_ {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Holder_int_ {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Holder_int_ as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Holder_int_ {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Holder_int_ as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ foo_0(1, 10,) }) == 11));
    assert!((({ foo_0(1, 2,) }) == 3));
    let a: Value<i32> = Rc::new(RefCell::new(0));
    assert!(((({ baz_1((a.as_pointer()), Ptr::<i32>::null(),) }) as i32) == (false as i32)));
    assert!(((({ baz_1((a.as_pointer()), (a.as_pointer()),) }) as i32) == (true as i32)));
    object!(b, Bar, (i32,), (1,));
    assert!(({ (*b.borrow()).v } == 1));
    {
        let __tmp_0: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
        assert!(
            ({
                <Bar as ConstructibleFrom<(i32,)>>::constructor(__tmp_0.as_pointer(), (2,));
                __tmp_0.as_pointer()
            }
            .with(|__s| __s.v)
                == 2)
        )
    };
    let mut arr: [Bar; 3] = [
        {
            let __v: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
            <Bar as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
            <Bar as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        {
            let __v: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
            <Bar as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    ];
    assert!((arr[(0) as usize].v == 1));
    assert!((arr[(2) as usize].v == 1));
    assert!((({ lazy_4(5,) }) == 5));
    assert!((counter_2.with(|rc| *rc.borrow()) == 0));
    assert!((({ lazy_4(({ next_3() }),) }) == 1));
    assert!((counter_2.with(|rc| *rc.borrow()) == 1));
    assert!(
        (({
            let _b: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
            <Bar as ConstructibleFrom<(i32,)>>::constructor(_b.as_pointer(), (7,));
            by_ref_5(_b.as_pointer())
        }) == 7)
    );
    assert!(
        (({
            let _b: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
            <Bar as ConstructibleFrom<(i32,)>>::constructor(_b.as_pointer(), (3,));
            by_ref_5(_b.as_pointer())
        }) == 3)
    );
    assert!((({ by_global_ref_7(global_bar_6.with(|v| v.as_pointer()),) }) == 9));
    assert!(
        (({
            let _b: Value<Bar> = Rc::new(RefCell::new(<Bar>::zero_init()));
            <Bar as ConstructibleFrom<(i32,)>>::constructor(_b.as_pointer(), (4,));
            by_global_ref_7(_b.as_pointer())
        }) == 4)
    );
    object!(h, Holder_int_, (i32,), (4,));
    assert!(({ (*h.borrow()).v } == 4));
    assert!((({ shifted_8(3, -1_i32,) }) == 2));
    assert!((({ shifted_8(3, 4,) }) == 7));
    assert!(
        (({
            let _r: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([4, 5, 6])));
            first_9(_r.decay())
        }) == 4)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = counter_2.with(|_| ());
    let _ = global_bar_6.with(|_| ());
}
