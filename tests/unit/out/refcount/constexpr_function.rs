extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn runtime_only_0(mut x: i32) -> i32 {
    return (x * 2);
}
pub fn first_1(mut p: Ptr<i32>) -> i32 {
    return (p.read());
}
pub fn scaled_2(mut x: i32) -> i32 {
    if (x < 0) {
        return ({ runtime_only_0(-x) });
    }
    return x;
}
pub fn half_3(mut x: f64) -> f64 {
    return (x / 2_f64);
}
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
)]
#[byte_size(4)]
pub struct Flag {
    #[offset(0)]
    pub v: i32,
}
impl ConversionFunction<bool, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<bool>) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.v) != 0));
        return;
    }
}
impl ConversionFunction<i8, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<i8>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u8, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<u8>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i16, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<i16>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u16, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<u16>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i32, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<i32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u32, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<u32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i64, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<i64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u64, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<u64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<i128, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<i128>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<u128, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<u128>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<isize, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<isize>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<usize, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<usize>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<f32, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<f32>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ConversionFunction<f64, LvalueRef<Const<Flag>>> for Flag {
    fn conversion_function(this: LvalueRef<Const<Flag>>, to: Ptr<f64>) {
        {
            let __v: Value<bool> = Rc::new(RefCell::new(false));
            Flag::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <bool as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
pub fn use_4(f: Flag) -> i32 {
    let f: Value<Flag> = Rc::new(RefCell::new(f));
    assert!({
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        Flag::conversion_function(
            LvalueRef::bind(f.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    return { (*f.borrow()).v };
}
pub fn checked_5(mut x: i32) -> i32 {
    assert!((x > 0));
    return (x + 1);
}
pub fn in_constant_context_6() -> bool {
    {}
    return (({ runtime_only_0(1) }) == 0);
}
const _: () = assert!(true, "in_constant_context()");
pub fn imm_7(mut b: bool) -> bool {
    return b;
}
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
)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub v: i32,
}
impl P {
    pub fn get(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.v);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut runtime_context: bool = ({ in_constant_context_6() });
    assert!(!(runtime_context));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([7, 8])));
    assert!((({ first_1(arr.decay(),) }) == 7));
    assert!((({ first_1(arr.decay().offset((1) as isize),) }) == 8));
    assert!((({ scaled_2(3,) }) == 3));
    assert!((({ scaled_2(-3_i32,) }) == 6));
    assert!((({ half_3(5_f64,) }) == 2.5_f64));
    assert!((({ checked_5(1,) }) == 2));
    let mut c: i32 = ({ checked_5(4) });
    assert!((c == 5));
    assert!((({ use_4(Flag { v: 2 },) }) == 2));
    let mut u: i32 = ({ use_4(Flag { v: 3 }) });
    assert!((u == 3));
    let mut ptr: Ptr<i32> = arr.decay();
    assert!(!(ptr).is_null());
    let p: Value<P> = Rc::new(RefCell::new(P { v: 9 }));
    assert!((({ P::get(p.as_pointer(),) }) == 9));
    let mut k: i32 = ({ scaled_2(4) });
    assert!((k == 4));
    let mut ce: bool = true;
    assert!(ce);
    let mut n: i32 = if true { 13 } else { 17 };
    assert!((n == 13));
    assert!(s_8.with(|rc| *rc.borrow()));
    let mut rt: bool = false;
    assert!(!(rt));
    let mut b: bool = ({ imm_7(true) });
    assert!(b);
    return 0;
}
thread_local!(
    static s_8: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn __cpp2rust_init_globals() {}
