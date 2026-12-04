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
#[byte_size(152)]
pub struct S {
    #[offset(0)]
    pub as_: i32,
    #[offset(4)]
    pub async_: i32,
    #[offset(8)]
    pub await_: i32,
    #[offset(12)]
    pub crate_: i32,
    #[offset(16)]
    pub dyn_: i32,
    #[offset(20)]
    pub fn_: i32,
    #[offset(24)]
    pub impl_: i32,
    #[offset(28)]
    pub in_: i32,
    #[offset(32)]
    pub let_: i32,
    #[offset(36)]
    pub loop_: i32,
    #[offset(40)]
    pub match_: i32,
    #[offset(44)]
    pub mod_: i32,
    #[offset(48)]
    pub move_: i32,
    #[offset(52)]
    pub mut_: i32,
    #[offset(56)]
    pub pub_: i32,
    #[offset(60)]
    pub ref_: i32,
    #[offset(64)]
    pub self_: i32,
    #[offset(68)]
    pub Self_: i32,
    #[offset(72)]
    pub super_: i32,
    #[offset(76)]
    pub trait_: i32,
    #[offset(80)]
    pub type_: i32,
    #[offset(84)]
    pub unsafe_: i32,
    #[offset(88)]
    pub use_: i32,
    #[offset(92)]
    pub where_: i32,
    #[offset(96)]
    pub abstract_: i32,
    #[offset(100)]
    pub become_: i32,
    #[offset(104)]
    pub box_: i32,
    #[offset(108)]
    pub final_: i32,
    #[offset(112)]
    pub gen_: i32,
    #[offset(116)]
    pub macro_: i32,
    #[offset(120)]
    pub override_: i32,
    #[offset(124)]
    pub priv_: i32,
    #[offset(128)]
    pub unsized_: i32,
    #[offset(132)]
    pub yield_: i32,
    #[offset(136)]
    pub macro_rules_: i32,
    #[offset(140)]
    pub raw_: i32,
    #[offset(144)]
    pub safe_: i32,
    #[offset(148)]
    pub vec_: i32,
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
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct type_ {
    #[offset(0)]
    pub v: i32,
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
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct loop_ {
    #[offset(0)]
    #[byte_size(4)]
    pub t: type_,
}
pub fn foo_0(
    mut as_: i32,
    mut async_: i32,
    mut await_: i32,
    mut crate_: i32,
    mut dyn_: i32,
    mut fn_: i32,
    mut impl_: i32,
    mut in_: i32,
    mut let_: i32,
    mut loop_: i32,
    mut match_: i32,
    mut mod_: i32,
    mut move_: i32,
    mut mut_: i32,
    mut pub_: i32,
    mut ref_: i32,
    mut self_: i32,
    mut Self_: i32,
    mut super_: i32,
    mut trait_: i32,
    mut type_: i32,
    mut unsafe_: i32,
    mut use_: i32,
    mut where_: i32,
    mut abstract_: i32,
    mut become_: i32,
    mut box_: i32,
    mut final_: i32,
    mut gen_: i32,
    mut macro_: i32,
    mut override_: i32,
    mut priv_: i32,
    mut unsized_: i32,
    mut yield_: i32,
    mut macro_rules_: i32,
    mut raw_: i32,
    mut safe_: i32,
    mut vec_: i32,
    mut dummy: i32,
) -> i32 {
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut s: S = S {
        as_: 0,
        async_: 0,
        await_: 0,
        crate_: 0,
        dyn_: 0,
        fn_: 0,
        impl_: 0,
        in_: 0,
        let_: 0,
        loop_: 0,
        match_: 0,
        mod_: 0,
        move_: 0,
        mut_: 0,
        pub_: 0,
        ref_: 0,
        self_: 0,
        Self_: 0,
        super_: 0,
        trait_: 0,
        type_: 0,
        unsafe_: 0,
        use_: 0,
        where_: 0,
        abstract_: 0,
        become_: 0,
        box_: 0,
        final_: 0,
        gen_: 0,
        macro_: 0,
        override_: 0,
        priv_: 0,
        unsized_: 0,
        yield_: 0,
        macro_rules_: 0,
        raw_: 0,
        safe_: 0,
        vec_: 0,
    };
    let mut as_: i32 = 0;
    let mut async_: i32 = 0;
    let mut await_: i32 = 0;
    let mut crate_: i32 = 0;
    let mut dyn_: i32 = 0;
    let mut fn_: i32 = 0;
    let mut impl_: i32 = 0;
    let mut in_: i32 = 0;
    let mut let_: i32 = 0;
    let mut loop_: i32 = 0;
    let mut match_: i32 = 0;
    let mut mod_: i32 = 0;
    let mut move_: i32 = 0;
    let mut mut_: i32 = 0;
    let mut pub_: i32 = 0;
    let mut ref_: i32 = 0;
    let mut self_: i32 = 0;
    let mut Self_: i32 = 0;
    let mut super_: i32 = 0;
    let mut trait_: i32 = 0;
    let mut type_: i32 = 0;
    let mut unsafe_: i32 = 0;
    let mut use_: i32 = 0;
    let mut where_: i32 = 0;
    let mut abstract_: i32 = 0;
    let mut become_: i32 = 0;
    let mut box_: i32 = 0;
    let mut final_: i32 = 0;
    let mut gen_: i32 = 0;
    let mut macro_: i32 = 0;
    let mut override_: i32 = 0;
    let mut priv_: i32 = 0;
    let mut unsized_: i32 = 0;
    let mut yield_: i32 = 0;
    let mut macro_rules_: i32 = 0;
    let mut raw_: i32 = 0;
    let mut safe_: i32 = 0;
    let mut vec_: i32 = 0;
    let mut l: loop_ = loop_ { t: type_ { v: 3 } };
    let mut t: type_ = l.t;
    return ({
        foo_0(
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            (t.v - 3),
        )
    });
}
pub fn __cpp2rust_init_globals() {}
