extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Level0_Level1_1_Level2_1_Level3_1 {
    #[offset(0)]
    pub x1: i32,
}
impl IsNothrowMoveConstructible for Level0_Level1_1_Level2_1_Level3_1 {
    type Type = TrueType;
}
impl IsCopyConstructible for Level0_Level1_1_Level2_1_Level3_1 {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Level0_Level1_1_Level2_1_Level3_2 {
    #[offset(0)]
    pub x1: i32,
    #[offset(4)]
    pub x2: i32,
}
impl IsNothrowMoveConstructible for Level0_Level1_1_Level2_1_Level3_2 {
    type Type = TrueType;
}
impl IsCopyConstructible for Level0_Level1_1_Level2_1_Level3_2 {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Level0_Level1_1_Level2_1 {
    #[offset(0)]
    pub x1: i32,
}
impl IsNothrowMoveConstructible for Level0_Level1_1_Level2_1 {
    type Type = TrueType;
}
impl IsCopyConstructible for Level0_Level1_1_Level2_1 {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Level0_Level1_1 {
    #[offset(0)]
    pub x1: i32,
}
impl IsNothrowMoveConstructible for Level0_Level1_1 {
    type Type = TrueType;
}
impl IsCopyConstructible for Level0_Level1_1 {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Level0_Level1_2 {
    #[offset(0)]
    pub x1: i32,
    #[offset(4)]
    pub x2: i32,
}
impl IsNothrowMoveConstructible for Level0_Level1_2 {
    type Type = TrueType;
}
impl IsCopyConstructible for Level0_Level1_2 {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Level0 {}
impl IsNothrowMoveConstructible for Level0 {
    type Type = TrueType;
}
impl IsCopyConstructible for Level0 {
    type Type = TrueType;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut x1: Level0_Level1_1 = Level0_Level1_1 { x1: 0 };
    let mut x2: Level0_Level1_2 = Level0_Level1_2 { x1: 1, x2: 2 };
    let mut x3: Level0_Level1_1_Level2_1 = Level0_Level1_1_Level2_1 { x1: 3 };
    let mut x4: Level0_Level1_1_Level2_1_Level3_1 = Level0_Level1_1_Level2_1_Level3_1 { x1: 4 };
    let mut x5: Level0_Level1_1_Level2_1_Level3_2 =
        Level0_Level1_1_Level2_1_Level3_2 { x1: 5, x2: 6 };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
