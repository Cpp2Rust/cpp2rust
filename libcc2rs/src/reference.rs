// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::fmt;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::capture::{
    Destructible, DestructibleUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe,
};
use crate::constructor::{
    CopyAssignable, CopyAssignableUnsafe, MoveAssignable, MoveAssignableUnsafe, Swappable,
    SwappableUnsafe, TriviallyCopyable,
};
use crate::conversion::{Constructor, ConstructorUnsafe};
use crate::object::ObjectAccess;
use crate::rc::{AsPointer, Ptr, Value};
use crate::reinterpret::ByteRepr;

pub struct Const<T>(PhantomData<T>);

pub struct Volatile<T>(PhantomData<T>);

// A pointer that the object can't be modified through, which a reference to
// const gives.
// TODO: replace with Ptr<Const<T>>, once generated code spells `const T *` so.
pub struct ConstPtr<T>(Ptr<T>);

impl<T> Clone for ConstPtr<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> From<Ptr<T>> for ConstPtr<T> {
    #[inline]
    fn from(ptr: Ptr<T>) -> Self {
        Self(ptr)
    }
}

impl<T: ByteRepr> ConstPtr<T> {
    #[inline]
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.0.with(f)
    }

    #[inline]
    pub fn read(&self) -> T
    where
        T: TriviallyCopyable,
    {
        self.0.read()
    }

    #[inline]
    pub fn offset(&self, offset: impl TryInto<isize>) -> Self {
        Self(self.0.offset(offset))
    }

    // [expr.const.cast]
    #[inline]
    pub fn const_cast(self) -> Ptr<T> {
        self.0
    }
}

impl<T: ByteRepr> ConstPtr<Vec<T>> {
    #[inline]
    pub fn decay(&self) -> ConstPtr<T> {
        ConstPtr(self.0.decay())
    }
}

impl<T: ByteRepr> ConstPtr<Box<[T]>> {
    #[inline]
    pub fn decay(&self) -> ConstPtr<T> {
        ConstPtr(self.0.decay())
    }
}

impl<T: ByteRepr> PartialEq<Ptr<T>> for ConstPtr<T> {
    #[inline]
    fn eq(&self, other: &Ptr<T>) -> bool {
        self.0 == *other
    }
}

pub trait Cv {
    type Object: ByteRepr;
    // What a reference to the type gives: a pointer that preserves constness.
    type Pointer: Clone + From<Ptr<Self::Object>>;

    fn into_object_pointer(ptr: Self::Pointer) -> Ptr<Self::Object>;
}

impl<T: ByteRepr> Cv for T {
    type Object = T;
    type Pointer = Ptr<T>;

    #[inline]
    fn into_object_pointer(ptr: Ptr<T>) -> Ptr<T> {
        ptr
    }
}

impl<T: Cv> Cv for Const<T> {
    type Object = T::Object;
    type Pointer = ConstPtr<T::Object>;

    #[inline]
    fn into_object_pointer(ptr: ConstPtr<T::Object>) -> Ptr<T::Object> {
        ptr.0
    }
}

impl<T: Cv> Cv for Volatile<T> {
    type Object = T::Object;
    type Pointer = T::Pointer;

    #[inline]
    fn into_object_pointer(ptr: T::Pointer) -> Ptr<T::Object> {
        T::into_object_pointer(ptr)
    }
}

