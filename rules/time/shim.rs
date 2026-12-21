// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, Ptr, Record, TriviallyCopyable, ZeroInitialization};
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
#[byte_size(size_of::<::libc::tm>())]
pub struct Tm {
    #[offset(offset_of!(::libc::tm, tm_sec))]
    pub tm_sec: i32,
    #[offset(offset_of!(::libc::tm, tm_min))]
    pub tm_min: i32,
    #[offset(offset_of!(::libc::tm, tm_hour))]
    pub tm_hour: i32,
    #[offset(offset_of!(::libc::tm, tm_mday))]
    pub tm_mday: i32,
    #[offset(offset_of!(::libc::tm, tm_mon))]
    pub tm_mon: i32,
    #[offset(offset_of!(::libc::tm, tm_year))]
    pub tm_year: i32,
    #[offset(offset_of!(::libc::tm, tm_wday))]
    pub tm_wday: i32,
    #[offset(offset_of!(::libc::tm, tm_yday))]
    pub tm_yday: i32,
    #[offset(offset_of!(::libc::tm, tm_isdst))]
    pub tm_isdst: i32,
    #[offset(offset_of!(::libc::tm, tm_gmtoff))]
    pub tm_gmtoff: i64,
    #[offset(offset_of!(::libc::tm, tm_zone))]
    pub tm_zone: Ptr<i8>,
}

impl Tm {
    pub fn from_zoned(dt: &jiff::Zoned) -> Self {
        #[cfg(target_os = "linux")]
        let zone: &'static [u8] = b"GMT";
        #[cfg(target_os = "macos")]
        let zone: &'static [u8] = b"UTC";
        Tm {
            tm_sec: dt.second() as i32,
            tm_min: dt.minute() as i32,
            tm_hour: dt.hour() as i32,
            tm_mday: dt.day() as i32,
            tm_mon: dt.month() as i32 - 1,
            tm_year: dt.year() as i32 - 1900,
            tm_wday: dt.weekday().to_sunday_zero_offset() as i32,
            tm_yday: dt.day_of_year() as i32 - 1,
            tm_isdst: 0,
            tm_gmtoff: dt.offset().seconds() as i64,
            tm_zone: Ptr::<i8>::from_string_literal(zone),
        }
    }

    pub fn to_civil(&self) -> Result<jiff::civil::DateTime, jiff::Error> {
        jiff::civil::DateTime::new(
            (self.tm_year + 1900) as i16,
            (self.tm_mon + 1) as i8,
            self.tm_mday as i8,
            self.tm_hour as i8,
            self.tm_min as i8,
            self.tm_sec as i8,
            0,
        )
    }
}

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
#[byte_size(size_of::<::libc::timeval>())]
pub struct Timeval {
    #[offset(offset_of!(::libc::timeval, tv_sec))]
    pub tv_sec: i64,
    #[offset(offset_of!(::libc::timeval, tv_usec))]
    pub tv_usec: i64,
}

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
#[byte_size(size_of::<::libc::timespec>())]
pub struct Timespec {
    #[offset(offset_of!(::libc::timespec, tv_sec))]
    pub tv_sec: i64,
    #[offset(offset_of!(::libc::timespec, tv_nsec))]
    pub tv_nsec: i64,
}

impl ByteRepr for ::libc::tm {}
impl ByteRepr for ::libc::timeval {}
impl ByteRepr for ::libc::timespec {}
impl ByteRepr for ::libc::timezone {}

crate::constructor::impl_trivial_copy_move!(::libc::tm, ::libc::timeval, ::libc::timespec,);

crate::constructor::impl_default_by_zeroed!(::libc::tm, ::libc::timeval, ::libc::timespec,);
