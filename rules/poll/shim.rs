// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, Record, TriviallyCopyable, ZeroInitialization};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pollfd>())]
pub struct Pollfd {
    #[offset(offset_of!(::libc::pollfd, fd))]
    pub fd: i32,
    #[offset(offset_of!(::libc::pollfd, events))]
    pub events: i16,
    #[offset(offset_of!(::libc::pollfd, revents))]
    pub revents: i16,
}

impl ByteRepr for ::libc::pollfd {}

crate::constructor::impl_trivial_copy_move!(::libc::pollfd,);

crate::constructor::impl_default_by_zeroed!(::libc::pollfd,);
