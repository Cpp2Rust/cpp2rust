extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn array_ref_0(a: Ptr<u64>) -> u64 {
    elem!(a, 0).write({ (elem!(a, 0).read()).wrapping_add(1_u64) });
    return (elem!(a, (3_u64 as u64).wrapping_sub(1_u64)).read());
}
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
#[byte_size(8)]
pub struct PtrCtor_unsigned_long_ {
    #[offset(0)]
    pub v: u64,
}
impl ConstructibleFrom<(Ptr<u64>,)> for PtrCtor_unsigned_long_ {
    fn constructor(this: Ptr<Self>, (mut p,): (Ptr<u64>,)) {
        field!(this, v).write((elem!(p, 1).read()));
    }
}
impl ConvertibleTo<PtrCtor_unsigned_long_> for Ptr<u64> {}
impl ConstructibleFrom<(LvalueRef<Const<Ptr<u64>>>,)> for PtrCtor_unsigned_long_ {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Ptr<u64>>>,)) {
        {
            <PtrCtor_unsigned_long_ as ConstructibleFrom<(Ptr<u64>,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<PtrCtor_unsigned_long_> for LvalueRef<Const<Ptr<u64>>> {}
impl ConstructibleFrom<(RvalueRef<Ptr<u64>>,)> for PtrCtor_unsigned_long_ {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Ptr<u64>>,)) {
        {
            <PtrCtor_unsigned_long_ as ConstructibleFrom<(Ptr<u64>,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<PtrCtor_unsigned_long_> for RvalueRef<Ptr<u64>> {}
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
#[byte_size(8)]
pub struct RefCtor_unsigned_long_ {
    #[offset(0)]
    pub v: u64,
}
impl ConstructibleFrom<(LvalueRef<Const<u64>>,)> for RefCtor_unsigned_long_ {
    fn constructor(this: Ptr<Self>, (x,): (LvalueRef<Const<u64>>,)) {
        let x = x.as_pointer();
        field!(this, v).write((x.read()).wrapping_add(1_u64));
    }
}
impl ConvertibleTo<RefCtor_unsigned_long_> for LvalueRef<Const<u64>> {}
impl ConstructibleFrom<(RvalueRef<u64>,)> for RefCtor_unsigned_long_ {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<u64>,)) {
        {
            <RefCtor_unsigned_long_ as ConstructibleFrom<(LvalueRef<Const<u64>>,)>>::constructor(
                this,
                (src.into(),),
            )
        }
    }
}
impl ConvertibleTo<RefCtor_unsigned_long_> for RvalueRef<u64> {}
pub fn neg_ll_1() -> i64 {
    return -9000000_i64;
}
pub fn neg_char_2() -> i8 {
    return (b'\x80' as i8);
}
pub fn neg_int_3() -> i32 {
    return -1;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a1: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::new([1_usize, 2_usize, 3_usize])));
    assert!((({ array_ref_0((a1.decay()).reinterpret_cast::<u64>(),) }) == 3_u64));
    assert!(({ ((*a1.borrow())[(0) as usize] == 2_usize) }));
    let a2: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::new([4_usize, 5_usize])));
    object!(
        pc,
        PtrCtor_unsigned_long_,
        (Ptr<u64>,),
        ((a2.decay()).reinterpret_cast::<u64>(),)
    );
    assert!(({ (*pc.borrow()).v } == 5_u64));
    let v1: Value<usize> = Rc::new(RefCell::new(6_usize));
    object!(
        rc,
        RefCtor_unsigned_long_,
        (LvalueRef<Const<u64>>,),
        (LvalueRef::bind((v1.as_pointer()).reinterpret_cast::<u64>()),)
    );
    assert!(({ (*rc.borrow()).v } == 7_u64));
    assert!((({ neg_ll_1() }) == (-9000000_i32 as i64)));
    assert!(((({ neg_char_2() }) as i32) == ((b'\x80' as i8) as i32)));
    assert!((({ neg_int_3() }) == -1_i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
