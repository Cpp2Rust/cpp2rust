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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Bar {
    #[offset(0)]
    pub v: i32,
}
impl Bar {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
impl Constructor<()> for Bar {
    fn constructor(this: Ptr<Self>, _: ()) {
        Bar::constructor_1(this.clone(), 1);
    }
}
thread_local!(
    pub static counter_2: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(counter_2.with(Value::clone).as_pointer())
        });
        __static
    };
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
    pub static global_bar_6: Value<Bar> = {
        let __static: Value<Bar> = Rc::new(RefCell::new({
            let __v: Value<Bar> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Bar::constructor_1(__v.as_pointer(), 9);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(global_bar_6.with(Value::clone).as_pointer())
        });
        __static
    };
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Holder_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Holder_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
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
    object!(b, Bar::constructor_1(1));
    assert!(({ (*b.borrow()).v } == 1));
    {
        temporary!(__tmp_0: Value<Bar > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(__tmp_0, Bar::constructor_1(__tmp_0.as_pointer(), 2)).with(|__s| __s.v)
                == 2)
        )
    };
    let arr: Value<Box<[Bar]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        for __tmp_1 in 0..3 {
            Bar::constructor_1(arr.as_pointer().decay().offset(__tmp_1), 1);
        }
    };
    assert!(({ (*arr.borrow())[(0) as usize].v } == 1));
    assert!(({ (*arr.borrow())[(2) as usize].v } == 1));
    assert!((({ lazy_4(5,) }) == 5));
    assert!((counter_2.with(|rc| *rc.borrow()) == 0));
    assert!((({ lazy_4(({ next_3() }),) }) == 1));
    assert!((counter_2.with(|rc| *rc.borrow()) == 1));
    {
        temporary!(__tmp_2: Value<Bar > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_2, Bar::constructor_1(__tmp_2.as_pointer(), 7));
                by_ref_5(__tmp_2.as_pointer())
            }) == 7)
        )
    };
    {
        temporary!(__tmp_3: Value<Bar > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_3, Bar::constructor_1(__tmp_3.as_pointer(), 3));
                by_ref_5(__tmp_3.as_pointer())
            }) == 3)
        )
    };
    assert!((({ by_global_ref_7(global_bar_6.with(|v| v.as_pointer()),) }) == 9));
    {
        temporary!(__tmp_4: Value<Bar > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_4, Bar::constructor_1(__tmp_4.as_pointer(), 4));
                by_global_ref_7(__tmp_4.as_pointer())
            }) == 4)
        )
    };
    object!(h, Holder_int_::constructor_1(4));
    assert!(({ (*h.borrow()).v } == 4));
    assert!((({ shifted_8(3, -1_i32,) }) == 2));
    assert!((({ shifted_8(3, 4,) }) == 7));
    {
        temporary!(__tmp_5: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        assert!(
            (({
                temporary!(__tmp_5 = Rc::new(RefCell::new(Box::new([4, 5, 6,]))));
                first_9(__tmp_5.decay())
            }) == 4)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = counter_2.with(|_| ());
    let _ = global_bar_6.with(|_| ());
}
