// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::ZeroInitializationUnsafe;
use crate::capture::{Destructible, DestructibleUnsafe};
use crate::cmp::{
    Cpp17EqualityComparable, Cpp17EqualityComparableUnsafe, NotEqualComparable,
    NotEqualComparableUnsafe,
};
use crate::constructor::{CopyConstructible, CopyConstructibleUnsafe};
use crate::conversion::{Constructor, ConstructorUnsafe};
use crate::reference::{
    Const, LvalueRef, LvalueRefUnsafe, Pointer, PointerUnsafe, RvalueRef, RvalueRefUnsafe,
};
use crate::reinterpret::ByteRepr;
use crate::type_traits::BoolConstant;
use crate::void::AnyPtr;

// [allocator.requirements.general]
pub trait Cpp17Allocator: CopyConstructible + Cpp17EqualityComparable + NotEqualComparable {
    type ValueType: ByteRepr;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    fn allocate(this: LvalueRef<Self>, n: Self::SizeType) -> Pointer<Self::ValueType>;

    fn allocate_hint(
        this: LvalueRef<Self>,
        n: Self::SizeType,
        _hint: AnyPtr,
    ) -> Pointer<Self::ValueType> {
        Self::allocate(this, n)
    }

    fn allocate_at_least(
        this: LvalueRef<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<Pointer<Self::ValueType>, Self::SizeType> {
        AllocationResult {
            ptr: Self::allocate(this, n),
            count: n,
        }
    }

    fn deallocate(this: LvalueRef<Self>, p: Pointer<Self::ValueType>, n: Self::SizeType);

    fn max_size(this: LvalueRef<Const<Self>>) -> Self::SizeType;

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

    fn select_on_container_copy_construction(
        __return: crate::Ptr<Self>,
        this: LvalueRef<Const<Self>>,
    ) {
        Self::copy_constructor(__return, this)
    }

    fn propagate_on_container_copy_assignment(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>);

    fn propagate_on_container_move_assignment(this: LvalueRef<Self>, src: RvalueRef<Self>);

    fn propagate_on_container_swap(this: LvalueRef<Self>, other: LvalueRef<Self>);
}

pub trait Cpp17AllocatorUnsafe:
    CopyConstructibleUnsafe + Cpp17EqualityComparableUnsafe + NotEqualComparableUnsafe
{
    type ValueType: ZeroInitializationUnsafe;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate(
        this: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> PointerUnsafe<Self::ValueType>;

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate_hint(
        this: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        _hint: *const ::libc::c_void,
    ) -> PointerUnsafe<Self::ValueType> {
        unsafe { Self::allocate(this, n) }
    }

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate_at_least(
        this: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<PointerUnsafe<Self::ValueType>, Self::SizeType> {
        AllocationResult {
            ptr: unsafe { Self::allocate(this, n) },
            count: n,
        }
    }

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `this`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(
        this: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<Self::ValueType>,
        n: Self::SizeType,
    );

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn max_size(this: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType;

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
    /// `__return` is storage for an allocator, and `this` refers to a live one.
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        this: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { Self::copy_constructor(__return, this) }
    }

    /// # Safety
    /// `this` and `src` must refer to live allocators.
    unsafe fn propagate_on_container_copy_assignment(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    );

    /// # Safety
    /// `this` and `src` must refer to live allocators.
    unsafe fn propagate_on_container_move_assignment(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    );

    /// # Safety
    /// `this` and `other` must refer to live allocators.
    unsafe fn propagate_on_container_swap(
        this: LvalueRefUnsafe<Self>,
        other: LvalueRefUnsafe<Self>,
    );
}

// [allocator.traits.other]
pub struct AllocationResult<Pointer, SizeType> {
    pub ptr: Pointer,
    pub count: SizeType,
}
