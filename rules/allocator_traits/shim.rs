// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::ops::Div;

use crate::{
    AnyPtr, BoolConstant, ByteRepr, Const, Constructor, ConstructorUnsafe, CopyAssignable,
    CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe, Cpp17EqualityComparable,
    Cpp17EqualityComparableUnsafe, Destructible, DestructibleUnsafe, FalseType, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, NumericLimits, Pointer, PointerUnsafe,
    Ptr, RvalueRef, RvalueRefUnsafe, Swappable, SwappableUnsafe, TrueType,
    ZeroInitializationUnsafe,
};

// [allocator.requirements.general]: an allocator class. The member types are
// those of allocator_traits<A>, and the Has* facts say whether the class
// declares the optional member functions.
pub trait Cpp17Allocator: ByteRepr + Sized {
    type ValueType: ByteRepr;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;
    type HasAllocateHint: BoolConstant;
    type HasMaxSize: BoolConstant;
    type HasSelectOnContainerCopyConstruction: BoolConstant;

    fn allocate(this: LvalueRef<Self>, n: Self::SizeType) -> Pointer<Self::ValueType>;

    fn deallocate(this: LvalueRef<Self>, p: Pointer<Self::ValueType>, n: Self::SizeType);
}

// a.allocate(n, y)
pub trait Cpp17AllocatorAllocateHint: Cpp17Allocator {
    fn allocate_hint(
        this: LvalueRef<Self>,
        n: Self::SizeType,
        hint: AnyPtr,
    ) -> Pointer<Self::ValueType>;
}

// a.max_size()
pub trait Cpp17AllocatorMaxSize: Cpp17Allocator {
    fn max_size(this: LvalueRef<Const<Self>>) -> Self::SizeType;
}

// a.select_on_container_copy_construction()
pub trait Cpp17AllocatorSelectOnContainerCopyConstruction: Cpp17Allocator {
    fn select_on_container_copy_construction(__return: Ptr<Self>, this: LvalueRef<Const<Self>>);
}

pub trait Cpp17AllocatorUnsafe: Sized {
    type ValueType: ZeroInitializationUnsafe;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;
    type HasAllocateHint: BoolConstant;
    type HasMaxSize: BoolConstant;
    type HasSelectOnContainerCopyConstruction: BoolConstant;

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate(
        this: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> PointerUnsafe<Self::ValueType>;

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `this`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(
        this: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<Self::ValueType>,
        n: Self::SizeType,
    );
}

pub trait Cpp17AllocatorAllocateHintUnsafe: Cpp17AllocatorUnsafe {
    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate_hint(
        this: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        hint: *const ::libc::c_void,
    ) -> PointerUnsafe<Self::ValueType>;
}

pub trait Cpp17AllocatorMaxSizeUnsafe: Cpp17AllocatorUnsafe {
    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn max_size(this: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType;
}

pub trait Cpp17AllocatorSelectOnContainerCopyConstructionUnsafe: Cpp17AllocatorUnsafe {
    /// # Safety
    /// `__return` is storage for an allocator, and `this` refers to a live one.
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        this: LvalueRefUnsafe<Const<Self>>,
    );
}

// [allocator.traits.members]: the member of the allocator class if it declares
// it, and the default otherwise.
pub trait AllocateHint<A: Cpp17Allocator> {
    fn allocate_hint(a: LvalueRef<A>, n: A::SizeType, hint: AnyPtr) -> Pointer<A::ValueType>;
}

impl<A: Cpp17AllocatorAllocateHint> AllocateHint<A> for TrueType {
    fn allocate_hint(a: LvalueRef<A>, n: A::SizeType, hint: AnyPtr) -> Pointer<A::ValueType> {
        A::allocate_hint(a, n, hint)
    }
}

impl<A: Cpp17Allocator> AllocateHint<A> for FalseType {
    fn allocate_hint(a: LvalueRef<A>, n: A::SizeType, _: AnyPtr) -> Pointer<A::ValueType> {
        A::allocate(a, n)
    }
}

pub trait MaxSize<A: Cpp17Allocator> {
    fn max_size(a: LvalueRef<Const<A>>) -> A::SizeType;
}

impl<A: Cpp17AllocatorMaxSize> MaxSize<A> for TrueType {
    fn max_size(a: LvalueRef<Const<A>>) -> A::SizeType {
        A::max_size(a)
    }
}

impl<A: Cpp17Allocator> MaxSize<A> for FalseType
where
    A::SizeType: NumericLimits + Div<Output = A::SizeType> + TryFrom<usize>,
{
    fn max_size(_: LvalueRef<Const<A>>) -> A::SizeType {
        default_max_size::<A::SizeType, A::ValueType>()
    }
}

pub trait SelectOnContainerCopyConstruction<A: Cpp17Allocator> {
    fn select_on_container_copy_construction(__return: Ptr<A>, a: LvalueRef<Const<A>>);
}

impl<A: Cpp17AllocatorSelectOnContainerCopyConstruction> SelectOnContainerCopyConstruction<A>
    for TrueType
{
    fn select_on_container_copy_construction(__return: Ptr<A>, a: LvalueRef<Const<A>>) {
        A::select_on_container_copy_construction(__return, a)
    }
}

impl<A: Cpp17Allocator + CopyConstructible> SelectOnContainerCopyConstruction<A> for FalseType {
    fn select_on_container_copy_construction(__return: Ptr<A>, a: LvalueRef<Const<A>>) {
        A::copy_constructor(__return, a)
    }
}

pub trait AllocateHintUnsafe<A: Cpp17AllocatorUnsafe> {
    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<A>,
        n: A::SizeType,
        hint: *const ::libc::c_void,
    ) -> PointerUnsafe<A::ValueType>;
}

