#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Reading {
    pub raw_: i32,
}
impl Reading {
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const Reading);
        return (((*this).raw_ as i64) * (10_i64));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counter {
    pub hits: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Observer {
    pub seen: i32,
    pub mutated: bool,
}
impl Observer {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRef<Counter>) {
        let c = (c.as_ptr() as *mut Counter);
        (&raw mut (*this).seen).write((*c).hits.postfix_inc());
        (&raw mut (*this).mutated).write(true);
    }
    pub unsafe fn constructor_2(this: *mut Self, c: LvalueRef<Const<Counter>>) {
        let c = (c.as_ptr() as *const Counter);
        (&raw mut (*this).seen).write((*c).hits);
        (&raw mut (*this).mutated).write(false);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Entry {
    pub key: i32,
    pub mutated: bool,
}
impl Entry {
    pub unsafe fn constructor_1(this: *mut Self, e: LvalueRef<(i32, i32)>) {
        let e = (e.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).key).write((*e).0);
        (&raw mut (*this).mutated).write(true);
        (*e).1.postfix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, e: LvalueRef<Const<(i32, i32)>>) {
        let e = (e.as_ptr() as *const (i32, i32));
        (&raw mut (*this).key).write((*e).0);
        (&raw mut (*this).mutated).write(false);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut src: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v1, (CxxVector<u32>), |v1| {
        temporary!(__tmp_0: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v1), ());
            let mut __pos = (*(v1)).end();
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v1).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_0 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_1 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((v1).size()) == (3_usize)));
    assert!(
        ((((*(v1).element((0_usize))) == (1_u32)) && ((*(v1).element((1_usize))) == (2_u32)))
            && ((*(v1).element((2_usize))) == (3_u32)))
    );
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_2: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v2), ());
            let mut __pos = (*(v2)).end();
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (v2).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_2 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_3 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((v2).size()) == (3_usize)));
    assert!(
        ((((*(v2).element((0_usize))) == (1_u64)) && ((*(v2).element((1_usize))) == (2_u64)))
            && ((*(v2).element((2_usize))) == (3_u64)))
    );
    object!(v3, (CxxVector<i32>), |v3| {
        temporary!(__tmp_4: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v3), ());
            let mut __pos = (*(v3)).end();
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (v3).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_4 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_5 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((v3).size()) == (3_usize)));
    assert!(
        ((((*(v3).element((0_usize))) == (1)) && ((*(v3).element((1_usize))) == (2)))
            && ((*(v3).element((2_usize))) == (3)))
    );
    let src1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    object!(v4, (CxxVector<u32>), |v4| {
        temporary!(__tmp_6: *const u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *const u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v4), ());
            let mut __pos = (*(v4)).end();
            CxxVector::<u32, CxxAllocator<u32>>::insert_iterators(
                (v4).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_6 = src1.as_ptr())).bind_parameter_object(),
                (temporary!(__tmp_7 = (src1).as_ptr().add((src1).len()))).bind_parameter_object(),
            );
        }
    });
    assert!((((v4).size()) == (3_usize)));
    assert!(
        ((((*(v4).element((0_usize))) == (1_u32)) && ((*(v4).element((1_usize))) == (2_u32)))
            && ((*(v4).element((2_usize))) == (3_u32)))
    );
    let mut lit_end: *const libc::c_char =
        match ((c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4]),) {
            (__tmp_8,) => (*__tmp_8).as_ptr().add((*__tmp_8).len()),
        };
    assert!((((*(lit_end.offset(-((1) as isize)))) as i32) == (('\0' as libc::c_char) as i32)));
    assert!((((*(lit_end.offset(-((4) as isize)))) as i32) == (('a' as libc::c_char) as i32)));
    let mut buf: [u8; 5] = [10_u8, 20_u8, 30_u8, 40_u8, 50_u8];
    let mut start: *const u8 = (buf.as_mut_ptr()).cast_const();
    let mut len: usize = 5_usize;
    object!(v5, (CxxVector<u8>), |v5| {
        temporary!(__tmp_9: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: *const u8 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v5), ());
            let mut __pos = (*(v5)).end();
            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                (v5).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_9 = start)).bind_parameter_object(),
                (temporary!(__tmp_10 = start.offset((len) as isize))).bind_parameter_object(),
            );
        }
    });
    assert!((((v5).size()) == (5_usize)));
    assert!(
        ((((*(v5).element((0_usize))) as i32) == (10))
            && (((*(v5).element((4_usize))) as i32) == (50)))
    );
    let mut m: Map<i32, (i32, i32)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    (*(m).subscript_move((&mut (1)), || 0_i32)) = 10;
    (*(m).subscript_move((&mut (2)), || 0_i32)) = 20;
    (*(m).subscript_move((&mut (3)), || 0_i32)) = 30;
    object!(v6, (CxxVector<(i32, i32)>), |v6| {
        temporary!(__tmp_11: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            Constructor::construct((v6), ());
            let mut __pos = (*(v6)).end();
            CxxVector::<(i32, i32), CxxAllocator<(i32, i32)>>::insert_iterators(
                (v6).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_11 = (m).begin())).bind_parameter_object(),
                (temporary!(__tmp_12 = (m).end())).bind_parameter_object(),
            );
        }
    });
    assert!((((v6).size()) == (3_usize)));
    assert!(((((*(v6).element((0_usize))).0) == (1)) && (((*(v6).element((0_usize))).1) == (10))));
    assert!(((((*(v6).element((2_usize))).0) == (3)) && (((*(v6).element((2_usize))).1) == (30))));
    {
        temporary!(__tmp_14: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut v6).bind_lvalue(),
            (temporary!(
                __tmp_13,
                Constructor::construct(
                    (&raw mut __tmp_13),
                    ((temporary!(
                        __tmp_14,
                        Addition::addition(
                            (&raw mut __tmp_14),
                            (&mut ((v6).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut ((m).begin())).bind_parameter_object(),
            (&mut ((m).end())).bind_parameter_object(),
        )
    };
    assert!((((v6).size()) == (6_usize)));
    assert!(
        (((((*(v6).element((1_usize))).0) == (1)) && (((*(v6).element((3_usize))).0) == (3)))
            && (((*(v6).element((4_usize))).0) == (2)))
    );
    let mut ints: [i32; 3] = [4, 5, 6];
    object!(v7, (CxxVector<Degrees>), |v7| {
        temporary!(__tmp_15: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_16: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v7), ());
            let mut __pos = (*(v7)).end();
            CxxVector::<Degrees, CxxAllocator<Degrees>>::insert_iterators(
                (v7).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_15 = ints.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_16 = ints.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((*(v7).element((1_usize))).value) == (5)));
    let mut readings: [Reading; 2] = [Reading { raw_: 4 }, Reading { raw_: 5 }];
    object!(v8, (CxxVector<i64>), |v8| {
        temporary!(__tmp_17: *mut Reading = ZeroInitialization::zero_init());
        temporary!(__tmp_18: *mut Reading = ZeroInitialization::zero_init());
        {
            Constructor::construct((v8), ());
            let mut __pos = (*(v8)).end();
            CxxVector::<i64, CxxAllocator<i64>>::insert_iterators(
                (v8).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_17 = readings.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_18 = readings.as_mut_ptr().offset((2) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((((*(v8).element((0_usize))) == (40_i64)) && ((*(v8).element((1_usize))) == (50_i64))));
    let mut counters: [Counter; 2] = [Counter { hits: 1 }, Counter { hits: 2 }];
    object!(v9, (CxxVector<Observer>), |v9| {
        temporary!(__tmp_19: *mut Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_20: *mut Counter = ZeroInitialization::zero_init());
        {
            Constructor::construct((v9), ());
            let mut __pos = (*(v9)).end();
            CxxVector::<Observer, CxxAllocator<Observer>>::insert_iterators(
                (v9).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_19 = counters.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_20 = counters.as_mut_ptr().offset((2) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((*(v9).element((0_usize))).mutated) && (((*(v9).element((1_usize))).seen) == (2)))
            && ((counters[(1) as usize].hits) == (3)))
    );
    let mut const_counters: *const Counter = (counters.as_mut_ptr()).cast_const();
    object!(v10, (CxxVector<Observer>), |v10| {
        temporary!(__tmp_21: *const Counter = ZeroInitialization::zero_init());
        temporary!(__tmp_22: *const Counter = ZeroInitialization::zero_init());
        {
            Constructor::construct((v10), ());
            let mut __pos = (*(v10)).end();
            CxxVector::<Observer, CxxAllocator<Observer>>::insert_iterators(
                (v10).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_21 = const_counters)).bind_parameter_object(),
                (temporary!(__tmp_22 = const_counters.offset((2) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((!((*(v10).element((0_usize))).mutated)) && (((*(v10).element((1_usize))).seen) == (3)))
            && ((counters[(1) as usize].hits) == (3)))
    );
    {
        temporary!(__tmp_23: RandomAccessIterator<Observer> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut v10).bind_lvalue(),
            (temporary!(
                __tmp_23,
                Constructor::construct(
                    (&raw mut __tmp_23),
                    ((&mut ((v10).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (counters.as_mut_ptr())).bind_parameter_object(),
            (&mut (counters.as_mut_ptr().offset((1) as isize))).bind_parameter_object(),
        )
    };
    assert!((((*(v10).element((0_usize))).mutated) && ((counters[(0) as usize].hits) == (3))));
    object!(v11, (CxxVector<Entry>), |v11| {
        temporary!(__tmp_24: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            Constructor::construct((v11), ());
            let mut __pos = (*(v11)).end();
            CxxVector::<Entry, CxxAllocator<Entry>>::insert_iterators(
                (v11).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_24 = (m).begin())).bind_parameter_object(),
                (temporary!(__tmp_25 = (m).end())).bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((*(v11).element((0_usize))).mutated) && (((*(v11).element((2_usize))).key) == (3)))
            && ((*(m).subscript_move((&mut (3)), || 0_i32)) == (31)))
    );
    let cm: *const Map<i32, (i32, i32)> = &m;
    object!(v12, (CxxVector<Entry>), |v12| {
        temporary!(__tmp_26: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            Constructor::construct((v12), ());
            let mut __pos = (*(v12)).end();
            CxxVector::<Entry, CxxAllocator<Entry>>::insert_iterators(
                (v12).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_26 = (*cm).begin())).bind_parameter_object(),
                (temporary!(__tmp_27 = (*cm).end())).bind_parameter_object(),
            );
        }
    });
    assert!(
        ((!((*(v12).element((0_usize))).mutated))
            && ((*(m).subscript_move((&mut (3)), || 0_i32)) == (31)))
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
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        Degrees::constructor_1(__return, (*args));
    }
}
impl IsNothrowMoveConstructible for Observer {
    type Type = TrueType;
}
impl IsCopyConstructible for Observer {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Counter>,)> for Observer {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Counter>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Counter);
        Observer::constructor_1(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Counter>>,)> for Observer {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Counter>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Counter);
        Observer::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl IsNothrowMoveConstructible for Entry {
    type Type = TrueType;
}
impl IsCopyConstructible for Entry {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<(i32, i32)>,)> for Entry {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<(i32, i32)>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut (i32, i32));
        Entry::constructor_1(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<(i32, i32)>>,)> for Entry {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<(i32, i32)>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const (i32, i32));
        Entry::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Degrees {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl ConversionFunction<i64> for Reading {
    unsafe fn convert(__return: *mut i64, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write(Self::to_i64(LvalueRef::bind(&(*from))));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Observer {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Entry {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
