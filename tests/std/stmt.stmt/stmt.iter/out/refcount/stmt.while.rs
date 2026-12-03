extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static ctorCount_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_1: Value<i32> = Rc::new(RefCell::new(0));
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
pub struct p2_condition_variable_created_each_iteration_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p2_condition_variable_created_each_iteration_ConvertsToBool {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl ConvertibleTo<p2_condition_variable_created_each_iteration_ConvertsToBool> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)>
    for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p2_condition_variable_created_each_iteration_ConvertsToBool as ConstructibleFrom<(
                i32,
            )>>::constructor(this, (copy_constructed(src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p2_condition_variable_created_each_iteration_ConvertsToBool>
    for LvalueRef<Const<i32>>
{
}
impl ConstructibleFrom<(RvalueRef<i32>,)>
    for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p2_condition_variable_created_each_iteration_ConvertsToBool as ConstructibleFrom<(
                i32,
            )>>::constructor(this, (move_constructed(&src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p2_condition_variable_created_each_iteration_ConvertsToBool> for RvalueRef<i32> {}
impl Destructible for p2_condition_variable_created_each_iteration_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl
    ConversionFunction<
        bool,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<bool>,
    ) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.value) != 0));
        return;
    }
}
impl
    ConversionFunction<
        i8,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<i8>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u8,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<u8>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i16,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<i16>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u16,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<u16>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i32,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<i32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u32,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<u32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i64,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<i64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u64,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<u64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i128,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<i128>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u128,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<u128>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        isize,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<isize>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        usize,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<usize>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        f32,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<f32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        f64,
        LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: Ptr<f64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
pub fn test_2() {
    let mut remaining: i32 = 2;
    let mut iterations: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_condition_variable_created_each_iteration_ConvertsToBool,
            (i32,),
            (remaining,)
        );
        if !({
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                LvalueRef::bind(condition.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }) {
            break;
        }
        iterations.prefix_inc();
        assert!(({ (*condition.borrow()).value } == remaining));
        assert!((ctorCount_0.with(|rc| *rc.borrow()) == iterations));
        assert!((dtorCount_1.with(|rc| *rc.borrow()) == (iterations - 1)));
        remaining.prefix_dec();
    }
    assert!((iterations == 2));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 3));
    assert!((dtorCount_1.with(|rc| *rc.borrow()) == 3));
}
thread_local!(
    pub static ctorCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_4: Value<i32> = Rc::new(RefCell::new(0));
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
pub struct p2_continue_destroys_condition_variable_ConvertsToBool {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p2_continue_destroys_condition_variable_ConvertsToBool {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
        (*ctorCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl ConvertibleTo<p2_continue_destroys_condition_variable_ConvertsToBool> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)>
    for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p2_continue_destroys_condition_variable_ConvertsToBool as ConstructibleFrom<(i32 ,)>>::constructor(this, (copy_constructed(src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p2_continue_destroys_condition_variable_ConvertsToBool>
    for LvalueRef<Const<i32>>
{
}
impl ConstructibleFrom<(RvalueRef<i32>,)>
    for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p2_continue_destroys_condition_variable_ConvertsToBool as ConstructibleFrom<(i32 ,)>>::constructor(this, (move_constructed(&src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p2_continue_destroys_condition_variable_ConvertsToBool> for RvalueRef<i32> {}
impl Destructible for p2_continue_destroys_condition_variable_ConvertsToBool {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl
    ConversionFunction<
        bool,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<bool>,
    ) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.value) != 0));
        return;
    }
}
impl
    ConversionFunction<i8, LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>>
    for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<i8>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<u8, LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>>
    for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<u8>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i16,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<i16>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u16,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<u16>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i32,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<i32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u32,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<u32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i64,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<i64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u64,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<u64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        i128,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<i128>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        u128,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<u128>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        isize,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<isize>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        usize,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<usize>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        f32,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<f32>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ConversionFunction<
        f64,
        LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    fn conversion_function(
        this: LvalueRef<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: Ptr<f64>,
    ) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <bool as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
pub fn test_5() {
    let mut remaining: i32 = 3;
    let mut continued: i32 = 0;
    let mut completed: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_continue_destroys_condition_variable_ConvertsToBool,
            (i32,),
            (remaining,)
        );
        if !({
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                LvalueRef::bind(condition.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }) {
            break;
        }
        remaining.prefix_dec();
        if ({ (*condition.borrow()).value } == 3) {
            continued.prefix_inc();
            continue 'loop_;
        }
        assert!((ctorCount_3.with(|rc| *rc.borrow()) == 2));
        assert!((dtorCount_4.with(|rc| *rc.borrow()) == 1));
        completed.prefix_inc();
        break;
    }
    assert!((continued == 1));
    assert!((completed == 1));
    assert!((remaining == 1));
    assert!((ctorCount_3.with(|rc| *rc.borrow()) == 2));
    assert!((dtorCount_4.with(|rc| *rc.borrow()) == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = dtorCount_1.with(|_| ());
    let _ = ctorCount_3.with(|_| ());
    let _ = dtorCount_4.with(|_| ());
}
