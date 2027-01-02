extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl Degrees {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Reading {
    #[offset(0)]
    pub raw_: i32,
}
impl Reading {
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return ((this.with(|__s| __s.raw_) as i64) * 10_i64);
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Observer {
    #[offset(0)]
    pub seen: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Observer {
    pub fn constructor_1(this: Ptr<Self>, c: LvalueRef<Counter>) {
        let c = c.as_pointer();
        field!(this, seen).write(field!(c, hits).with_mut(|__v| __v.postfix_inc()));
        field!(this, mutated).write(true);
    }
    pub fn constructor_2(this: Ptr<Self>, c: LvalueRef<Const<Counter>>) {
        let c = c.const_cast();
        field!(this, seen).write(c.with(|__s| __s.hits));
        field!(this, mutated).write(false);
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Entry {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Entry {
    pub fn constructor_1(this: Ptr<Self>, e: LvalueRef<(Value<i32>, Value<i32>)>) {
        let e = e.as_pointer();
        field!(this, key).write((*(*e.upgrade().deref()).0.borrow()));
        field!(this, mutated).write(true);
        (*(*e.upgrade().deref()).1.borrow_mut()).postfix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, e: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let e = e.const_cast();
        field!(this, key).write((*(*e.upgrade().deref()).0.borrow()));
        field!(this, mutated).write(false);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(mut v1, (CxxVector<u32>), |v1| CxxVector::construct_range(
        (v1),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v1).size() == 3_usize));
    assert!(
        (((((v1).element((0_usize)).read()) == 1_u32)
            && (((v1).element((1_usize)).read()) == 2_u32))
            && (((v1).element((2_usize)).read()) == 3_u32))
    );
    object!(mut v2, (CxxVector<u64>), |v2| CxxVector::construct_range(
        (v2),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v2).size() == 3_usize));
    assert!(
        (((((v2).element((0_usize)).read()) == 1_u64)
            && (((v2).element((1_usize)).read()) == 2_u64))
            && (((v2).element((2_usize)).read()) == 3_u64))
    );
    object!(mut v3, (CxxVector<i32>), |v3| CxxVector::construct_range(
        (v3),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v3).size() == 3_usize));
    assert!(
        (((((v3).element((0_usize)).read()) == 1) && (((v3).element((1_usize)).read()) == 2))
            && (((v3).element((2_usize)).read()) == 3))
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(mut v4, (CxxVector<u32>), |v4| CxxVector::construct_range(
        (v4),
        ((Rc::new(RefCell::new(src1.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((src1.decay()).to_end()))).as_pointer()).bind_parameter_object(),
        ()
    ));
    assert!(((v4).size() == 3_usize));
    assert!(
        (((((v4).element((0_usize)).read()) == 1_u32)
            && (((v4).element((1_usize)).read()) == 2_u32))
            && (((v4).element((2_usize)).read()) == 3_u32))
    );
    let mut lit_end: Ptr<i8> = (Ptr::<i8>::from_string_literal(b"abc")).to_end();
    assert!(((((lit_end.offset(-((1) as isize))).read()) as i32) == (('\0' as i8) as i32)));
    assert!(((((lit_end.offset(-((4) as isize))).read()) as i32) == (('a' as i8) as i32)));
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        10_u8, 20_u8, 30_u8, 40_u8, 50_u8,
    ])));
    let mut start: Ptr<u8> = buf.decay();
    let mut len: usize = 5_usize;
    object!(mut v5, (CxxVector<u8>), |v5| CxxVector::construct_range(
        (v5),
        ((Rc::new(RefCell::new((start).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(start.offset((len) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(((v5).size() == 5_usize));
    assert!(
        (((((v5).element((0_usize)).read()) as i32) == 10)
            && ((((v5).element((4_usize)).read()) as i32) == 50))
    );
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_1 = Rc::new(RefCell::new(1))),) {
            (__tmp_0,) => ({ (*m.borrow_mut()).subscript_move((__tmp_0), || 0_i32) }),
        }
        .write(10)
    };
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_3 = Rc::new(RefCell::new(2))),) {
            (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move((__tmp_2), || 0_i32) }),
        }
        .write(20)
    };
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_5 = Rc::new(RefCell::new(3))),) {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move((__tmp_4), || 0_i32) }),
        }
        .write(30)
    };
    object!(v6, (CxxVector<(Value<i32>, Value<i32>)>), |v6| {
        CxxVector::construct_range(
            (v6.clone()),
            ((Rc::new(RefCell::new(Map::begin((m.as_pointer()))))).as_pointer())
                .bind_parameter_object(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer())
                .bind_parameter_object(),
            (),
        )
    });
    assert!(({ ((*v6.borrow()).size() == 3_usize) }));
    assert!(
        ({
            ((*(*({ (*v6.borrow()).element((0_usize)) }).upgrade().deref())
                .0
                .borrow())
                == 1)
                && ((*(*({ (*v6.borrow()).element((0_usize)) }).upgrade().deref())
                    .1
                    .borrow())
                    == 10)
        })
    );
    assert!(
        ({
            ((*(*({ (*v6.borrow()).element((2_usize)) }).upgrade().deref())
                .0
                .borrow())
                == 3)
                && ((*(*({ (*v6.borrow()).element((2_usize)) }).upgrade().deref())
                    .1
                    .borrow())
                    == 30)
        })
    );
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (v6.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_6,
                Constructor::construct(
                    (__tmp_6.as_pointer()),
                    ((temporary!(__tmp_7, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_7.as_pointer()),
                            (temporary!(__tmp_8 = Rc::new(RefCell::new((*v6.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(Map::begin((m.as_pointer()))))).as_pointer())
                .bind_parameter_object(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer())
                .bind_parameter_object(),
        )
    };
    assert!(({ ((*v6.borrow()).size() == 6_usize) }));
    assert!(
        ({
            (((*(*({ (*v6.borrow()).element((1_usize)) }).upgrade().deref())
                .0
                .borrow())
                == 1)
                && ((*(*({ (*v6.borrow()).element((3_usize)) }).upgrade().deref())
                    .0
                    .borrow())
                    == 3))
                && ((*(*({ (*v6.borrow()).element((4_usize)) }).upgrade().deref())
                    .0
                    .borrow())
                    == 2)
        })
    );
    let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
    object!(mut v7, (CxxVector<Degrees>), |v7| {
        CxxVector::construct_range(
            (v7),
            ((Rc::new(RefCell::new(ints.decay()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(ints.decay().offset((3) as isize)))).as_pointer())
                .bind_parameter_object(),
            (),
        )
    });
    assert!(((v7).element((1_usize)).with(|__s| __s.value) == 5));
    let readings: Value<Box<[Reading]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Reading { raw_: 4 },
        Reading { raw_: 5 },
    ])));
    object!(mut v8, (CxxVector<i64>), |v8| CxxVector::construct_range(
        (v8),
        ((Rc::new(RefCell::new(readings.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(readings.decay().offset((2) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(
        ((((v8).element((0_usize)).read()) == 40_i64)
            && (((v8).element((1_usize)).read()) == 50_i64))
    );
    let counters: Value<Box<[Counter]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Counter { hits: 1 },
        Counter { hits: 2 },
    ])));
    object!(mut v9, (CxxVector<Observer>), |v9| {
        CxxVector::construct_range(
            (v9),
            ((Rc::new(RefCell::new(counters.decay()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(counters.decay().offset((2) as isize)))).as_pointer())
                .bind_parameter_object(),
            (),
        )
    });
    assert!(
        ((((v9).element((0_usize)).with(|__s| __s.mutated))
            && ((v9).element((1_usize)).with(|__s| __s.seen) == 2))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    let mut const_counters: Ptr<Counter> = counters.decay();
    object!(
        v10,
        (CxxVector<Observer>),
        |v10| CxxVector::construct_range(
            (v10.clone()),
            ((Rc::new(RefCell::new((const_counters).clone()))).as_pointer())
                .bind_parameter_object(),
            ((Rc::new(RefCell::new(const_counters.offset((2) as isize)))).as_pointer())
                .bind_parameter_object(),
            ()
        )
    );
    assert!(
        (((!(({ (*v10.borrow()).element((0_usize)) }).with(|__s| __s.mutated)))
            && (({ (*v10.borrow()).element((1_usize)) }).with(|__s| __s.seen) == 3))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<Observer> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (v10.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_9,
                Constructor::construct(
                    (__tmp_9.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v10.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(counters.decay()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(counters.decay().offset((1) as isize)))).as_pointer())
                .bind_parameter_object(),
        )
    };
    assert!(
        ((({ (*v10.borrow()).element((0_usize)) }).with(|__s| __s.mutated))
            && ({ (*counters.borrow())[(0) as usize].hits } == 3))
    );
    object!(mut v11, (CxxVector<Entry>), |v11| {
        CxxVector::construct_range(
            (v11),
            ((Rc::new(RefCell::new(Map::begin((m.as_pointer()))))).as_pointer())
                .bind_parameter_object(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer())
                .bind_parameter_object(),
            (),
        )
    });
    assert!(
        ((((v11).element((0_usize)).with(|__s| __s.mutated))
            && ((v11).element((2_usize)).with(|__s| __s.key) == 3))
            && ((match ((Rc::new(RefCell::new(3))).as_pointer(),) {
                (__tmp_10,) => {
                    ({ (*m.borrow_mut()).subscript_move((__tmp_10), || 0_i32) })
                }
            }
            .read())
                == 31))
    );
    let cm: Ptr<Map<i32, (Value<i32>, Value<i32>)>> = m.as_pointer();
    object!(mut v12, (CxxVector<Entry>), |v12| {
        CxxVector::construct_range(
            (v12),
            ((Rc::new(RefCell::new(Map::begin(((cm).clone()))))).as_pointer())
                .bind_parameter_object(),
            ((Rc::new(RefCell::new(Map::end(((cm).clone()))))).as_pointer())
                .bind_parameter_object(),
            (),
        )
    });
    assert!(
        ((!((v12).element((0_usize)).with(|__s| __s.mutated)))
            && ((match ((Rc::new(RefCell::new(3))).as_pointer(),) {
                (__tmp_11,) => {
                    ({ (*m.borrow_mut()).subscript_move((__tmp_11), || 0_i32) })
                }
            }
            .read())
                == 31))
    );
    return 0;
}
impl IsNothrowMoveConstructible for Degrees {
    type Type = TrueType;
}
impl IsCopyConstructible for Degrees {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<i32>,)> for Degrees {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Degrees::constructor_1(__return.clone(), (args.read()));
    }
}
impl IsNothrowMoveConstructible for Observer {
    type Type = TrueType;
}
impl IsCopyConstructible for Observer {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Counter>,)> for Observer {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Counter>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Observer::constructor_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Counter>>,)> for Observer {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Counter>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Observer::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl IsNothrowMoveConstructible for Entry {
    type Type = TrueType;
}
impl IsCopyConstructible for Entry {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<(Value<i32>, Value<i32>)>,)> for Entry {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<(Value<i32>, Value<i32>)>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Entry::constructor_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<(Value<i32>, Value<i32>)>>,)> for Entry {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<(Value<i32>, Value<i32>)>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Entry::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Degrees {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl ConversionFunction<i64> for Reading {
    fn convert(__return: Ptr<i64>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_i64(LvalueRef::bind((from).clone())) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Observer {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Entry {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
