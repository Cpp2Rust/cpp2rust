// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::ops::Div;

use crate::{
    AnyPtr, BoolConstant, ByteRepr, Const, Constructor, ConstructorUnsafe, CopyAssignable,
    CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe, Cpp17EqualityComparable,
    Cpp17EqualityComparableUnsafe, Destructible, DestructibleUnsafe, FalseType, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, NumericLimits, Ptr, RvalueRef,
    RvalueRefUnsafe, Swappable, SwappableUnsafe, TrueType, ZeroInitializationUnsafe,
};

// [allocator.requirements.general]: an allocator class. The member types are
// those of allocator_traits<A>, and the optional member functions default to
// what allocator_traits<A> does without them.
pub trait Cpp17Allocator: CopyConstructible {
    type ValueType: ByteRepr;
    type SizeType: Copy + NumericLimits + Div<Output = Self::SizeType> + TryFrom<usize>;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    fn allocate(this: LvalueRef<Self>, n: Self::SizeType) -> Ptr<Self::ValueType>;

    fn deallocate(this: LvalueRef<Self>, p: Ptr<Self::ValueType>, n: Self::SizeType);

    fn allocate_hint(
        this: LvalueRef<Self>,
        n: Self::SizeType,
        _hint: AnyPtr,
    ) -> Ptr<Self::ValueType> {
        Self::allocate(this, n)
    }

    fn max_size(_this: LvalueRef<Const<Self>>) -> Self::SizeType {
        default_max_size::<Self::SizeType, Self::ValueType>()
    }

    fn select_on_container_copy_construction(__return: Ptr<Self>, this: LvalueRef<Const<Self>>) {
        Self::copy_constructor(__return, this)
    }
}