macro_rules! reference {
    ($name:ident) => {
        pub struct $name<T: Cv>(Ptr<T::Object>);

        impl<T: Cv> $name<T> {
            #[inline]
            pub fn bind<P: Into<T::Pointer>>(ptr: P) -> Self {
                Self(T::into_object_pointer(ptr.into()))
            }

            #[inline]
            pub fn as_pointer(&self) -> T::Pointer {
                self.0.clone().into()
            }

            // The pointer that generated code uses for a reference to const,
            // since it doesn't tell `const T *` from `T *`.
            #[inline]
            pub fn const_cast(&self) -> Ptr<T::Object> {
                self.0.clone()
            }
        }

        // TODO: remove, with the copy of a pair by Clone (constructor.rs).
        impl<T: Cv> Clone for $name<T> {
            #[inline]
            fn clone(&self) -> Self {
                Self(self.0.clone())
            }
        }

        impl<T: Cv> fmt::Debug for $name<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl<T: Cv> crate::ZeroInitialization for $name<T> {
            #[inline]
            fn zero_init() -> Self {
                Self(Ptr::null())
            }
        }

        impl<T: Cv + 'static> ByteRepr for $name<T>
        where
            T::Object: ByteRepr,
        {
            #[inline]
            fn byte_size() -> usize {
                std::mem::size_of::<usize>()
            }
            fn to_bytes(&self, buf: &mut [u8]) {
                self.0.to_bytes(buf)
            }
            fn from_bytes(buf: &[u8]) -> Self {
                Self(Ptr::from_bytes(buf))
            }
        }

        impl<T: Cv + 'static> Constructor<(RvalueRef<Self>,)> for $name<T>
        where
            T::Object: ByteRepr,
        {
            fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
                this.write(src.as_pointer().with(Self::clone));
            }
        }

        impl<T: Cv + 'static> Constructor<(LvalueRef<Const<Self>>,)> for $name<T>
        where
            T::Object: ByteRepr,
        {
            fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
                this.write(src.as_pointer().with(Self::clone));
            }
        }

        impl<T: Cv + 'static> Destructible for $name<T>
        where
            T::Object: ByteRepr,
        {
            fn destroy(_this: LvalueRef<Self>) {}
        }

        impl<T: Cv + 'static> TriviallyDestructible for $name<T> where T::Object: ByteRepr {}

        impl<T: Swappable + ByteRepr> Swappable for $name<T> {
            fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
                T::swap(
                    LvalueRef::bind(this.as_pointer().with(|r| r.0.clone())),
                    LvalueRef::bind(other.as_pointer().with(|r| r.0.clone())),
                );
            }
        }

        impl<T: Cv + 'static> crate::Cpp17EqualityComparable for $name<T>
        where
            T::Object: crate::Cpp17EqualityComparable + ByteRepr,
        {
            type EqualResult = <T::Object as crate::Cpp17EqualityComparable>::EqualResult;

            fn equal(
                __return: Ptr<Self::EqualResult>,
                a: LvalueRef<Const<Self>>,
                b: LvalueRef<Const<Self>>,
            ) {
                <T::Object as crate::Cpp17EqualityComparable>::equal(
                    __return,
                    LvalueRef::bind(a.as_pointer().with(|r| r.0.clone())),
                    LvalueRef::bind(b.as_pointer().with(|r| r.0.clone())),
                );
            }

            fn is_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
                <T::Object as crate::Cpp17EqualityComparable>::is_equal(
                    LvalueRef::bind(a.as_pointer().with(|r| r.0.clone())),
                    LvalueRef::bind(b.as_pointer().with(|r| r.0.clone())),
                )
            }
        }

        impl<T: Cv + 'static> crate::NotEqualComparable for $name<T>
        where
            T::Object: crate::NotEqualComparable + ByteRepr,
        {
            type NotEqualResult = <T::Object as crate::NotEqualComparable>::NotEqualResult;

            fn not_equal(
                __return: Ptr<Self::NotEqualResult>,
                a: LvalueRef<Const<Self>>,
                b: LvalueRef<Const<Self>>,
            ) {
                <T::Object as crate::NotEqualComparable>::not_equal(
                    __return,
                    LvalueRef::bind(a.as_pointer().with(|r| r.0.clone())),
                    LvalueRef::bind(b.as_pointer().with(|r| r.0.clone())),
                );
            }

            fn is_not_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
                <T::Object as crate::NotEqualComparable>::is_not_equal(
                    LvalueRef::bind(a.as_pointer().with(|r| r.0.clone())),
                    LvalueRef::bind(b.as_pointer().with(|r| r.0.clone())),
                )
            }
        }

        impl<T: Cv + 'static> crate::LessThanComparable for $name<T>
        where
            T::Object: crate::LessThanComparable + ByteRepr,
        {
            type Result = <T::Object as crate::LessThanComparable>::Result;

            fn less(
                __return: Ptr<Self::Result>,
                a: LvalueRef<Const<Self>>,
                b: LvalueRef<Const<Self>>,
            ) {
                <T::Object as crate::LessThanComparable>::less(
                    __return,
                    LvalueRef::bind(a.as_pointer().with(|r| r.0.clone())),
                    LvalueRef::bind(b.as_pointer().with(|r| r.0.clone())),
                );
            }

            fn is_less(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
                <T::Object as crate::LessThanComparable>::is_less(
                    LvalueRef::bind(a.as_pointer().with(|r| r.0.clone())),
                    LvalueRef::bind(b.as_pointer().with(|r| r.0.clone())),
                )
            }
        }
    };
}

