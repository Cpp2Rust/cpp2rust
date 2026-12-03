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
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(i32, const_lvalue_ref)]
#[byte_size(4)]
pub struct Ratio {
    #[offset(0)]
    pub num: i32,
}
impl ConversionFunction<i32, LvalueRef<Const<Ratio>>> for Ratio {
    fn conversion_function(this: LvalueRef<Const<Ratio>>, to: Ptr<i32>) {
        let this = this.as_pointer();
        to.write(this.with(|__s| __s.num));
        return;
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<Ratio>>> for Ratio {}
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
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(i16, const_lvalue_ref)]
#[conversion_function(i64, const_lvalue_ref)]
#[byte_size(4)]
pub struct Level {
    #[offset(0)]
    pub raw_: i32,
}
impl ConversionFunction<i16, LvalueRef<Const<Level>>> for Level {
    fn conversion_function(this: LvalueRef<Const<Level>>, to: Ptr<i16>) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.raw_) as i16));
        return;
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<Const<Level>>> for Level {}
impl ConversionFunction<i64, LvalueRef<Const<Level>>> for Level {
    fn conversion_function(this: LvalueRef<Const<Level>>, to: Ptr<i64>) {
        let this = this.as_pointer();
        to.write(((this.with(|__s| __s.raw_) as i64) * 100_i64));
        return;
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<Const<Level>>> for Level {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let ratios: Value<Box<[Ratio]>> =
        Rc::new(RefCell::new(Box::new([Ratio { num: 1 }, Ratio { num: 2 }])));
    let longs: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_0 = { <RandomAccessIterator<i64>>::from(longs.decay().end()) };
        let start_idx = __tmp_0.index();
        let temp_vec: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<Ratio>> = Rc::new(RefCell::new(ratios.decay()));
        let __last: Value<Ptr<Ratio>> = Rc::new(RefCell::new(ratios.decay().offset((2) as isize)));
        while <Ptr<Ratio>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = temp_vec.borrow().len();
            temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
            Conversions::construct(
                temp_vec.as_pointer().decay().offset(__i),
                &[overload::Arg::const_lvalue(__it.borrow().iter_deref())],
            );
            __it.borrow_mut().iter_inc();
        }
        longs.as_pointer().with_mut(|v: &mut Vec<i64>| {
            v.splice(
                start_idx..start_idx,
                Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
            );
        });
        (__tmp_0).clone()
    };
    assert!(({ (*longs.borrow())[0_usize] } == 1_i64) && ({ (*longs.borrow())[1_usize] } == 2_i64));
    let levels: Value<Box<[Level]>> = Rc::new(RefCell::new(Box::new([
        Level { raw_: 3 },
        Level { raw_: 4 },
    ])));
    let ints: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut __tmp_1 = { <RandomAccessIterator<i32>>::from(ints.decay().end()) };
        let start_idx = __tmp_1.index();
        let temp_vec: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<Level>> = Rc::new(RefCell::new(levels.decay()));
        let __last: Value<Ptr<Level>> = Rc::new(RefCell::new(levels.decay().offset((2) as isize)));
        while <Ptr<Level>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = temp_vec.borrow().len();
            temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
            Conversions::construct(
                temp_vec.as_pointer().decay().offset(__i),
                &[overload::Arg::const_lvalue(__it.borrow().iter_deref())],
            );
            __it.borrow_mut().iter_inc();
        }
        ints.as_pointer().with_mut(|v: &mut Vec<i32>| {
            v.splice(
                start_idx..start_idx,
                Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
            );
        });
        (__tmp_1).clone()
    };
    assert!(({ (*ints.borrow())[0_usize] } == 3) && ({ (*ints.borrow())[1_usize] } == 4));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