impl<A: Cpp17AllocatorAllocateHintUnsafe> AllocateHintUnsafe<A> for TrueType {
    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<A>,
        n: A::SizeType,
        hint: *const ::libc::c_void,
    ) -> PointerUnsafe<A::ValueType> {
        unsafe { A::allocate_hint(a, n, hint) }
    }
}

impl<A: Cpp17AllocatorUnsafe> AllocateHintUnsafe<A> for FalseType {
    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<A>,
        n: A::SizeType,
        _: *const ::libc::c_void,
    ) -> PointerUnsafe<A::ValueType> {
        unsafe { A::allocate(a, n) }
    }
}

pub trait MaxSizeUnsafe<A: Cpp17AllocatorUnsafe> {
    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn max_size(a: LvalueRefUnsafe<Const<A>>) -> A::SizeType;
}

impl<A: Cpp17AllocatorMaxSizeUnsafe> MaxSizeUnsafe<A> for TrueType {
    unsafe fn max_size(a: LvalueRefUnsafe<Const<A>>) -> A::SizeType {
        unsafe { A::max_size(a) }
    }
}

impl<A: Cpp17AllocatorUnsafe> MaxSizeUnsafe<A> for FalseType
where
    A::SizeType: NumericLimits + Div<Output = A::SizeType> + TryFrom<usize>,
{
    unsafe fn max_size(_: LvalueRefUnsafe<Const<A>>) -> A::SizeType {
        default_max_size::<A::SizeType, A::ValueType>()
    }
}

pub trait SelectOnContainerCopyConstructionUnsafe<A: Cpp17AllocatorUnsafe> {
    /// # Safety
    /// `__return` is storage for an allocator, and `a` refers to a live one.
    unsafe fn select_on_container_copy_construction(__return: *mut A, a: LvalueRefUnsafe<Const<A>>);
}

impl<A: Cpp17AllocatorSelectOnContainerCopyConstructionUnsafe>
    SelectOnContainerCopyConstructionUnsafe<A> for TrueType
{
    unsafe fn select_on_container_copy_construction(
        __return: *mut A,
        a: LvalueRefUnsafe<Const<A>>,
    ) {
        unsafe { A::select_on_container_copy_construction(__return, a) }
    }
}

