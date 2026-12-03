// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::fmt;
use std::marker::PhantomData;

use crate::capture::{
    Destructible, DestructibleUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe,
};
use crate::constructor::{
    CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe,
    MoveAssignable, MoveAssignableUnsafe, MoveConstructible, MoveConstructibleUnsafe, Swappable,
    SwappableUnsafe,
};
use crate::rc::Ptr;
use crate::reinterpret::ByteRepr;

pub struct Const<T>(PhantomData<T>);

pub struct Volatile<T>(PhantomData<T>);

pub trait Cv {
    type Object;
}

impl<T: ByteRepr> Cv for T {
    type Object = T;
}

impl<T: Cv> Cv for Const<T> {
    type Object = T::Object;
}

impl<T: Cv> Cv for Volatile<T> {
    type Object = T::Object;
}

macro_rules! reference {
    ($name:ident) => {
        pub struct $name<T: Cv>(Ptr<T::Object>);

        impl<T: Cv> $name<T> {
            #[inline]
            pub fn bind(ptr: Ptr<T::Object>) -> Self {
                Self(ptr)
            }

            #[inline]
            pub fn as_pointer(&self) -> Ptr<T::Object> {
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

        impl<T: Cv + 'static> MoveConstructible for $name<T>
        where
            T::Object: ByteRepr,
        {
            fn move_constructor(this: &Ptr<Self>, src: RvalueRef<Self>) {
                this.write(src.as_pointer().with(Self::clone));
            }
        }

        impl<T: Cv + 'static> CopyConstructible for $name<T>
        where
            T::Object: ByteRepr,
        {
            fn copy_constructor(this: &Ptr<Self>, src: LvalueRef<Const<Self>>) {
                this.write(src.as_pointer().with(Self::clone));
            }
        }

        impl<T: Cv + 'static> Destructible for $name<T>
        where
            T::Object: ByteRepr,
        {
            fn destroy(_this: &Ptr<Self>) {}
        }

        impl<T: Cv + 'static> TriviallyDestructible for $name<T> where T::Object: ByteRepr {}

        impl<T: Swappable + ByteRepr> Swappable for $name<T> {
            fn swap(this: &Ptr<Self>, other: Ptr<Self>) {
                T::swap(&this.with(|r| r.0.clone()), other.with(|r| r.0.clone()));
            }
        }

        impl<T: PartialEq + ByteRepr> PartialEq for $name<T> {
            fn eq(&self, other: &Self) -> bool {
                self.0.with(|a| other.0.with(|b| a == b))
            }
        }

        impl<T: PartialOrd + ByteRepr> PartialOrd for $name<T> {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                self.0.with(|a| other.0.with(|b| a.partial_cmp(b)))
            }
        }
    };
}

reference!(LvalueRef);
reference!(RvalueRef);

impl<T: CopyAssignable + ByteRepr> CopyAssignable for LvalueRef<T> {
    fn copy_assign(this: &Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        T::copy_assign(
            &this.with(|r| r.0.clone()),
            LvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this.clone()
    }
}

impl<T: CopyAssignable + ByteRepr> MoveAssignable for LvalueRef<T> {
    fn move_assign(this: &Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        T::copy_assign(
            &this.with(|r| r.0.clone()),
            LvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this.clone()
    }
}

impl<T: CopyAssignable + ByteRepr> CopyAssignable for RvalueRef<T> {
    fn copy_assign(this: &Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        T::copy_assign(
            &this.with(|r| r.0.clone()),
            LvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this.clone()
    }
}

impl<T: CopyAssignable + ByteRepr> MoveAssignable for RvalueRef<T> {
    fn move_assign(this: &Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        T::move_assign(
            &this.with(|r| r.0.clone()),
            RvalueRef::bind(src.as_pointer().with(|r| r.0.clone())),
        );
        this.clone()
    }
}

macro_rules! reference_unsafe {
    ($name:ident) => {
        pub struct $name<T>(*mut std::ffi::c_void, PhantomData<T>);

        impl<T> $name<T> {
            #[inline]
            pub fn bind<U>(ptr: *const U) -> Self {
                Self(ptr.cast_mut().cast(), PhantomData)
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

        impl<T> fmt::Debug for $name<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl<T> MoveConstructibleUnsafe for $name<T> {
            unsafe fn move_constructor(&mut self, src: RvalueRefUnsafe<Self>) {
                let src = src.as_ptr();
                unsafe { std::ptr::write(self, *src) }
            }
        }

        impl<T> CopyConstructibleUnsafe for $name<T> {
            unsafe fn copy_constructor(&mut self, src: LvalueRefUnsafe<Const<Self>>) {
                let src = src.as_const_ptr();
                unsafe { std::ptr::write(self, *src) }
            }
        }

        impl<T> DestructibleUnsafe for $name<T> {
            unsafe fn destroy(&mut self) {}
        }

        impl<T> TriviallyDestructibleUnsafe for $name<T> {}

        impl<T: SwappableUnsafe> SwappableUnsafe for $name<T> {
            unsafe fn swap(&mut self, other: *mut Self) {
                unsafe {
                    T::swap(
                        &mut *self.as_ptr().cast::<T>(),
                        (*other).as_ptr().cast::<T>(),
                    )
                }
            }
        }

        impl<T: PartialEq> PartialEq for $name<T> {
            fn eq(&self, other: &Self) -> bool {
                unsafe { *self.as_ptr().cast::<T>() == *other.as_ptr().cast::<T>() }
            }
        }

        impl<T: PartialOrd> PartialOrd for $name<T> {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                unsafe { (*self.as_ptr().cast::<T>()).partial_cmp(&*other.as_ptr().cast::<T>()) }
            }
        }

        impl<T: PartialEq> PartialEq for $name<Const<T>> {
            fn eq(&self, other: &Self) -> bool {
                unsafe { *self.as_ptr().cast::<T>() == *other.as_ptr().cast::<T>() }
            }
        }

        impl<T: PartialOrd> PartialOrd for $name<Const<T>> {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                unsafe { (*self.as_ptr().cast::<T>()).partial_cmp(&*other.as_ptr().cast::<T>()) }
            }
        }
    };
}

reference_unsafe!(LvalueRefUnsafe);
reference_unsafe!(RvalueRefUnsafe);

impl<T: CopyAssignableUnsafe> CopyAssignableUnsafe for LvalueRefUnsafe<T> {
    unsafe fn copy_assign(&mut self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        let src = src.as_const_ptr();
        unsafe {
            T::copy_assign(
                &mut *self.as_ptr().cast::<T>(),
                LvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        self
    }
}

impl<T: CopyAssignableUnsafe> MoveAssignableUnsafe for LvalueRefUnsafe<T> {
    unsafe fn move_assign(&mut self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        let src = src.as_ptr();
        unsafe {
            T::copy_assign(
                &mut *self.as_ptr().cast::<T>(),
                LvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        self
    }
}

impl<T: CopyAssignableUnsafe> CopyAssignableUnsafe for RvalueRefUnsafe<T> {
    unsafe fn copy_assign(&mut self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        let src = src.as_const_ptr();
        unsafe {
            T::copy_assign(
                &mut *self.as_ptr().cast::<T>(),
                LvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        self
    }
}

impl<T: CopyAssignableUnsafe> MoveAssignableUnsafe for RvalueRefUnsafe<T> {
    unsafe fn move_assign(&mut self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        let src = src.as_ptr();
        unsafe {
            T::move_assign(
                &mut *self.as_ptr().cast::<T>(),
                RvalueRefUnsafe::bind((*src).as_ptr().cast::<T>()),
            )
        };
        self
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
