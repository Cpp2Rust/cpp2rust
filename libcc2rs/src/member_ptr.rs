// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::TypeId;

use crate::Record;
use crate::fn_ptr_arg::{ArgRepr, FnPtrArg};
use crate::initialization::{ZeroInitialization, ZeroInitializationUnsafe};
use crate::rc::Ptr;
use crate::reinterpret::ByteRepr;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DataMemberPointer(isize);

impl DataMemberPointer {
    #[inline]
    pub const fn null() -> Self {
        DataMemberPointer(-1)
    }

    #[inline]
    pub const fn from_offset(offset: isize) -> Self {
        DataMemberPointer(offset)
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0 == -1
    }

    #[inline]
    pub fn offset(self) -> isize {
        if self.is_null() {
            panic!("ub: null member pointer");
        }
        self.0
    }
}

impl ByteRepr for DataMemberPointer {
    #[inline]
    fn byte_size() -> usize {
        std::mem::size_of::<isize>()
    }
    #[inline]
    fn to_bytes(&self, buf: &mut [u8]) {
        buf.copy_from_slice(&self.0.to_ne_bytes());
    }
    #[inline]
    fn from_bytes(buf: &[u8]) -> Self {
        let mut a = [0u8; std::mem::size_of::<isize>()];
        a.copy_from_slice(buf);
        DataMemberPointer(isize::from_ne_bytes(a))
    }
}

impl ZeroInitialization for DataMemberPointer {
    #[inline]
    fn zero_init() -> Self {
        Self::null()
    }
}

impl ZeroInitializationUnsafe for DataMemberPointer {
    #[inline]
    unsafe fn zero_init() -> Self {
        Self::null()
    }
}

impl FnPtrArg for DataMemberPointer {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        self.0.to_repr()
    }
    #[inline]
    fn from_repr(r: ArgRepr) -> Self {
        DataMemberPointer(isize::from_repr(r))
    }
}

fn member_of<C: Record, T: 'static>(object: &C, offset: usize) -> &T {
    object
        .locate(offset, TypeId::of::<T>())
        .and_then(|member| member.downcast_ref::<T>())
        .unwrap_or_else(|| panic!("ub: invalid member pointer"))
}

fn member_of_mut<C: Record, T: 'static>(object: &mut C, offset: usize) -> &mut T {
    object
        .locate_mut(offset, TypeId::of::<T>())
        .and_then(|member| member.downcast_mut::<T>())
        .unwrap_or_else(|| panic!("ub: invalid member pointer"))
}

impl<C: Record> Ptr<C> {
    #[inline]
    pub fn member<T: ByteRepr>(&self, member: DataMemberPointer) -> Ptr<T> {
        if member.is_null() {
            panic!("ub: null member pointer");
        }
        let offset = member.0 as usize;
        self.field_ptr_at(
            move |object| member_of(object, offset),
            move |object| member_of_mut(object, offset),
            offset,
        )
    }
}
