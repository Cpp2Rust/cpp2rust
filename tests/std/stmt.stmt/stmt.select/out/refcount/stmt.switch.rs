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
    pub static copyCount_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static useCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct LifetimeTracked {
    #[offset(0)]
    pub uses: i32,
}
impl LifetimeTracked {
    pub fn reset() {
        ctorCount_0.with(|rc| {
            *rc.borrow_mut() = {
                copyCount_1.with(|rc| {
                    *rc.borrow_mut() = {
                        dtorCount_2.with(|rc| {
                            *rc.borrow_mut() = {
                                useCount_3.with(|rc| *rc.borrow_mut() = 0);
                                useCount_3.with(|rc| *rc.borrow())
                            }
                        });
                        dtorCount_2.with(|rc| *rc.borrow())
                    }
                });
                copyCount_1.with(|rc| *rc.borrow())
            }
        });
    }
    pub fn use_(this: Ptr<Self>) {
        field!(this, uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl ConstructibleFrom<()> for LifetimeTracked {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, uses).write(0);
        (*ctorCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for LifetimeTracked {
    fn constructor(this: Ptr<Self>, (_a0,): (LvalueRef<Const<LifetimeTracked>>,)) {
        let _a0 = _a0.as_pointer();
        field!(this, uses).write(0);
        (*copyCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for LifetimeTracked {}
impl ConvertibleTo<LifetimeTracked> for LvalueRef<Const<LifetimeTracked>> {}
impl Destructible for LifetimeTracked {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
thread_local!(
    pub static matching_case_runs_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static other_case_runs_5: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static dtorCount_6: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    #[offset(0)]
    pub value: i32,
}
impl
    ConversionFunction<
        i32,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<i32>,
    ) {
        let this = this.as_pointer();
        to.write(this.with(|__s| __s.value));
        return;
    }
}
impl
    ImplicitConversionFunction<
        i32,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        bool,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<bool>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<bool>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        bool,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        i8,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<i8>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        i8,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        u8,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<u8>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        u8,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        i16,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<i16>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        i16,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        u16,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<u16>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        u16,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        u32,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<u32>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        u32,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        i64,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<i64>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        i64,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        u64,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<u64>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        u64,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        i128,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<i128>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        i128,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        u128,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<u128>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        u128,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        isize,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<isize>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        isize,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        usize,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<usize>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        usize,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        f32,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<f32>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        f32,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunction<
        f64,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    fn conversion_function(
        this: LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: Ptr<f64>,
    ) {
        {
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                Ptr::clone(&__v.as_pointer()),
            );
            <i32 as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunction<
        f64,
        LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl Destructible for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    fn destroy(this: Ptr<Self>) {
        (*dtorCount_6.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_7() {
    {
        let selector: Value<p2_condition_variable_lives_for_whole_statement_ConvertsToInt> =
            Rc::new(RefCell::new(
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt { value: 2 },
            ));
        let _dtor_selector = std::mem::DropGuard::new(selector.clone(), |__p| {
            Destructible::destroy(__p.as_pointer())
        });
        'switch: {
            match {
                {
                    let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(LvalueRef::bind(selector .as_pointer() ), Ptr::clone(&__v.as_pointer()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            } {
                __v if __v == 2 => {
                    (*matching_case_runs_4.with(Value::clone).borrow_mut()).prefix_inc();
                    assert!(({ (*selector.borrow()).value } == 2));
                    assert!((dtorCount_6.with(|rc| *rc.borrow()) == 0));
                    break 'switch;
                }
                _ => {
                    (*other_case_runs_5.with(Value::clone).borrow_mut()).prefix_inc();
                    break 'switch;
                }
            }
        }
    };
    assert!((matching_case_runs_4.with(|rc| *rc.borrow()) == 1));
    assert!((other_case_runs_5.with(|rc| *rc.borrow()) == 0));
    assert!((dtorCount_6.with(|rc| *rc.borrow()) == 1));
}
thread_local!(
    pub static matching_case_runs_8: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static other_case_runs_9: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn test_10() {
    ({ LifetimeTracked::reset() });
    let mut selector: i32 = 9;
    {
        object!(guard, LifetimeTracked);
        let mut selector: i32 = 2;
        'switch: {
            match { selector } {
                __v if __v == 2 => {
                    (*matching_case_runs_8.with(Value::clone).borrow_mut()).prefix_inc();
                    ({ LifetimeTracked::use_(guard.as_pointer()) });
                    assert!(({ (*guard.borrow()).uses } == 1));
                    assert!((selector == 2));
                    assert!((dtorCount_2.with(|rc| *rc.borrow()) == 0));
                    break 'switch;
                }
                _ => {
                    (*other_case_runs_9.with(Value::clone).borrow_mut()).prefix_inc();
                    break 'switch;
                }
            }
        }
    };
    assert!((matching_case_runs_8.with(|rc| *rc.borrow()) == 1));
    assert!((other_case_runs_9.with(|rc| *rc.borrow()) == 0));
    assert!((ctorCount_0.with(|rc| *rc.borrow()) == 1));
    assert!((dtorCount_2.with(|rc| *rc.borrow()) == 1));
    assert!((selector == 9));
}
pub fn classify_11(mut x: i32) -> i32 {
    let mut r: i32 = 0;
    'switch: {
        match { x } {
            __v if __v == 1 => {
                std::hint::cold_path();
                return -1_i32;
            }
            __v if __v == 2 => {
                r = 2;
                break 'switch;
            }
            __v if __v == 3 => {
                std::hint::cold_path();
                r = 3;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'loop_: while (x.postfix_dec() > 0) {
        std::hint::cold_path();
        {
            r += 10;
        };
    }
    return r;
}
pub fn test_12() {
    assert!((({ classify_11(1,) }) == -1_i32));
    assert!((({ classify_11(2,) }) == 22));
    assert!((({ classify_11(3,) }) == 33));
    assert!((({ classify_11(0,) }) == 0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_12() });
    ({ test_7() });
    ({ test_10() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ctorCount_0.with(|_| ());
    let _ = copyCount_1.with(|_| ());
    let _ = dtorCount_2.with(|_| ());
    let _ = useCount_3.with(|_| ());
    let _ = matching_case_runs_4.with(|_| ());
    let _ = other_case_runs_5.with(|_| ());
    let _ = dtorCount_6.with(|_| ());
    let _ = matching_case_runs_8.with(|_| ());
    let _ = other_case_runs_9.with(|_| ());
}
