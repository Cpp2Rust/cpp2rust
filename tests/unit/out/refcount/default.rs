extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(144)]
pub struct Pointers {
    #[offset(0)]
    #[byte_size(8)]
    pub x1: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub x2: Ptr<i32>,
    #[offset(16)]
    #[byte_size(40)]
    #[array_len(5)]
    pub x3: Box<[Ptr<i32>]>,
    #[offset(56)]
    #[byte_size(80)]
    #[array_len(10)]
    pub x4: Box<[Ptr<i32>]>,
    #[offset(136)]
    pub x5: i32,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(440)]
pub struct SmallArrays {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(32)]
    pub a: Box<[i32]>,
    #[offset(128)]
    #[byte_size(8)]
    pub f: FnPtr<fn(i32) -> i32>,
    #[offset(136)]
    #[byte_size(16)]
    #[array_len(2)]
    pub fs: Box<[FnPtr<fn(i32) -> i32>]>,
    #[offset(152)]
    #[byte_size(288)]
    #[array_len(2)]
    pub p: Box<[Pointers]>,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(132)]
pub struct BigArray {
    #[offset(0)]
    #[byte_size(132)]
    #[array_len(33)]
    pub a: Box<[i32]>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut default_pointers: Ptr<Pointers> = Ptr::alloc_array(
        (0..10_usize)
            .map(|_| <Pointers>::zero_init())
            .collect::<Box<[Pointers]>>(),
    );
    default_pointers.delete();
    let mut small: Ptr<SmallArrays> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <SmallArrays>::zero_init())
            .collect::<Box<[SmallArrays]>>(),
    );
    small.delete();
    let mut big: Ptr<BigArray> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <BigArray>::zero_init())
            .collect::<Box<[BigArray]>>(),
    );
    big.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
