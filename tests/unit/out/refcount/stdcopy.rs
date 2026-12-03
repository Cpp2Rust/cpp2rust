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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for Degrees {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, value).write(v);
    }
}
impl ConvertibleTo<Degrees> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Degrees {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Degrees as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Degrees> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Degrees {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Degrees as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Degrees> for RvalueRef<i32> {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let input: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let output: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = output.decay();
        while <Ptr<i32>>::not_equal(__first.as_pointer(), __last.as_pointer()) {
            object!(
                __value,
                i32,
                (LvalueRef<Const<i32>>,),
                (LvalueRef::<Const<i32>>::bind(__first.borrow().iter_deref()),)
            );
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<i32>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    let widened: Value<Vec<i64>> = Rc::new(RefCell::new(
        (0..3_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0_i64)).as_pointer().clone()))
            .collect(),
    ));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = widened.decay().begin();
        while <Ptr<i32>>::not_equal(__first.as_pointer(), __last.as_pointer()) {
            object!(
                __value,
                i64,
                (LvalueRef<Const<i32>>,),
                (LvalueRef::<Const<i32>>::bind(__first.borrow().iter_deref()),)
            );
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<i64>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ({ (*widened.borrow())[0_usize] } == 1_i64) && ({ (*widened.borrow())[2_usize] } == 3_i64)
    );
    let constructed: Value<Vec<Degrees>> = Rc::new(RefCell::new({
        let __tmp_1: Value<Degrees> = Rc::new(RefCell::new(<Degrees>::zero_init()));
        match ({
            <Degrees as ConstructibleFrom<(i32,)>>::constructor(__tmp_1.as_pointer(), (0,));
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => (0..3_usize)
                .map(|_| copy_constructed((__tmp_0).clone().clone()))
                .collect(),
        }
    }));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(input.decay().offset((3) as isize)));
        let mut __out = constructed.decay().begin();
        while <Ptr<i32>>::not_equal(__first.as_pointer(), __last.as_pointer()) {
            object!(
                __value,
                Degrees,
                (LvalueRef<Const<i32>>,),
                (LvalueRef::<Const<i32>>::bind(__first.borrow().iter_deref()),)
            );
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<Degrees>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ({ { (*constructed.borrow())[0_usize] }.value } == 1)
            && ({ { (*constructed.borrow())[2_usize] }.value } == 3)
    );
    let wide: Value<Box<[i64]>> = Rc::new(RefCell::new(Box::new([7_i64, 8_i64])));
    let floating: Value<Vec<f64>> = Rc::new(RefCell::new(
        (0..2_usize)
            .map(|_| copy_constructed(Rc::new(RefCell::new(0_f64)).as_pointer().clone()))
            .collect(),
    ));
    {
        let __first: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay()));
        let __last: Value<Ptr<i64>> = Rc::new(RefCell::new(wide.decay().offset((2) as isize)));
        let mut __out = floating.decay().begin();
        while <Ptr<i64>>::not_equal(__first.as_pointer(), __last.as_pointer()) {
            object!(
                __value,
                f64,
                (LvalueRef<Const<i64>>,),
                (LvalueRef::<Const<i64>>::bind(__first.borrow().iter_deref()),)
            );
            MoveAssignable::move_assign(
                __out.iter_deref(),
                RvalueRef::<f64>::bind(__value.as_pointer()),
            );
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(({ (*floating.borrow())[1_usize] } == 8_f64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