impl<A: Cpp17AllocatorUnsafe + CopyConstructibleUnsafe> SelectOnContainerCopyConstructionUnsafe<A>
    for FalseType
{
    unsafe fn select_on_container_copy_construction(
        __return: *mut A,
        a: LvalueRefUnsafe<Const<A>>,
    ) {
        unsafe { A::copy_constructor(__return, a) }
    }
}

// numeric_limits<size_type>::max() / sizeof(value_type), with an unsigned
// size_type.
fn default_max_size<S: NumericLimits + Div<Output = S> + TryFrom<usize>, T>() -> S {
    match S::try_from(size_of::<T>().max(1)) {
        Ok(size) => S::max() / size,
        Err(_) => S::min(),
    }
}

// [allocator.traits]
pub trait AllocatorTraits: ByteRepr + Sized {
    type ValueType: ByteRepr;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    fn allocate(a: LvalueRef<Self>, n: Self::SizeType) -> Pointer<Self::ValueType>;

    fn allocate_hint(
        a: LvalueRef<Self>,
        n: Self::SizeType,
        hint: AnyPtr,
    ) -> Pointer<Self::ValueType>;

    fn allocate_at_least(
        a: LvalueRef<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<Pointer<Self::ValueType>, Self::SizeType>;

    fn deallocate(a: LvalueRef<Self>, p: Pointer<Self::ValueType>, n: Self::SizeType);

    fn construct<C: Constructor<Args> + ByteRepr, Args>(
        a: LvalueRef<Self>,
        p: Pointer<C>,
        args: Args,
    );

    fn destroy<C: Destructible + ByteRepr>(a: LvalueRef<Self>, p: Pointer<C>);

    fn max_size(a: LvalueRef<Const<Self>>) -> Self::SizeType;

    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>);
}

impl<A: Cpp17Allocator> AllocatorTraits for A
where
    A::HasAllocateHint: AllocateHint<A>,
    A::HasMaxSize: MaxSize<A>,
    A::HasSelectOnContainerCopyConstruction: SelectOnContainerCopyConstruction<A>,
{
    type ValueType = A::ValueType;
    type SizeType = A::SizeType;
    type DifferenceType = A::DifferenceType;
    type PropagateOnContainerCopyAssignment = A::PropagateOnContainerCopyAssignment;
    type PropagateOnContainerMoveAssignment = A::PropagateOnContainerMoveAssignment;
    type PropagateOnContainerSwap = A::PropagateOnContainerSwap;
    type IsAlwaysEqual = A::IsAlwaysEqual;

    fn allocate(a: LvalueRef<Self>, n: Self::SizeType) -> Pointer<Self::ValueType> {
        <A as Cpp17Allocator>::allocate(a, n)
    }

    fn allocate_hint(
        a: LvalueRef<Self>,
        n: Self::SizeType,
        hint: AnyPtr,
    ) -> Pointer<Self::ValueType> {
        <A::HasAllocateHint as AllocateHint<A>>::allocate_hint(a, n, hint)
    }

    fn allocate_at_least(
        a: LvalueRef<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<Pointer<Self::ValueType>, Self::SizeType> {
        AllocationResult {
            ptr: <A as Cpp17Allocator>::allocate(a, n),
            count: n,
        }
    }

    fn deallocate(a: LvalueRef<Self>, p: Pointer<Self::ValueType>, n: Self::SizeType) {
        <A as Cpp17Allocator>::deallocate(a, p, n)
    }

    fn construct<C: Constructor<Args> + ByteRepr, Args>(
        _: LvalueRef<Self>,
        p: Pointer<C>,
        args: Args,
    ) {
        C::constructor(p.as_pointer(), args)
    }

    fn destroy<C: Destructible + ByteRepr>(_: LvalueRef<Self>, p: Pointer<C>) {
        C::destroy(LvalueRef::bind(p.as_pointer()))
    }

    fn max_size(a: LvalueRef<Const<Self>>) -> Self::SizeType {
        <A::HasMaxSize as MaxSize<A>>::max_size(a)
    }

    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        <A::HasSelectOnContainerCopyConstruction as SelectOnContainerCopyConstruction<A>>::select_on_container_copy_construction(__return, a)
    }
}