reference!(LvalueRef);
reference!(RvalueRef);

impl<T: ByteRepr> ObjectAccess<T> for LvalueRef<T> {
    #[inline]
    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.0.with(f)
    }

    #[inline]
    fn with_mut<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R {
        self.0.with_mut(f)
    }
}

// [dcl.init.ref]: binding a reference to the object that a pointer points to
// or that a reference refers to. A const object binds only to a reference to
// const.
pub trait ConstReferenceBinding: Sized {
    type LvalueConst;
    type RvalueConst;

    fn bind_lvalue_const(self) -> Self::LvalueConst;

    fn bind_rvalue_const(self) -> Self::RvalueConst;
}

pub trait ReferenceBinding: Sized {
    type Lvalue;
    type Rvalue;

    fn bind_lvalue(self) -> Self::Lvalue;

    fn bind_rvalue(self) -> Self::Rvalue;
}

impl<T: ByteRepr> ConstReferenceBinding for Ptr<T> {
    type LvalueConst = LvalueRef<Const<T>>;
    type RvalueConst = RvalueRef<Const<T>>;

    #[inline]
    fn bind_lvalue_const(self) -> LvalueRef<Const<T>> {
        LvalueRef::bind(self)
    }

    #[inline]
    fn bind_rvalue_const(self) -> RvalueRef<Const<T>> {
        RvalueRef::bind(self)
    }
}

impl<T: ByteRepr> ReferenceBinding for Ptr<T> {
    type Lvalue = LvalueRef<T>;
    type Rvalue = RvalueRef<T>;

    #[inline]
    fn bind_lvalue(self) -> LvalueRef<T> {
        LvalueRef::bind(self)
    }

    #[inline]
    fn bind_rvalue(self) -> RvalueRef<T> {
        RvalueRef::bind(self)
    }
}

impl<T: CopyAssignable + ByteRepr> CopyAssignable for LvalueRef<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        T::copy_assign(
            LvalueRef::bind(this.as_pointer().with(|r| r.0.clone())),
            LvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this
    }
}

impl<T: CopyAssignable + ByteRepr> MoveAssignable for LvalueRef<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        T::copy_assign(
            LvalueRef::bind(this.as_pointer().with(|r| r.0.clone())),
            LvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this
    }
}

impl<T: CopyAssignable + ByteRepr> CopyAssignable for RvalueRef<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        T::copy_assign(
            LvalueRef::bind(this.as_pointer().with(|r| r.0.clone())),
            LvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this
    }
}

impl<T: CopyAssignable + ByteRepr> MoveAssignable for RvalueRef<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        T::move_assign(
            LvalueRef::bind(this.as_pointer().with(|r| r.0.clone())),
            RvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this
    }
}

// The pointers that a reference to T binds to the object of: one to const binds
// only a reference to const.
pub trait BindsUnsafe<T> {
    fn into_const_ptr(self) -> *const std::ffi::c_void;
}

macro_rules! binds_pointer_unsafe {
    ($($object:ty: $($pointer:ty),*;)*) => {$($(
        impl<T> BindsUnsafe<$object> for $pointer {
            #[inline]
            fn into_const_ptr(self) -> *const std::ffi::c_void {
                (self as *const T).cast()
            }
        }
    )*)*};
}

binds_pointer_unsafe!(
    T: *mut T, &mut T;
    Const<T>: *mut T, &mut T, *const T, &T;
    Volatile<T>: *mut T, &mut T;
    Const<Volatile<T>>: *mut T, &mut T, *const T, &T;
);