pub trait Cpp17AllocatorUnsafe: CopyConstructibleUnsafe {
    type ValueType: ZeroInitializationUnsafe;
    type SizeType: Copy + NumericLimits + Div<Output = Self::SizeType> + TryFrom<usize>;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate(this: LvalueRefUnsafe<Self>, n: Self::SizeType) -> *mut Self::ValueType;

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `this`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(this: LvalueRefUnsafe<Self>, p: *mut Self::ValueType, n: Self::SizeType);

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate_hint(
        this: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        _hint: *const ::libc::c_void,
    ) -> *mut Self::ValueType {
        unsafe { Self::allocate(this, n) }
    }

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn max_size(_this: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType {
        default_max_size::<Self::SizeType, Self::ValueType>()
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

// Whether an allocator class declares a member construct(p, args...) for C and
// Args, or a member destroy(p) for C.
pub trait HasConstruct<C, Args> {
    type Type: BoolConstant;
}

pub trait HasDestroy<C> {
    type Type: BoolConstant;
}

// a.construct(c, args)
pub trait Cpp17AllocatorConstruct<C: ByteRepr, Args>: ByteRepr + Sized {
    fn construct(this: LvalueRef<Self>, p: Ptr<C>, args: Args);
}

// a.destroy(c)
pub trait Cpp17AllocatorDestroy<C: ByteRepr>: ByteRepr + Sized {
    fn destroy(this: LvalueRef<Self>, p: Ptr<C>);
}

pub trait Cpp17AllocatorConstructUnsafe<C, Args>: Sized {
    /// # Safety
    /// `this` refers to a live allocator, `p` is storage for a `C`, and `args` refer to live
    /// objects.
    unsafe fn construct(this: LvalueRefUnsafe<Self>, p: *mut C, args: Args);
}

pub trait Cpp17AllocatorDestroyUnsafe<C>: Sized {
    /// # Safety
    /// `this` refers to a live allocator, and `p` points to a live `C`.
    unsafe fn destroy(this: LvalueRefUnsafe<Self>, p: *mut C);
}

// [allocator.traits.members]/6-7: the member of the allocator class if it
// declares it, and the constructor or destructor of C otherwise.
pub trait ConstructWith<A: ByteRepr, C: ByteRepr, Args> {
    fn construct(a: LvalueRef<A>, p: Ptr<C>, args: Args);
}

impl<A: Cpp17AllocatorConstruct<C, Args>, C: ByteRepr, Args> ConstructWith<A, C, Args>
    for TrueType
{
    fn construct(a: LvalueRef<A>, p: Ptr<C>, args: Args) {
        A::construct(a, p, args)
    }
}

impl<A: ByteRepr, C: Constructor<Args> + ByteRepr, Args> ConstructWith<A, C, Args> for FalseType {
    fn construct(_: LvalueRef<A>, p: Ptr<C>, args: Args) {
        C::constructor(p, args)
    }
}

pub trait DestroyWith<A: ByteRepr, C: ByteRepr> {
    fn destroy(a: LvalueRef<A>, p: Ptr<C>);
}

impl<A: Cpp17AllocatorDestroy<C>, C: ByteRepr> DestroyWith<A, C> for TrueType {
    fn destroy(a: LvalueRef<A>, p: Ptr<C>) {
        A::destroy(a, p)
    }
}

impl<A: ByteRepr, C: Destructible + ByteRepr> DestroyWith<A, C> for FalseType {
    fn destroy(_: LvalueRef<A>, p: Ptr<C>) {
        C::destroy(LvalueRef::bind(p))
    }
}

pub trait ConstructWithUnsafe<A, C, Args> {
    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for a `C`, and `args` refer to live
    /// objects.
    unsafe fn construct(a: LvalueRefUnsafe<A>, p: *mut C, args: Args);
}

impl<A: Cpp17AllocatorConstructUnsafe<C, Args>, C, Args> ConstructWithUnsafe<A, C, Args>
    for TrueType
{
    unsafe fn construct(a: LvalueRefUnsafe<A>, p: *mut C, args: Args) {
        unsafe { A::construct(a, p, args) }
    }
}

impl<A, C: ConstructorUnsafe<Args>, Args> ConstructWithUnsafe<A, C, Args> for FalseType {
    unsafe fn construct(_: LvalueRefUnsafe<A>, p: *mut C, args: Args) {
        unsafe { C::constructor(p, args) }
    }
}

pub trait DestroyWithUnsafe<A, C> {
    /// # Safety
    /// `a` refers to a live allocator, and `p` points to a live `C`.
    unsafe fn destroy(a: LvalueRefUnsafe<A>, p: *mut C);
}

impl<A: Cpp17AllocatorDestroyUnsafe<C>, C> DestroyWithUnsafe<A, C> for TrueType {
    unsafe fn destroy(a: LvalueRefUnsafe<A>, p: *mut C) {
        unsafe { A::destroy(a, p) }
    }
}

impl<A, C: DestructibleUnsafe> DestroyWithUnsafe<A, C> for FalseType {
    unsafe fn destroy(_: LvalueRefUnsafe<A>, p: *mut C) {
        unsafe { C::destroy(LvalueRefUnsafe::bind(p)) }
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

    fn allocate(a: LvalueRef<Self>, n: Self::SizeType) -> Ptr<Self::ValueType>;

    fn allocate_hint(a: LvalueRef<Self>, n: Self::SizeType, hint: AnyPtr) -> Ptr<Self::ValueType>;

    fn allocate_at_least(
        a: LvalueRef<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<Ptr<Self::ValueType>, Self::SizeType>;

    fn deallocate(a: LvalueRef<Self>, p: Ptr<Self::ValueType>, n: Self::SizeType);

    fn construct<C: ByteRepr, Args>(a: LvalueRef<Self>, p: Ptr<C>, args: Args)
    where
        Self: HasConstruct<C, Args>,
        <Self as HasConstruct<C, Args>>::Type: ConstructWith<Self, C, Args>;

    fn destroy<C: ByteRepr>(a: LvalueRef<Self>, p: Ptr<C>)
    where
        Self: HasDestroy<C>,
        <Self as HasDestroy<C>>::Type: DestroyWith<Self, C>;

    fn max_size(a: LvalueRef<Const<Self>>) -> Self::SizeType;

    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>);
}

impl<A: Cpp17Allocator> AllocatorTraits for A {
    type ValueType = A::ValueType;
    type SizeType = A::SizeType;
    type DifferenceType = A::DifferenceType;
    type PropagateOnContainerCopyAssignment = A::PropagateOnContainerCopyAssignment;
    type PropagateOnContainerMoveAssignment = A::PropagateOnContainerMoveAssignment;
    type PropagateOnContainerSwap = A::PropagateOnContainerSwap;
    type IsAlwaysEqual = A::IsAlwaysEqual;

    fn allocate(a: LvalueRef<Self>, n: Self::SizeType) -> Ptr<Self::ValueType> {
        <A as Cpp17Allocator>::allocate(a, n)
    }

    fn allocate_hint(a: LvalueRef<Self>, n: Self::SizeType, hint: AnyPtr) -> Ptr<Self::ValueType> {
        <A as Cpp17Allocator>::allocate_hint(a, n, hint)
    }

    fn allocate_at_least(
        a: LvalueRef<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<Ptr<Self::ValueType>, Self::SizeType> {
        AllocationResult {
            ptr: <A as Cpp17Allocator>::allocate(a, n),
            count: n,
        }
    }

    fn deallocate(a: LvalueRef<Self>, p: Ptr<Self::ValueType>, n: Self::SizeType) {
        <A as Cpp17Allocator>::deallocate(a, p, n)
    }

    fn construct<C: ByteRepr, Args>(a: LvalueRef<Self>, p: Ptr<C>, args: Args)
    where
        Self: HasConstruct<C, Args>,
        <Self as HasConstruct<C, Args>>::Type: ConstructWith<Self, C, Args>,
    {
        <<Self as HasConstruct<C, Args>>::Type as ConstructWith<Self, C, Args>>::construct(
            a, p, args,
        )
    }

    fn destroy<C: ByteRepr>(a: LvalueRef<Self>, p: Ptr<C>)
    where
        Self: HasDestroy<C>,
        <Self as HasDestroy<C>>::Type: DestroyWith<Self, C>,
    {
        <<Self as HasDestroy<C>>::Type as DestroyWith<Self, C>>::destroy(a, p)
    }

    fn max_size(a: LvalueRef<Const<Self>>) -> Self::SizeType {
        <A as Cpp17Allocator>::max_size(a)
    }

    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        <A as Cpp17Allocator>::select_on_container_copy_construction(__return, a)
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
    unsafe fn allocate(a: LvalueRefUnsafe<Self>, n: Self::SizeType) -> *mut Self::ValueType;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        hint: *const ::libc::c_void,
    ) -> *mut Self::ValueType;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate_at_least(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<*mut Self::ValueType, Self::SizeType>;

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `a`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(a: LvalueRefUnsafe<Self>, p: *mut Self::ValueType, n: Self::SizeType);

    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for a `C`, and `args` refer to live
    /// objects.
    unsafe fn construct<C, Args>(a: LvalueRefUnsafe<Self>, p: *mut C, args: Args)
    where
        Self: HasConstruct<C, Args>,
        <Self as HasConstruct<C, Args>>::Type: ConstructWithUnsafe<Self, C, Args>;

    /// # Safety
    /// `a` refers to a live allocator, and `p` points to a live `C`.
    unsafe fn destroy<C>(a: LvalueRefUnsafe<Self>, p: *mut C)
    where
        Self: HasDestroy<C>,
        <Self as HasDestroy<C>>::Type: DestroyWithUnsafe<Self, C>;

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

impl<A: Cpp17AllocatorUnsafe> AllocatorTraitsUnsafe for A {
    type ValueType = A::ValueType;
    type SizeType = A::SizeType;
    type DifferenceType = A::DifferenceType;
    type PropagateOnContainerCopyAssignment = A::PropagateOnContainerCopyAssignment;
    type PropagateOnContainerMoveAssignment = A::PropagateOnContainerMoveAssignment;
    type PropagateOnContainerSwap = A::PropagateOnContainerSwap;
    type IsAlwaysEqual = A::IsAlwaysEqual;

    unsafe fn allocate(a: LvalueRefUnsafe<Self>, n: Self::SizeType) -> *mut Self::ValueType {
        unsafe { <A as Cpp17AllocatorUnsafe>::allocate(a, n) }
    }

    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        hint: *const ::libc::c_void,
    ) -> *mut Self::ValueType {
        unsafe { <A as Cpp17AllocatorUnsafe>::allocate_hint(a, n, hint) }
    }

    unsafe fn allocate_at_least(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<*mut Self::ValueType, Self::SizeType> {
        AllocationResult {
            ptr: unsafe { <A as Cpp17AllocatorUnsafe>::allocate(a, n) },
            count: n,
        }
    }

    unsafe fn deallocate(a: LvalueRefUnsafe<Self>, p: *mut Self::ValueType, n: Self::SizeType) {
        unsafe { <A as Cpp17AllocatorUnsafe>::deallocate(a, p, n) }
    }

    unsafe fn construct<C, Args>(a: LvalueRefUnsafe<Self>, p: *mut C, args: Args)
    where
        Self: HasConstruct<C, Args>,
        <Self as HasConstruct<C, Args>>::Type: ConstructWithUnsafe<Self, C, Args>,
    {
        unsafe {
            <<Self as HasConstruct<C, Args>>::Type as ConstructWithUnsafe<Self, C, Args>>::construct(
                a, p, args,
            )
        }
    }

    unsafe fn destroy<C>(a: LvalueRefUnsafe<Self>, p: *mut C)
    where
        Self: HasDestroy<C>,
        <Self as HasDestroy<C>>::Type: DestroyWithUnsafe<Self, C>,
    {
        unsafe { <<Self as HasDestroy<C>>::Type as DestroyWithUnsafe<Self, C>>::destroy(a, p) }
    }

    unsafe fn max_size(a: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType {
        unsafe { <A as Cpp17AllocatorUnsafe>::max_size(a) }
    }

    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { <A as Cpp17AllocatorUnsafe>::select_on_container_copy_construction(__return, a) }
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
