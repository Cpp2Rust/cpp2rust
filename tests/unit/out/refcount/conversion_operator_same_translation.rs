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
)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl ConversionFunction<i8, LvalueRef<Const<S>>> for S {
    fn conversion_function(this: LvalueRef<Const<S>>, to: Ptr<i8>) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.v) as i8));
        return;
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<Const<S>>> for S {}
impl ConversionFunction<u8, LvalueRef<Const<S>>> for S {
    fn conversion_function(this: LvalueRef<Const<S>>, to: Ptr<u8>) {
        let this = this.as_pointer();
        to.write(((this.with(|__s| __s.v) + 1) as u8));
        return;
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<Const<S>>> for S {}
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
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn to_i64_2(this: Ptr<Self>) -> i64 {
        return ((this.with(|__s| __s.v) + 1) as i64);
    }
}
impl ConversionFunction<i64, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<i64>) {
        let this = this.as_pointer();
        to.write((this.with(|__s| __s.v) as i64));
        return;
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<bool, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<bool>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<bool>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<bool, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<i8, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<i8>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<u8, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<u8>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<i16, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<i16>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<u16, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<u16>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u16, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<i32, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<i32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<u32, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<u32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u32, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<u64, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<u64>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u64, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<i128, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<i128>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i128, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<u128, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<u128>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u128, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<isize, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<isize>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<isize, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<usize, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<usize>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<usize, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<f32, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<f32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f32, LvalueRef<Const<T>>> for T {}
impl ConversionFunction<f64, LvalueRef<Const<T>>> for T {
    fn conversion_function(this: LvalueRef<Const<T>>, to: Ptr<f64>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            T::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f64, LvalueRef<Const<T>>> for T {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 65 }));
    let mut a: i8 = {
        let __v: Value<i8> = Rc::new(RefCell::new(0_i8));
        S::conversion_function(
            LvalueRef::bind(s.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut b: u8 = {
        let __v: Value<u8> = Rc::new(RefCell::new(0_u8));
        S::conversion_function(
            LvalueRef::bind(s.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(((a as i32) == (('A' as i8) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        ((({
            let __v: Value<i8> = Rc::new(RefCell::new(0_i8));
            S::conversion_function(
                LvalueRef::bind(s.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        } as i32)
            + ({
                let __v: Value<u8> = Rc::new(RefCell::new(0_u8));
                S::conversion_function(
                    LvalueRef::bind(s.as_pointer()),
                    Ptr::clone(&__v.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } as i32))
            == 131)
    );
    let t: Value<T> = Rc::new(RefCell::new(T { v: 3 }));
    let mut c: i64 = {
        let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
        T::conversion_function(
            LvalueRef::bind(t.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut d: i64 = ({ T::to_i64_2(t.as_pointer()) });
    assert!((c == 3_i64));
    assert!((d == 4_i64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