macro_rules! reference_unsafe {
    ($name:ident) => {
        pub struct $name<T>(*mut std::ffi::c_void, PhantomData<T>);

        impl<T> $name<T> {
            #[inline]
            pub fn bind<P: BindsUnsafe<T>>(ptr: P) -> Self {
                Self(ptr.into_const_ptr().cast_mut(), PhantomData)
            }

            #[inline]
            pub fn as_ptr(&self) -> *mut T {
                self.0.cast()
            }
        }

        impl<T> $name<Const<T>> {
            #[inline]
            pub fn as_const_ptr(&self) -> *const T {
                self.0.cast()
            }
        }

        impl<T> Clone for $name<T> {
            #[inline]
            fn clone(&self) -> Self {
                *self
            }
        }

        impl<T> Copy for $name<T> {}

        impl<T> Default for $name<T> {
            #[inline]
            fn default() -> Self {
                Self(std::ptr::null_mut(), PhantomData)
            }
        }

        impl<T> crate::ZeroInitializationUnsafe for $name<T> {
            #[inline]
            unsafe fn zero_init() -> Self {
                Self(std::ptr::null_mut(), PhantomData)
            }
        }

        impl<T: 'static> ByteRepr for $name<T> {}

        impl<T> fmt::Debug for $name<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for $name<T> {
            unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
                let src = src.as_ptr();
                unsafe { std::ptr::write(this, *src) }
            }
        }

        impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for $name<T> {
            unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
                let src = src.as_const_ptr();
                unsafe { std::ptr::write(this, *src) }
            }
        }

        impl<T> DestructibleUnsafe for $name<T> {
            unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
        }

        impl<T> TriviallyDestructibleUnsafe for $name<T> {}

        impl<T: SwappableUnsafe> SwappableUnsafe for $name<T> {
            unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
                unsafe {
                    T::swap(
                        LvalueRefUnsafe::bind((*this.as_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*other.as_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }
        }

        impl<T: crate::Cpp17EqualityComparableUnsafe> crate::Cpp17EqualityComparableUnsafe
            for $name<T>
        {
            type EqualResult = T::EqualResult;

            unsafe fn equal(
                __return: *mut Self::EqualResult,
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    T::equal(
                        __return,
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }

            unsafe fn is_equal(
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe {
                    T::is_equal(
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }
        }

        impl<T: crate::NotEqualComparableUnsafe> crate::NotEqualComparableUnsafe for $name<T> {
            type NotEqualResult = T::NotEqualResult;

            unsafe fn not_equal(
                __return: *mut Self::NotEqualResult,
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    T::not_equal(
                        __return,
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }

            unsafe fn is_not_equal(
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe {
                    T::is_not_equal(
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }
        }

        impl<T: crate::Cpp17EqualityComparableUnsafe> crate::Cpp17EqualityComparableUnsafe
            for $name<Const<T>>
        {
            type EqualResult = T::EqualResult;

            unsafe fn equal(
                __return: *mut Self::EqualResult,
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    T::equal(
                        __return,
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }

            unsafe fn is_equal(
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe {
                    T::is_equal(
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }
        }

        impl<T: crate::NotEqualComparableUnsafe> crate::NotEqualComparableUnsafe
            for $name<Const<T>>
        {
            type NotEqualResult = T::NotEqualResult;

            unsafe fn not_equal(
                __return: *mut Self::NotEqualResult,
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    T::not_equal(
                        __return,
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }

            unsafe fn is_not_equal(
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe {
                    T::is_not_equal(
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }
        }

        impl<T: crate::LessThanComparableUnsafe> crate::LessThanComparableUnsafe for $name<T> {
            type Result = T::Result;

            unsafe fn less(
                __return: *mut Self::Result,
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    T::less(
                        __return,
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }

            unsafe fn is_less(
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe {
                    T::is_less(
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }
        }

        impl<T: crate::LessThanComparableUnsafe> crate::LessThanComparableUnsafe
            for $name<Const<T>>
        {
            type Result = T::Result;

            unsafe fn less(
                __return: *mut Self::Result,
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) {
                unsafe {
                    T::less(
                        __return,
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }

            unsafe fn is_less(
                a: LvalueRefUnsafe<Const<Self>>,
                b: LvalueRefUnsafe<Const<Self>>,
            ) -> bool {
                unsafe {
                    T::is_less(
                        LvalueRefUnsafe::bind((*a.as_const_ptr()).as_ptr().cast::<T>()),
                        LvalueRefUnsafe::bind((*b.as_const_ptr()).as_ptr().cast::<T>()),
                    )
                }
            }
        }
    };
}

reference_unsafe!(LvalueRefUnsafe);
reference_unsafe!(RvalueRefUnsafe);

macro_rules! reference_binding_unsafe {
    ($($pointer:ty => $mut_pointer:ty),* $(,)?) => {$(
        impl<T> ConstReferenceBinding for $pointer {
            type LvalueConst = LvalueRefUnsafe<Const<T>>;
            type RvalueConst = RvalueRefUnsafe<Const<T>>;

            #[inline]
            fn bind_lvalue_const(self) -> LvalueRefUnsafe<Const<T>> {
                LvalueRefUnsafe::bind(self as *const T)
            }

            #[inline]
            fn bind_rvalue_const(self) -> RvalueRefUnsafe<Const<T>> {
                RvalueRefUnsafe::bind(self as *const T)
            }
        }

        impl<T> ConstReferenceBinding for $mut_pointer {
            type LvalueConst = LvalueRefUnsafe<Const<T>>;
            type RvalueConst = RvalueRefUnsafe<Const<T>>;

            #[inline]
            fn bind_lvalue_const(self) -> LvalueRefUnsafe<Const<T>> {
                LvalueRefUnsafe::bind(self as *const T)
            }

            #[inline]
            fn bind_rvalue_const(self) -> RvalueRefUnsafe<Const<T>> {
                RvalueRefUnsafe::bind(self as *const T)
            }
        }

        impl<T> ReferenceBinding for $mut_pointer {
            type Lvalue = LvalueRefUnsafe<T>;
            type Rvalue = RvalueRefUnsafe<T>;

            #[inline]
            fn bind_lvalue(self) -> LvalueRefUnsafe<T> {
                LvalueRefUnsafe::bind(self as *mut T)
            }

            #[inline]
            fn bind_rvalue(self) -> RvalueRefUnsafe<T> {
                RvalueRefUnsafe::bind(self as *mut T)
            }
        }
    )*};
}

reference_binding_unsafe!(*const T => *mut T, &T => &mut T);

pub trait CvUnsafe {
    type Object;
}

impl<T: ByteRepr> CvUnsafe for T {
    type Object = T;
}

impl<T: ByteRepr> CvUnsafe for Const<T> {
    type Object = T;
}

impl<T: ByteRepr> CvUnsafe for Volatile<T> {
    type Object = T;
}

impl<T: ByteRepr> CvUnsafe for Const<Volatile<T>> {
    type Object = T;
}

pub struct ParameterObject<T: ByteRepr>(Ptr<T>);

impl<T: ByteRepr> ParameterObject<T> {
    #[inline]
    pub fn bind(ptr: Ptr<T>) -> Self {
        Self(ptr)
    }

    #[inline]
    pub fn as_pointer(&self) -> Ptr<T> {
        self.0.clone()
    }

    // As for a reference to const, for a parameter that is declared const.
    #[inline]
    pub fn const_cast(&self) -> Ptr<T> {
        self.0.clone()
    }
}

impl<T: ByteRepr> crate::ZeroInitialization for ParameterObject<T> {
    #[inline]
    fn zero_init() -> Self {
        Self(Ptr::null())
    }
}

impl<T: ByteRepr + 'static> ByteRepr for ParameterObject<T> {
    #[inline]
    fn byte_size() -> usize {
        std::mem::size_of::<usize>()
    }
    fn to_bytes(&self, buf: &mut [u8]) {
        self.0.to_bytes(buf)
    }
    fn from_bytes(buf: &[u8]) -> Self {
        Self(Ptr::from_bytes(buf))
    }
}

pub trait ParameterObjectBinding: Sized {
    type ParameterObject;

    fn bind_parameter_object(self) -> Self::ParameterObject;
}

impl<T: ByteRepr> ParameterObjectBinding for Ptr<T> {
    type ParameterObject = ParameterObject<T>;

    #[inline]
    fn bind_parameter_object(self) -> ParameterObject<T> {
        ParameterObject::bind(self)
    }
}

pub struct ParameterObjectUnsafe<T>(*mut T);

impl<T> ParameterObjectUnsafe<T> {
    #[inline]
    pub fn bind(ptr: *const T) -> Self {
        Self(ptr.cast_mut())
    }

    #[inline]
    pub fn as_ptr(&self) -> *mut T {
        self.0
    }
}

impl<T> Clone for ParameterObjectUnsafe<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for ParameterObjectUnsafe<T> {}

impl<T> ParameterObjectBinding for *const T {
    type ParameterObject = ParameterObjectUnsafe<T>;

    #[inline]
    fn bind_parameter_object(self) -> ParameterObjectUnsafe<T> {
        ParameterObjectUnsafe::bind(self)
    }
}

impl<T> ParameterObjectBinding for &T {
    type ParameterObject = ParameterObjectUnsafe<T>;

    #[inline]
    fn bind_parameter_object(self) -> ParameterObjectUnsafe<T> {
        ParameterObjectUnsafe::bind(self)
    }
}

impl<T> ParameterObjectBinding for &mut T {
    type ParameterObject = ParameterObjectUnsafe<T>;

    #[inline]
    fn bind_parameter_object(self) -> ParameterObjectUnsafe<T> {
        ParameterObjectUnsafe::bind(self)
    }
}

impl<T> ParameterObjectBinding for *mut T {
    type ParameterObject = ParameterObjectUnsafe<T>;

    #[inline]
    fn bind_parameter_object(self) -> ParameterObjectUnsafe<T> {
        ParameterObjectUnsafe::bind(self)
    }
}

impl<T: CopyAssignableUnsafe> CopyAssignableUnsafe for LvalueRefUnsafe<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        unsafe {
            T::copy_assign(
                LvalueRefUnsafe::bind((*this.as_ptr()).as_ptr().cast::<T>()),
                LvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        this
    }
}

impl<T: CopyAssignableUnsafe> MoveAssignableUnsafe for LvalueRefUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe {
            T::copy_assign(
                LvalueRefUnsafe::bind((*this.as_ptr()).as_ptr().cast::<T>()),
                LvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        this
    }
}

impl<T: CopyAssignableUnsafe> CopyAssignableUnsafe for RvalueRefUnsafe<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        unsafe {
            T::copy_assign(
                LvalueRefUnsafe::bind((*this.as_ptr()).as_ptr().cast::<T>()),
                LvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        this
    }
}

impl<T: CopyAssignableUnsafe> MoveAssignableUnsafe for RvalueRefUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe {
            T::move_assign(
                LvalueRefUnsafe::bind((*this.as_ptr()).as_ptr().cast::<T>()),
                RvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        this
    }
}

macro_rules! binds {
    ($(<$param:ident $(: $bound:path)?> $from:ty => $to:ty),* $(,)?) => {$(
        impl<$param $(: $bound)?> From<$from> for $to {
            #[inline]
            fn from(r: $from) -> Self {
                Self(r.0)
            }
        }
    )*};
}

macro_rules! binds_unsafe {
    ($(<$param:ident> $from:ty => $to:ty),* $(,)?) => {$(
        impl<$param> From<$from> for $to {
            #[inline]
            fn from(r: $from) -> Self {
                Self(r.0, PhantomData)
            }
        }
    )*};
}

binds!(
    <T: ByteRepr> LvalueRef<T> => LvalueRef<Const<T>>,
    <T: ByteRepr> LvalueRef<T> => LvalueRef<Volatile<T>>,
    <T: ByteRepr> LvalueRef<T> => LvalueRef<Const<Volatile<T>>>,
    <T: ByteRepr> LvalueRef<Const<T>> => LvalueRef<Const<Volatile<T>>>,
    <T: ByteRepr> LvalueRef<Volatile<T>> => LvalueRef<Const<Volatile<T>>>,
    <T: ByteRepr> RvalueRef<T> => LvalueRef<Const<T>>,
    <T: ByteRepr> RvalueRef<Const<T>> => LvalueRef<Const<T>>,
    <T: ByteRepr> RvalueRef<T> => RvalueRef<Const<T>>,
    <T: ByteRepr> RvalueRef<T> => RvalueRef<Volatile<T>>,
    <T: ByteRepr> RvalueRef<T> => RvalueRef<Const<Volatile<T>>>,
    <T: ByteRepr> RvalueRef<Const<T>> => RvalueRef<Const<Volatile<T>>>,
    <T: ByteRepr> RvalueRef<Volatile<T>> => RvalueRef<Const<Volatile<T>>>,
);

binds_unsafe!(
    <T> LvalueRefUnsafe<T> => LvalueRefUnsafe<Const<T>>,
    <T> LvalueRefUnsafe<T> => LvalueRefUnsafe<Volatile<T>>,
    <T> LvalueRefUnsafe<T> => LvalueRefUnsafe<Const<Volatile<T>>>,
    <T> LvalueRefUnsafe<Const<T>> => LvalueRefUnsafe<Const<Volatile<T>>>,
    <T> RvalueRefUnsafe<T> => LvalueRefUnsafe<Const<T>>,
    <T> RvalueRefUnsafe<Const<T>> => LvalueRefUnsafe<Const<T>>,
    <T> RvalueRefUnsafe<T> => RvalueRefUnsafe<Const<T>>,
    <T> RvalueRefUnsafe<T> => RvalueRefUnsafe<Volatile<T>>,
    <T> RvalueRefUnsafe<T> => RvalueRefUnsafe<Const<Volatile<T>>>,
    <T> RvalueRefUnsafe<Const<T>> => RvalueRefUnsafe<Const<Volatile<T>>>,
);

pub trait AddLvalueReference {
    type Type;
}

pub trait AddRvalueReference {
    type Type;
}

// A const reference, and the temporary that it is bound to, if any, which lives
// as long as it ([class.temporary]/6).
pub struct BoundReference<T: ByteRepr> {
    reference: LvalueRef<Const<T>>,
    _temporary: Option<Value<T>>,
}

impl<T: ByteRepr> std::ops::Deref for BoundReference<T> {
    type Target = LvalueRef<Const<T>>;

    fn deref(&self) -> &LvalueRef<Const<T>> {
        &self.reference
    }
}

// Binds a const reference to what a rule is passed for one: the reference, or
// the object itself if C++ code can't tell the difference.
pub trait ReferenceFrom<S>: ByteRepr + Sized {
    fn reference_from(src: S) -> BoundReference<Self>;
}

impl<T: ByteRepr> ReferenceFrom<T> for T {
    fn reference_from(src: T) -> BoundReference<T> {
        let temporary: Value<T> = Rc::new(RefCell::new(src));
        BoundReference {
            reference: LvalueRef::bind(temporary.as_pointer()),
            _temporary: Some(temporary),
        }
    }
}

impl<T: ByteRepr> ReferenceFrom<LvalueRef<Const<T>>> for T {
    fn reference_from(src: LvalueRef<Const<T>>) -> BoundReference<T> {
        BoundReference {
            reference: src,
            _temporary: None,
        }
    }
}

pub trait RemoveCvref {
    type Type;
}

impl<T: Cv> RemoveCvref for LvalueRef<T> {
    type Type = T::Object;
}

impl<T: Cv> RemoveCvref for RvalueRef<T> {
    type Type = T::Object;
}

impl<T: ByteRepr> RemoveCvref for ParameterObject<T> {
    type Type = T;
}

impl<T: CvUnsafe> RemoveCvref for LvalueRefUnsafe<T> {
    type Type = T::Object;
}

impl<T: CvUnsafe> RemoveCvref for RvalueRefUnsafe<T> {
    type Type = T::Object;
}

impl<T> RemoveCvref for ParameterObjectUnsafe<T> {
    type Type = T;
}

impl<T: Cv> AddLvalueReference for LvalueRef<T> {
    type Type = LvalueRef<T>;
}

impl<T: Cv> AddLvalueReference for RvalueRef<T> {
    type Type = LvalueRef<T>;
}

impl<T: Cv> AddRvalueReference for LvalueRef<T> {
    type Type = LvalueRef<T>;
}

impl<T: Cv> AddRvalueReference for RvalueRef<T> {
    type Type = RvalueRef<T>;
}

impl<T> AddLvalueReference for LvalueRefUnsafe<T> {
    type Type = LvalueRefUnsafe<T>;
}

impl<T> AddLvalueReference for RvalueRefUnsafe<T> {
    type Type = LvalueRefUnsafe<T>;
}

impl<T> AddRvalueReference for LvalueRefUnsafe<T> {
    type Type = LvalueRefUnsafe<T>;
}

impl<T> AddRvalueReference for RvalueRefUnsafe<T> {
    type Type = RvalueRefUnsafe<T>;
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;
    use crate::rc::{AsPointer, Value};

    fn object(value: i32) -> Value<i32> {
        Rc::new(RefCell::new(value))
    }

    #[test]
    fn lvalue_reference_binds_as_more_cv_qualified() {
        let x = object(1);
        let r = LvalueRef::<i32>::bind(x.as_pointer());
        let to_const: LvalueRef<Const<i32>> = r.clone().into();
        let to_volatile: LvalueRef<Volatile<i32>> = r.clone().into();
        let to_const_volatile: LvalueRef<Const<Volatile<i32>>> = r.clone().into();
        let from_const: LvalueRef<Const<Volatile<i32>>> = to_const.clone().into();
        let from_volatile: LvalueRef<Const<Volatile<i32>>> = to_volatile.clone().into();
        r.as_pointer().write(5);
        for bound in [
            to_const.as_pointer(),
            to_volatile.as_pointer().into(),
            to_const_volatile.as_pointer(),
            from_const.as_pointer(),
            from_volatile.as_pointer(),
        ] {
            assert!(bound == x.as_pointer());
            assert_eq!(bound.with(|v| *v), 5);
        }
    }

    #[test]
    fn rvalue_binds_to_const_lvalue_reference() {
        let x = object(1);
        let r = RvalueRef::<i32>::bind(x.as_pointer());
        let to_const: LvalueRef<Const<i32>> = r.clone().into();
        let from_const: LvalueRef<Const<i32>> = RvalueRef::<Const<i32>>::from(r.clone()).into();
        assert!(to_const.as_pointer() == x.as_pointer());
        assert!(from_const.as_pointer() == x.as_pointer());
    }

    #[test]
    fn rvalue_reference_binds_as_more_cv_qualified() {
        let x = object(1);
        let r = RvalueRef::<i32>::bind(x.as_pointer());
        let to_const: RvalueRef<Const<i32>> = r.clone().into();
        let to_volatile: RvalueRef<Volatile<i32>> = r.clone().into();
        let to_const_volatile: RvalueRef<Const<Volatile<i32>>> = r.clone().into();
        let from_const: RvalueRef<Const<Volatile<i32>>> = to_const.clone().into();
        let from_volatile: RvalueRef<Const<Volatile<i32>>> = to_volatile.clone().into();
        for bound in [
            to_const.as_pointer(),
            to_volatile.as_pointer().into(),
            to_const_volatile.as_pointer(),
            from_const.as_pointer(),
            from_volatile.as_pointer(),
        ] {
            assert!(bound == x.as_pointer());
        }
    }

    #[test]
    fn unsafe_references_bind_as_more_cv_qualified() {
        let mut x = 1;
        let address = &raw mut x;
        let r = LvalueRefUnsafe::<i32>::bind(address);
        let to_const: LvalueRefUnsafe<Const<i32>> = r.into();
        let to_const_volatile: LvalueRefUnsafe<Const<Volatile<i32>>> = to_const.into();
        let moved = RvalueRefUnsafe::<i32>::bind(address);
        let rvalue_to_const: LvalueRefUnsafe<Const<i32>> = moved.into();
        unsafe { *r.as_ptr() = 5 };
        assert_eq!(to_const.as_const_ptr(), address.cast_const());
        assert_eq!(to_const_volatile.as_ptr().cast::<i32>(), address);
        assert_eq!(rvalue_to_const.as_const_ptr(), address.cast_const());
        assert_eq!(unsafe { *to_const.as_const_ptr() }, 5);
    }

    #[test]
    fn reference_collapsing() {
        let x = object(1);
        let _: <LvalueRef<i32> as AddLvalueReference>::Type =
            LvalueRef::<i32>::bind(x.as_pointer());
        let _: <RvalueRef<i32> as AddLvalueReference>::Type =
            LvalueRef::<i32>::bind(x.as_pointer());
        let _: <LvalueRef<i32> as AddRvalueReference>::Type =
            LvalueRef::<i32>::bind(x.as_pointer());
        let _: <RvalueRef<i32> as AddRvalueReference>::Type =
            RvalueRef::<i32>::bind(x.as_pointer());
        let _: <LvalueRef<Const<i32>> as AddRvalueReference>::Type =
            LvalueRef::<Const<i32>>::bind(x.as_pointer());
    }

    #[test]
    fn unsafe_reference_collapsing() {
        let mut x = 1;
        let _: <LvalueRefUnsafe<i32> as AddLvalueReference>::Type =
            LvalueRefUnsafe::<i32>::bind(&raw mut x);
        let _: <RvalueRefUnsafe<i32> as AddLvalueReference>::Type =
            LvalueRefUnsafe::<i32>::bind(&raw mut x);
        let _: <LvalueRefUnsafe<i32> as AddRvalueReference>::Type =
            LvalueRefUnsafe::<i32>::bind(&raw mut x);
        let _: <RvalueRefUnsafe<i32> as AddRvalueReference>::Type =
            RvalueRefUnsafe::<i32>::bind(&raw mut x);
    }
}
