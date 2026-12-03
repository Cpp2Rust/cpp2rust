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
pub struct Reading {
    #[offset(0)]
    pub raw_: i32,
}
impl ConversionFunction<i64, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<i64>) {
        let this = this.as_pointer();
        to.write(((this.with(|__s| __s.raw_) as i64) * 10_i64));
        return;
    }
}
impl ImplicitConversionFunction<i64, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<bool, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<bool>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<bool>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<bool, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<i8, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<i8>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i8, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<u8, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<u8>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u8>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u8, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<i16, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<i16>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i16, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<u16, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<u16>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u16>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u16, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<i32, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<i32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<u32, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<u32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u32, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<u64, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<u64>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u64, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<i128, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<i128>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<i128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<i128, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<u128, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<u128>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<u128>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<u128, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<isize, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<isize>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<isize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<isize, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<usize, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<usize>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<usize>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<usize, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<f32, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<f32>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<f32>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f32, LvalueRef<Const<Reading>>> for Reading {}
impl ConversionFunction<f64, LvalueRef<Const<Reading>>> for Reading {
    fn conversion_function(this: LvalueRef<Const<Reading>>, to: Ptr<f64>) {
        {
            let __v: Value<i64> = Rc::new(RefCell::new(0_i64));
            Reading::conversion_function(this, Ptr::clone(&__v.as_pointer()));
            <i64 as ConversionFunction<f64>>::conversion_function(
                LvalueRef::bind(__v.as_pointer()),
                to,
            );
        }
    }
}
impl ImplicitConversionFunction<f64, LvalueRef<Const<Reading>>> for Reading {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let mut v1: Vec<u32> = {
        let __v: Value<Vec<u32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
        while <Ptr<u32>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v1.len() == 3_usize));
    assert!(((v1[0_usize] == 1_u32) && (v1[1_usize] == 2_u32)) && (v1[2_usize] == 3_u32));
    let mut v2: Vec<u64> = {
        let __v: Value<Vec<u64>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
        while <Ptr<u32>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v2.len() == 3_usize));
    assert!(((v2[0_usize] == 1_u64) && (v2[1_usize] == 2_u64)) && (v2[2_usize] == 3_u64));
    let mut v3: Vec<i32> = {
        let __v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
        while <Ptr<u32>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v3.len() == 3_usize));
    assert!(((v3[0_usize] == 1) && (v3[1_usize] == 2)) && (v3[2_usize] == 3));
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([1_u32, 2_u32, 3_u32])));
    let mut v4: Vec<u32> = {
        let __v: Value<Vec<u32>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u32>> = Rc::new(RefCell::new(src1.decay()));
        let __last: Value<Ptr<u32>> = Rc::new(RefCell::new(src1.decay().to_end()));
        while <Ptr<u32>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v4.len() == 3_usize));
    assert!(((v4[0_usize] == 1_u32) && (v4[1_usize] == 2_u32)) && (v4[2_usize] == 3_u32));
    let mut lit_end: Ptr<i8> = Ptr::<i8>::from_string_literal(b"abc").to_end();
    assert!(((((lit_end.offset(-((1) as isize))).read()) as i32) == (('\0' as i8) as i32)));
    assert!(((((lit_end.offset(-((4) as isize))).read()) as i32) == (('a' as i8) as i32)));
    let buf: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::new([10_u8, 20_u8, 30_u8, 40_u8, 50_u8])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    let mut v5: Vec<u8> = {
        let __v: Value<Vec<u8>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<u8>> = Rc::new(RefCell::new((start).clone()));
        let __last: Value<Ptr<u8>> = Rc::new(RefCell::new(start.offset((len) as isize)));
        while <Ptr<u8>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<u8>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v5.len() == 5_usize));
    assert!(((v5[0_usize] as i32) == 10) && ((v5[4_usize] as i32) == 50));
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_0,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_0, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(10);
    match (Rc::new(RefCell::new(2)).as_pointer(),) {
        (__tmp_1,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_1, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(20);
    match (Rc::new(RefCell::new(3)).as_pointer(),) {
        (__tmp_2,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_2, |__k| cpp_move!(__k), || 0_i32) })
        }
    }
    .write(30);
    let v6: Value<Vec<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new({
        let __v: Value<Vec<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
        ));
        let __last: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
        ));
        while <BidirectionalIterator<(Value<i32>, Value<i32>)>>::not_equal(
            __it.as_pointer(),
            __last.as_pointer(),
        ) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(
                    __it.borrow().iter_deref(),
                ),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ ((*v6.borrow()).len() == 3_usize) }));
    assert!(
        ({
            ((*(*v6.borrow())[0_usize].0.borrow()) == 1)
                && ((*(*v6.borrow())[0_usize].1.borrow()) == 10)
        })
    );
    assert!(
        ({
            ((*(*v6.borrow())[2_usize].0.borrow()) == 3)
                && ((*(*v6.borrow())[2_usize].1.borrow()) == 30)
        })
    );
    {
        let mut __tmp_3 = {
            <RandomAccessIterator<(Value<i32>, Value<i32>)>>::from(
                v6.decay().begin().iter_add(1_isize),
            )
        };
        let start_idx = __tmp_3.index();
        let temp_vec: Value<Vec<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.begin()),
        ));
        let __last: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<i32>)>| __m.end()),
        ));
        while <BidirectionalIterator<(Value<i32>, Value<i32>)>>::not_equal(
            __it.as_pointer(),
            __last.as_pointer(),
        ) {
            let __i = temp_vec.borrow().len();
            temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                temp_vec.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<(Value<i32>, Value<i32>)>>::bind(
                    __it.borrow().iter_deref(),
                ),),
            );
            __it.borrow_mut().iter_inc();
        }
        v6.as_pointer()
            .with_mut(|v: &mut Vec<(Value<i32>, Value<i32>)>| {
                v.splice(
                    start_idx..start_idx,
                    Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
                );
            });
        (__tmp_3).clone()
    };
    assert!(({ ((*v6.borrow()).len() == 6_usize) }));
    assert!(
        ({
            (((*(*v6.borrow())[1_usize].0.borrow()) == 1)
                && ((*(*v6.borrow())[3_usize].0.borrow()) == 3))
                && ((*(*v6.borrow())[4_usize].0.borrow()) == 2)
        })
    );
    let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([4, 5, 6])));
    let mut v7: Vec<Degrees> = {
        let __v: Value<Vec<Degrees>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(ints.decay().offset((3) as isize)));
        while <Ptr<i32>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<i32>>::bind(__it.borrow().iter_deref()),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v7[1_usize].value == 5));
    let readings: Value<Box<[Reading]>> = Rc::new(RefCell::new(Box::new([
        Reading { raw_: 4 },
        Reading { raw_: 5 },
    ])));
    let mut v8: Vec<i64> = {
        let __v: Value<Vec<i64>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<Ptr<Reading>> = Rc::new(RefCell::new(readings.decay()));
        let __last: Value<Ptr<Reading>> =
            Rc::new(RefCell::new(readings.decay().offset((2) as isize)));
        while <Ptr<Reading>>::not_equal(__it.as_pointer(), __last.as_pointer()) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::constructor(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<Reading>>::bind(
                    __it.borrow().iter_deref(),
                ),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((v8[0_usize] == 40_i64) && (v8[1_usize] == 50_i64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
