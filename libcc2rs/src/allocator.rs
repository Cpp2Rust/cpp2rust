// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::ZeroInitializationUnsafe;
use crate::capture::{Destructible, DestructibleUnsafe};
use crate::cmp::{Cpp17EqualityComparable, Cpp17EqualityComparableUnsafe};
use crate::constructor::{CopyConstructible, CopyConstructibleUnsafe};
use crate::conversion::{Constructor, ConstructorUnsafe};
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe, Pointer, PointerUnsafe};
use crate::reinterpret::ByteRepr;
use crate::type_traits::BoolConstant;

// [allocator.requirements.general]
pub trait Cpp17Allocator: CopyConstructible + Cpp17EqualityComparable {
    type ValueType: ByteRepr;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    fn allocate(this: LvalueRef<Self>, n: usize) -> Pointer<Self::ValueType>;

    fn deallocate(this: LvalueRef<Self>, p: Pointer<Self::ValueType>, n: usize);

    fn construct<C: Constructor<Args> + ByteRepr, Args>(
        _this: LvalueRef<Self>,
        p: Pointer<C>,
        args: Args,
    ) {
        C::constructor(p.as_pointer(), args)
    }

    fn destroy<C: Destructible + ByteRepr>(_this: LvalueRef<Self>, p: Pointer<C>) {
        C::destroy(p.as_pointer())
    }

    fn max_size(_this: LvalueRef<Const<Self>>) -> usize {
        usize::MAX / size_of::<Self::ValueType>().max(1)
    }

    fn select_on_container_copy_construction(
        __return: crate::Ptr<Self>,
        this: LvalueRef<Const<Self>>,
    ) {
        Self::copy_constructor(__return, this)
    }
}

pub trait Cpp17AllocatorUnsafe: CopyConstructibleUnsafe + Cpp17EqualityComparableUnsafe {
    type ValueType: ZeroInitializationUnsafe;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate(this: LvalueRefUnsafe<Self>, n: usize) -> PointerUnsafe<Self::ValueType>;

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `this`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(this: LvalueRefUnsafe<Self>, p: PointerUnsafe<Self::ValueType>, n: usize);

    /// # Safety
    /// `p` is storage for a `C`, and `args` refer to live objects.
    unsafe fn construct<C: ConstructorUnsafe<Args> + ZeroInitializationUnsafe, Args>(
        _this: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<C>,
        args: Args,
    ) {
        unsafe { C::constructor(p.as_ptr(), args) }
    }

    /// # Safety
    /// `p` must point to a live `C`.
    unsafe fn destroy<C: DestructibleUnsafe + ZeroInitializationUnsafe>(
        _this: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<C>,
    ) {
        unsafe { C::destroy(p.as_ptr()) }
    }

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn max_size(_this: LvalueRefUnsafe<Const<Self>>) -> usize {
        usize::MAX / size_of::<Self::ValueType>().max(1)
    }

    /// # Safety
    /// `__return` is storage for an allocator, and `this` refers to a live one.
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        this: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { Self::copy_constructor(__return, this) }
    }
}
