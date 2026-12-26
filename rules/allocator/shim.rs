// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::marker::PhantomData;
use std::mem::MaybeUninit;

use crate::{
    ByteRepr, Const, Constructor, ConstructorUnsafe, Cpp17Allocator, Cpp17AllocatorUnsafe,
    Cpp17EqualityComparable, Cpp17EqualityComparableUnsafe, Destructible, DestructibleUnsafe,
    LvalueRef, LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, NotEqualComparable,
    NotEqualComparableUnsafe, Ptr, RvalueRef, RvalueRefUnsafe, ZeroInitialization,
    ZeroInitializationUnsafe,
};

// std::allocator<T> in the refcount model.
pub struct CxxAllocator<T>(PhantomData<T>);

impl<T> ZeroInitialization for CxxAllocator<T> {
    fn zero_init() -> Self {
        Self(PhantomData)
    }
}

impl<T> crate::IsNothrowMoveConstructible for CxxAllocator<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for CxxAllocator<T> {
    type Type = crate::TrueType;
}

impl<T> crate::Decay for CxxAllocator<T> {
    type Type = Self;
}

impl<T: ByteRepr, C: Constructor<Args>, Args> crate::Cpp17AllocatorConstruct<C, Args>
    for CxxAllocator<T>
{
    fn construct(_this: LvalueRef<Self>, p: Ptr<C>, args: Args) {
        C::construct(p, args)
    }
}

impl<T: ByteRepr, C: ByteRepr> crate::Cpp17AllocatorDestroy<C> for CxxAllocator<T> {}

impl<T: ByteRepr> ByteRepr for CxxAllocator<T> {}

impl<T: ByteRepr> Constructor<()> for CxxAllocator<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self(PhantomData));
    }
}

impl<T: ByteRepr> Destructible for CxxAllocator<T> {
    fn destroy(_: LvalueRef<Self>) {}
}

impl<T: ByteRepr> Constructor<(RvalueRef<Self>,)> for CxxAllocator<T> {
    fn construct(this: Ptr<Self>, _: (RvalueRef<Self>,)) {
        this.write(Self(PhantomData));
    }
}

impl<T: ByteRepr> Constructor<(LvalueRef<Const<Self>>,)> for CxxAllocator<T> {
    fn construct(this: Ptr<Self>, _: (LvalueRef<Const<Self>>,)) {
        this.write(Self(PhantomData));
    }
}

impl<T: ByteRepr> Cpp17EqualityComparable for CxxAllocator<T> {
    type EqualResult = bool;

    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(a, b));
    }

    fn is_equal(_: LvalueRef<Const<Self>>, _: LvalueRef<Const<Self>>) -> bool {
        true
    }
}

impl<T: ByteRepr> NotEqualComparable for CxxAllocator<T> {
    type NotEqualResult = bool;

    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(a, b));
    }

    fn is_not_equal(_: LvalueRef<Const<Self>>, _: LvalueRef<Const<Self>>) -> bool {
        false
    }
}

impl<T: ByteRepr> MoveAssignable for CxxAllocator<T> {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        this
    }
}

impl<T: ZeroInitialization + ByteRepr> Cpp17Allocator for CxxAllocator<T> {
    type ValueType = T;
    type SizeType = usize;
    type DifferenceType = isize;
    type PropagateOnContainerCopyAssignment = crate::FalseType;
    type PropagateOnContainerMoveAssignment = crate::TrueType;
    type PropagateOnContainerSwap = crate::FalseType;
    type IsAlwaysEqual = crate::TrueType;

    fn allocate(_: LvalueRef<Self>, n: usize) -> Ptr<T> {
        allocate(n)
    }

    fn deallocate(_: LvalueRef<Self>, p: Ptr<T>, _: usize) {
        free(p);
    }
}

// std::allocator<T> in the unsafe model.
pub struct CxxAllocatorUnsafe<T>(PhantomData<T>);

impl<T: 'static> ByteRepr for CxxAllocatorUnsafe<T> {}

impl<T> ZeroInitializationUnsafe for CxxAllocatorUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self(PhantomData)
    }
}

impl<T> crate::IsNothrowMoveConstructible for CxxAllocatorUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for CxxAllocatorUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> crate::Decay for CxxAllocatorUnsafe<T> {
    type Type = Self;
}

impl<T, C: ConstructorUnsafe<Args>, Args> crate::Cpp17AllocatorConstructUnsafe<C, Args>
    for CxxAllocatorUnsafe<T>
{
    unsafe fn construct(_this: LvalueRefUnsafe<Self>, p: *mut C, args: Args) {
        unsafe { C::construct(p, args) }
    }
}

impl<T, C> crate::Cpp17AllocatorDestroyUnsafe<C> for CxxAllocatorUnsafe<T> {}

impl<T> ConstructorUnsafe<()> for CxxAllocatorUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self(PhantomData)) }
    }
}

impl<T> DestructibleUnsafe for CxxAllocatorUnsafe<T> {
    unsafe fn destroy(_: LvalueRefUnsafe<Self>) {}
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxAllocatorUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: (RvalueRefUnsafe<Self>,)) {
        unsafe { this.write(Self(PhantomData)) }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxAllocatorUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { this.write(Self(PhantomData)) }
    }
}

impl<T: 'static> Cpp17EqualityComparableUnsafe for CxxAllocatorUnsafe<T> {
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(a, b)) }
    }

    unsafe fn is_equal(_: LvalueRefUnsafe<Const<Self>>, _: LvalueRefUnsafe<Const<Self>>) -> bool {
        true
    }
}

impl<T: 'static> NotEqualComparableUnsafe for CxxAllocatorUnsafe<T> {
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(a, b)) }
    }

    unsafe fn is_not_equal(
        _: LvalueRefUnsafe<Const<Self>>,
        _: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        false
    }
}

impl<T> MoveAssignableUnsafe for CxxAllocatorUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        _: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        this
    }
}

impl<T: ZeroInitializationUnsafe> Cpp17AllocatorUnsafe for CxxAllocatorUnsafe<T> {
    type ValueType = T;
    type SizeType = usize;
    type DifferenceType = isize;
    type PropagateOnContainerCopyAssignment = crate::FalseType;
    type PropagateOnContainerMoveAssignment = crate::TrueType;
    type PropagateOnContainerSwap = crate::FalseType;
    type IsAlwaysEqual = crate::TrueType;

    unsafe fn allocate(_: LvalueRefUnsafe<Self>, n: usize) -> *mut T {
        allocate_unsafe(n)
    }

    unsafe fn deallocate(_: LvalueRefUnsafe<Self>, p: *mut T, n: usize) {
        unsafe { free_unsafe(p, n) }
    }
}

fn allocate<T: ZeroInitialization + ByteRepr>(n: usize) -> Ptr<T> {
    if n == 0 {
        return Ptr::null();
    }
    Ptr::alloc_array((0..n).map(|_| T::zero_init()).collect())
}

fn free<T: ByteRepr>(start: Ptr<T>) {
    if !start.is_null() {
        start.delete();
    }
}

fn allocate_unsafe<T>(n: usize) -> *mut T {
    if n == 0 {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::<[T]>::new_uninit_slice(n)).cast()
}

/// # Safety
/// `start` is null, or the start of an allocation of `cap` objects, none of
/// which is alive.
unsafe fn free_unsafe<T>(start: *mut T, cap: usize) {
    if !start.is_null() {
        let slots = std::ptr::slice_from_raw_parts_mut(start.cast::<MaybeUninit<T>>(), cap);
        drop(unsafe { Box::from_raw(slots) });
    }
}
