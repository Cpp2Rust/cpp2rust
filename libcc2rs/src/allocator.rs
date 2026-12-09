// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::ZeroInitializationUnsafe;
use crate::capture::{Destructible, DestructibleUnsafe};
use crate::cmp::{Cpp17EqualityComparable, Cpp17EqualityComparableUnsafe};
use crate::constructor::{
    CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe,
    MoveAssignable, MoveAssignableUnsafe, Swappable, SwappableUnsafe,
};
use crate::conversion::{Constructor, ConstructorUnsafe};
use crate::reference::{
    Const, LvalueRef, LvalueRefUnsafe, Pointer, PointerUnsafe, RvalueRef, RvalueRefUnsafe,
};
use crate::reinterpret::ByteRepr;
use crate::type_traits::{BoolConstant, FalseType, TrueType};
use crate::void::AnyPtr;

// [allocator.requirements.general]
pub trait Cpp17Allocator: ByteRepr + Sized {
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
    ) where
        Self: CopyConstructible,
    {
        Self::copy_constructor(__return, this)
    }
}

pub trait Cpp17AllocatorUnsafe: Sized {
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
    ) where
        Self: CopyConstructibleUnsafe,
    {
        unsafe { Self::copy_constructor(__return, this) }
    }
}

// [allocator.traits.other]
pub struct AllocationResult<Pointer, SizeType> {
    pub ptr: Pointer,
    pub count: SizeType,
}

// [container.reqmts]
pub trait PropagateCopyAssignment<A: ByteRepr> {
    fn propagate(this: LvalueRef<A>, src: LvalueRef<Const<A>>);
}

impl<A: ByteRepr> PropagateCopyAssignment<A> for FalseType {
    fn propagate(_: LvalueRef<A>, _: LvalueRef<Const<A>>) {}
}

impl<A: CopyAssignable> PropagateCopyAssignment<A> for TrueType {
    fn propagate(this: LvalueRef<A>, src: LvalueRef<Const<A>>) {
        A::copy_assign(this.as_pointer(), src);
    }
}

pub trait PropagateMoveAssignment<A: ByteRepr> {
    fn propagate(this: LvalueRef<A>, src: RvalueRef<A>);
}

impl<A: ByteRepr> PropagateMoveAssignment<A> for FalseType {
    fn propagate(_: LvalueRef<A>, _: RvalueRef<A>) {}
}

impl<A: MoveAssignable> PropagateMoveAssignment<A> for TrueType {
    fn propagate(this: LvalueRef<A>, src: RvalueRef<A>) {
        A::move_assign(this.as_pointer(), src);
    }
}

pub trait PropagateSwap<A: ByteRepr> {
    fn propagate(this: LvalueRef<A>, other: LvalueRef<A>);
}

impl<A: ByteRepr> PropagateSwap<A> for FalseType {
    fn propagate(_: LvalueRef<A>, _: LvalueRef<A>) {}
}

impl<A: Swappable> PropagateSwap<A> for TrueType {
    fn propagate(this: LvalueRef<A>, other: LvalueRef<A>) {
        A::swap(this, other);
    }
}

pub trait AllocatorsEqual<A: ByteRepr> {
    fn equal(a: LvalueRef<Const<A>>, b: LvalueRef<Const<A>>) -> bool;
}

impl<A: ByteRepr> AllocatorsEqual<A> for TrueType {
    fn equal(_: LvalueRef<Const<A>>, _: LvalueRef<Const<A>>) -> bool {
        true
    }
}

impl<A: Cpp17EqualityComparable> AllocatorsEqual<A> for FalseType {
    fn equal(a: LvalueRef<Const<A>>, b: LvalueRef<Const<A>>) -> bool {
        A::is_equal(a, b)
    }
}

pub trait PropagateCopyAssignmentUnsafe<A> {
    /// # Safety
    /// `this` and `src` must refer to live allocators.
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: LvalueRefUnsafe<Const<A>>);
}

impl<A> PropagateCopyAssignmentUnsafe<A> for FalseType {
    unsafe fn propagate(_: LvalueRefUnsafe<A>, _: LvalueRefUnsafe<Const<A>>) {}
}

impl<A: CopyAssignableUnsafe> PropagateCopyAssignmentUnsafe<A> for TrueType {
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: LvalueRefUnsafe<Const<A>>) {
        unsafe { A::copy_assign(this.as_ptr(), src) };
    }
}

pub trait PropagateMoveAssignmentUnsafe<A> {
    /// # Safety
    /// `this` and `src` must refer to live allocators.
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: RvalueRefUnsafe<A>);
}

impl<A> PropagateMoveAssignmentUnsafe<A> for FalseType {
    unsafe fn propagate(_: LvalueRefUnsafe<A>, _: RvalueRefUnsafe<A>) {}
}

impl<A: MoveAssignableUnsafe> PropagateMoveAssignmentUnsafe<A> for TrueType {
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: RvalueRefUnsafe<A>) {
        unsafe { A::move_assign(this.as_ptr(), src) };
    }
}

pub trait PropagateSwapUnsafe<A> {
    /// # Safety
    /// `this` and `other` must refer to live allocators.
    unsafe fn propagate(this: LvalueRefUnsafe<A>, other: LvalueRefUnsafe<A>);
}

impl<A> PropagateSwapUnsafe<A> for FalseType {
    unsafe fn propagate(_: LvalueRefUnsafe<A>, _: LvalueRefUnsafe<A>) {}
}

impl<A: SwappableUnsafe> PropagateSwapUnsafe<A> for TrueType {
    unsafe fn propagate(this: LvalueRefUnsafe<A>, other: LvalueRefUnsafe<A>) {
        unsafe { A::swap(this, other) };
    }
}

pub trait AllocatorsEqualUnsafe<A> {
    /// # Safety
    /// `a` and `b` must refer to live allocators.
    unsafe fn equal(a: LvalueRefUnsafe<Const<A>>, b: LvalueRefUnsafe<Const<A>>) -> bool;
}

impl<A> AllocatorsEqualUnsafe<A> for TrueType {
    unsafe fn equal(_: LvalueRefUnsafe<Const<A>>, _: LvalueRefUnsafe<Const<A>>) -> bool {
        true
    }
}

impl<A: Cpp17EqualityComparableUnsafe> AllocatorsEqualUnsafe<A> for FalseType {
    unsafe fn equal(a: LvalueRefUnsafe<Const<A>>, b: LvalueRefUnsafe<Const<A>>) -> bool {
        unsafe { A::is_equal(a, b) }
    }
}
