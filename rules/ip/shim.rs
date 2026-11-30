// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, CopyAssignable, CopyConstructible, MoveAssignable, MoveConstructible, Ptr, Record,
    ZeroInitialization,
};

#[derive(
    Clone,
    Default,
    Record,
    ByteRepr,
    ZeroInitialization,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(4)]
pub struct InAddr {
    #[offset(0)]
    pub s_addr: u32,
}

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(16)]
pub struct In6Addr {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub s6_addr: Box<[u8]>,
}

impl In6Addr {
    pub fn s6_addr(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
}

impl Default for In6Addr {
    fn default() -> Self {
        Self {
            s6_addr: vec![0u8; 16].into_boxed_slice(),
        }
    }
}

impl ByteRepr for ::libc::in_addr {}
impl ByteRepr for ::libc::in6_addr {}

crate::constructor::impl_trivial_copy_move!(
    ::libc::in_addr,
    ::libc::in6_addr,
);