pub trait AllocatorTraitsUnsafe: Sized {
    type ValueType: ZeroInitializationUnsafe;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> PointerUnsafe<Self::ValueType>;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        hint: *const ::libc::c_void,
    ) -> PointerUnsafe<Self::ValueType>;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate_at_least(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<PointerUnsafe<Self::ValueType>, Self::SizeType>;

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `a`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(
        a: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<Self::ValueType>,
        n: Self::SizeType,
    );

    /// # Safety
    /// `p` is storage for a `C`, and `args` refer to live objects.
    unsafe fn construct<C: ConstructorUnsafe<Args> + ZeroInitializationUnsafe, Args>(
        a: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<C>,
        args: Args,
    );

    /// # Safety
    /// `p` must point to a live `C`.
    unsafe fn destroy<C: DestructibleUnsafe + ZeroInitializationUnsafe>(
        a: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<C>,
    );

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn max_size(a: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType;

    /// # Safety
    /// `__return` is storage for an allocator, and `a` refers to a live one.
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRefUnsafe<Const<Self>>,
    );
}

impl<A: Cpp17AllocatorUnsafe> AllocatorTraitsUnsafe for A
where
    A::HasAllocateHint: AllocateHintUnsafe<A>,
    A::HasMaxSize: MaxSizeUnsafe<A>,
    A::HasSelectOnContainerCopyConstruction: SelectOnContainerCopyConstructionUnsafe<A>,
{
    type ValueType = A::ValueType;
    type SizeType = A::SizeType;
    type DifferenceType = A::DifferenceType;
    type PropagateOnContainerCopyAssignment = A::PropagateOnContainerCopyAssignment;
    type PropagateOnContainerMoveAssignment = A::PropagateOnContainerMoveAssignment;
    type PropagateOnContainerSwap = A::PropagateOnContainerSwap;
    type IsAlwaysEqual = A::IsAlwaysEqual;

    unsafe fn allocate(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> PointerUnsafe<Self::ValueType> {
        unsafe { <A as Cpp17AllocatorUnsafe>::allocate(a, n) }
    }

    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        hint: *const ::libc::c_void,
    ) -> PointerUnsafe<Self::ValueType> {
        unsafe { <A::HasAllocateHint as AllocateHintUnsafe<A>>::allocate_hint(a, n, hint) }
    }

    unsafe fn allocate_at_least(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<PointerUnsafe<Self::ValueType>, Self::SizeType> {
        AllocationResult {
            ptr: unsafe { <A as Cpp17AllocatorUnsafe>::allocate(a, n) },
            count: n,
        }
    }

    unsafe fn deallocate(
        a: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<Self::ValueType>,
        n: Self::SizeType,
    ) {
        unsafe { <A as Cpp17AllocatorUnsafe>::deallocate(a, p, n) }
    }

    unsafe fn construct<C: ConstructorUnsafe<Args> + ZeroInitializationUnsafe, Args>(
        _: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<C>,
        args: Args,
    ) {
        unsafe { C::constructor(p.as_ptr(), args) }
    }

    unsafe fn destroy<C: DestructibleUnsafe + ZeroInitializationUnsafe>(
        _: LvalueRefUnsafe<Self>,
        p: PointerUnsafe<C>,
    ) {
        unsafe { C::destroy(LvalueRefUnsafe::bind(p.as_ptr())) }
    }

    unsafe fn max_size(a: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType {
        unsafe { <A::HasMaxSize as MaxSizeUnsafe<A>>::max_size(a) }
    }

    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe {
            <A::HasSelectOnContainerCopyConstruction as SelectOnContainerCopyConstructionUnsafe<
                A,
            >>::select_on_container_copy_construction(__return, a)
        }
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
        A::copy_assign(LvalueRef::bind(this.as_pointer()), src);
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
        A::move_assign(LvalueRef::bind(this.as_pointer()), src);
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
        unsafe { A::copy_assign(LvalueRefUnsafe::bind(this.as_ptr()), src) };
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
        unsafe { A::move_assign(LvalueRefUnsafe::bind(this.as_ptr()), src) };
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
